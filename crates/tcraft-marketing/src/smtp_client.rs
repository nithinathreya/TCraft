//! Async encrypted SMTP client supporting STARTTLS (587), implicit SSL/TLS (465),
//! Plain (25), AUTH PLAIN / AUTH LOGIN, and MIME multipart/alternative messages.
//! Built purely on `tokio`, `tokio-rustls`, `rustls` (ring), `webpki-roots`, and `base64`
//! so it compiles 100% offline with zero extra crate downloads.

use crate::{validate_smtp_config, SmtpConfig, SmtpSecurity};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, RootCertStore};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

#[derive(Debug, Clone)]
pub struct SmtpMessage {
    pub to: String,
    pub subject: String,
    pub text_body: String,
    pub html_body: String,
    pub message_id: String,
}

impl SmtpMessage {
    pub fn new(to: impl Into<String>, subject: impl Into<String>, text_body: impl Into<String>, html_body: impl Into<String>) -> Self {
        let now_nanos = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
        Self {
            to: to.into(),
            subject: subject.into(),
            text_body: text_body.into(),
            html_body: html_body.into(),
            message_id: format!("tcraft.{}@local", now_nanos),
        }
    }
}

/// Encode header value using RFC 2047 UTF-8 Base64 encoded-word when non-ASCII characters are present.
fn encode_header_value(value: &str) -> String {
    let cleaned = value.replace(['\r', '\n'], " ");
    if cleaned.is_ascii() {
        cleaned
    } else {
        format!("=?UTF-8?B?{}?=", B64.encode(cleaned.as_bytes()))
    }
}

/// Escape lines beginning with `.` per RFC 5321 section 4.5.2 and normalize line endings to CRLF.
fn dot_stuff_crlf(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 32);
    for line in input.split('\n') {
        let trimmed = line.strip_suffix('\r').unwrap_or(line);
        if trimmed.starts_with('.') {
            out.push('.');
        }
        out.push_str(trimmed);
        out.push_str("\r\n");
    }
    out
}

/// Build an RFC 5322 + MIME `multipart/alternative` message ready for SMTP `DATA` transmission.
pub fn build_mime_message(cfg: &SmtpConfig, msg: &SmtpMessage) -> Vec<u8> {
    let from_email = cfg.from_email.trim();
    let from_hdr = if cfg.from_name.trim().is_empty() {
        format!("<{}>", from_email)
    } else {
        format!("{} <{}>", encode_header_value(cfg.from_name.trim()), from_email)
    };
    let domain = from_email.split('@').nth(1).unwrap_or("tcraft.local");
    let msg_id = if msg.message_id.trim().is_empty() {
        format!("<tcraft.{}@{}>", chrono::Utc::now().timestamp_millis(), domain)
    } else if msg.message_id.starts_with('<') {
        msg.message_id.clone()
    } else {
        format!("<{}>", msg.message_id)
    };
    let boundary = format!("----=_TCraftBoundary_{}", chrono::Utc::now().timestamp_millis());
    let date_hdr = chrono::Local::now().to_rfc2822();

    let mut raw = String::with_capacity(msg.text_body.len() + msg.html_body.len() + 512);
    raw.push_str(&format!("From: {}\r\n", from_hdr));
    raw.push_str(&format!("To: <{}>\r\n", msg.to.trim()));
    if !cfg.reply_to.trim().is_empty() {
        raw.push_str(&format!("Reply-To: <{}>\r\n", cfg.reply_to.trim()));
    }
    raw.push_str(&format!("Subject: {}\r\n", encode_header_value(&msg.subject)));
    raw.push_str(&format!("Date: {}\r\n", date_hdr));
    raw.push_str(&format!("Message-ID: {}\r\n", msg_id));
    raw.push_str("MIME-Version: 1.0\r\n");
    raw.push_str("X-Mailer: TCraft-ERP\r\n");
    raw.push_str(&format!(
        "Content-Type: multipart/alternative; boundary=\"{}\"\r\n\r\n",
        boundary
    ));

    // Plain-text part
    raw.push_str(&format!("--{}\r\n", boundary));
    raw.push_str("Content-Type: text/plain; charset=UTF-8\r\n");
    raw.push_str("Content-Transfer-Encoding: 8bit\r\n\r\n");
    raw.push_str(&dot_stuff_crlf(&msg.text_body));
    raw.push_str("\r\n");

    // HTML part
    let html_content = if msg.html_body.trim().is_empty() {
        format!(
            "<html><body><p>{}</p></body></html>",
            msg.text_body.replace('\n', "<br/>")
        )
    } else {
        msg.html_body.clone()
    };
    raw.push_str(&format!("--{}\r\n", boundary));
    raw.push_str("Content-Type: text/html; charset=UTF-8\r\n");
    raw.push_str("Content-Transfer-Encoding: 8bit\r\n\r\n");
    raw.push_str(&dot_stuff_crlf(&html_content));
    raw.push_str("\r\n");

    raw.push_str(&format!("--{}--\r\n", boundary));
    raw.into_bytes()
}

fn build_tls_connector() -> Result<TlsConnector, String> {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let client_cfg = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| format!("TLS protocol config error: {}", e))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(TlsConnector::from(Arc::new(client_cfg)))
}

async fn read_smtp_response<R: AsyncRead + Unpin>(
    reader: &mut BufReader<R>,
) -> Result<(u16, String), String> {
    let mut full = String::new();
    let mut code = 0u16;
    for _ in 0..64 {
        let mut line = String::new();
        let n = reader
            .read_line(&mut line)
            .await
            .map_err(|e| format!("SMTP read error: {}", e))?;
        if n == 0 {
            return Err("SMTP server closed connection unexpectedly.".to_string());
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.len() >= 3 {
            if let Ok(parsed) = trimmed[..3].parse::<u16>() {
                code = parsed;
            }
        }
        if !full.is_empty() {
            full.push('\n');
        }
        full.push_str(trimmed);
        if trimmed.len() < 4 || trimmed.as_bytes()[3] == b' ' {
            break;
        }
    }
    Ok((code, full))
}

async fn send_cmd<S: AsyncRead + AsyncWrite + Unpin>(
    reader: &mut BufReader<S>,
    cmd: &str,
) -> Result<(u16, String), String> {
    let stream = reader.get_mut();
    stream
        .write_all(cmd.as_bytes())
        .await
        .map_err(|e| format!("SMTP write error: {}", e))?;
    stream
        .write_all(b"\r\n")
        .await
        .map_err(|e| format!("SMTP write error: {}", e))?;
    stream
        .flush()
        .await
        .map_err(|e| format!("SMTP flush error: {}", e))?;
    read_smtp_response(reader).await
}

fn parse_auth_caps(ehlo_resp: &str) -> (bool, bool, bool) {
    let upper = ehlo_resp.to_uppercase();
    let has_starttls = upper.contains("STARTTLS");
    let has_plain = upper.contains("AUTH") && upper.contains("PLAIN");
    let has_login = upper.contains("AUTH") && upper.contains("LOGIN");
    (has_starttls, has_plain, has_login)
}

async fn smtp_authenticate<S: AsyncRead + AsyncWrite + Unpin>(
    reader: &mut BufReader<S>,
    cfg: &SmtpConfig,
    ehlo_resp: &str,
) -> Result<(), String> {
    let user = cfg.username.trim();
    if user.is_empty() {
        return Ok(());
    }
    let (_, has_plain, has_login) = parse_auth_caps(ehlo_resp);

    if has_plain || !has_login {
        let auth_bytes = format!("\0{}\0{}", user, cfg.password);
        let encoded = B64.encode(auth_bytes.as_bytes());
        let (code, resp) = send_cmd(reader, &format!("AUTH PLAIN {}", encoded)).await?;
        if code == 235 {
            return Ok(());
        }
        if !has_login {
            return Err(format!("SMTP AUTH PLAIN failed ({}): {}", code, resp));
        }
    }

    // Fallback to AUTH LOGIN
    let (code, resp) = send_cmd(reader, "AUTH LOGIN").await?;
    if code != 334 {
        return Err(format!("SMTP AUTH LOGIN rejected ({}): {}", code, resp));
    }
    let (u_code, u_resp) = send_cmd(reader, &B64.encode(user.as_bytes())).await?;
    if u_code != 334 {
        return Err(format!("SMTP username rejected ({}): {}", u_code, u_resp));
    }
    let (p_code, p_resp) = send_cmd(reader, &B64.encode(cfg.password.as_bytes())).await?;
    if p_code != 235 {
        return Err(format!("SMTP authentication failed ({}): {}", p_code, p_resp));
    }
    Ok(())
}

async fn run_smtp_session<S: AsyncRead + AsyncWrite + Unpin>(
    reader: &mut BufReader<S>,
    cfg: &SmtpConfig,
    ehlo_resp: &str,
    messages: &[SmtpMessage],
) -> Result<(usize, Vec<String>), String> {
    smtp_authenticate(reader, cfg, ehlo_resp).await?;

    let mut sent = 0usize;
    let mut errors = Vec::new();
    let from_email = cfg.from_email.trim();

    for msg in messages {
        let to = msg.to.trim();
        if !to.contains('@') {
            errors.push(format!("Invalid recipient address: {}", to));
            continue;
        }
        let (mf_code, mf_resp) = send_cmd(reader, &format!("MAIL FROM:<{}>", from_email)).await?;
        if !(200..300).contains(&mf_code) {
            errors.push(format!("MAIL FROM rejected for {}: {} {}", to, mf_code, mf_resp));
            let _ = send_cmd(reader, "RSET").await;
            continue;
        }
        let (rc_code, rc_resp) = send_cmd(reader, &format!("RCPT TO:<{}>", to)).await?;
        if !(200..300).contains(&rc_code) {
            errors.push(format!("RCPT TO rejected for {}: {} {}", to, rc_code, rc_resp));
            let _ = send_cmd(reader, "RSET").await;
            continue;
        }
        let (d_code, d_resp) = send_cmd(reader, "DATA").await?;
        if d_code != 354 {
            errors.push(format!("DATA rejected for {}: {} {}", to, d_code, d_resp));
            let _ = send_cmd(reader, "RSET").await;
            continue;
        }

        let mime = build_mime_message(cfg, msg);
        let stream = reader.get_mut();
        stream
            .write_all(&mime)
            .await
            .map_err(|e| format!("Failed writing message body: {}", e))?;
        stream
            .write_all(b"\r\n.\r\n")
            .await
            .map_err(|e| format!("Failed terminating DATA payload: {}", e))?;
        stream
            .flush()
            .await
            .map_err(|e| format!("Failed flushing message payload: {}", e))?;

        let (end_code, end_resp) = read_smtp_response(reader).await?;
        if (200..300).contains(&end_code) {
            sent += 1;
        } else {
            errors.push(format!("Delivery rejected for {}: {} {}", to, end_code, end_resp));
        }
    }

    let _ = send_cmd(reader, "QUIT").await;
    Ok((sent, errors))
}

/// Core async SMTP executor: handles implicit SSL/TLS (465), STARTTLS (587), and Plain (25).
pub async fn send_smtp_batch_async(
    cfg: &SmtpConfig,
    messages: &[SmtpMessage],
) -> Result<(usize, Vec<String>), String> {
    validate_smtp_config(cfg)?;
    let host = cfg.host.trim();
    let addr = format!("{}:{}", host, cfg.port);
    let timeout = Duration::from_secs(cfg.timeout_secs.clamp(2, 30));

    let tcp = tokio::time::timeout(timeout, TcpStream::connect(&addr))
        .await
        .map_err(|_| format!("Connection timed out connecting to {}", addr))?
        .map_err(|e| format!("TCP connection failed ({}): {}", addr, e))?;

    let server_name = || -> Result<ServerName<'static>, String> {
        ServerName::try_from(host.to_string())
            .map_err(|e| format!("Invalid TLS server hostname '{}': {}", host, e))
    };

    match cfg.security {
        SmtpSecurity::SslTls => {
            let connector = build_tls_connector()?;
            let tls_stream = tokio::time::timeout(timeout, connector.connect(server_name()?, tcp))
                .await
                .map_err(|_| format!("TLS handshake timed out with {}", addr))?
                .map_err(|e| format!("TLS handshake failed with {}: {}", addr, e))?;
            let mut reader = BufReader::new(tls_stream);
            let (code, banner) = tokio::time::timeout(timeout, read_smtp_response(&mut reader))
                .await
                .map_err(|_| "Timed out waiting for SMTP greeting.".to_string())??;
            if code != 220 {
                return Err(format!("Unexpected SMTP greeting ({}): {}", code, banner));
            }
            let (ehlo_code, ehlo_resp) = send_cmd(&mut reader, "EHLO tcraft.local").await?;
            if !(200..300).contains(&ehlo_code) {
                return Err(format!("EHLO rejected ({}): {}", ehlo_code, ehlo_resp));
            }
            run_smtp_session(&mut reader, cfg, &ehlo_resp, messages).await
        }
        SmtpSecurity::StartTls => {
            let mut plain = BufReader::new(tcp);
            let (code, banner) = tokio::time::timeout(timeout, read_smtp_response(&mut plain))
                .await
                .map_err(|_| "Timed out waiting for SMTP greeting.".to_string())??;
            if code != 220 {
                return Err(format!("Unexpected SMTP greeting ({}): {}", code, banner));
            }
            let (ehlo_code, ehlo_resp) = send_cmd(&mut plain, "EHLO tcraft.local").await?;
            if !(200..300).contains(&ehlo_code) {
                return Err(format!("EHLO rejected ({}): {}", ehlo_code, ehlo_resp));
            }
            let (has_starttls, _, _) = parse_auth_caps(&ehlo_resp);
            if !has_starttls {
                return Err(format!("Server {} did not advertise STARTTLS.", addr));
            }
            let (st_code, st_resp) = send_cmd(&mut plain, "STARTTLS").await?;
            if st_code != 220 {
                return Err(format!("STARTTLS rejected ({}): {}", st_code, st_resp));
            }
            let tcp_inner = plain.into_inner();
            let connector = build_tls_connector()?;
            let tls_stream = tokio::time::timeout(timeout, connector.connect(server_name()?, tcp_inner))
                .await
                .map_err(|_| format!("STARTTLS upgrade timed out with {}", addr))?
                .map_err(|e| format!("STARTTLS upgrade failed with {}: {}", addr, e))?;
            let mut tls_reader = BufReader::new(tls_stream);
            let (ehlo2_code, ehlo2_resp) = send_cmd(&mut tls_reader, "EHLO tcraft.local").await?;
            if !(200..300).contains(&ehlo2_code) {
                return Err(format!("Post-TLS EHLO rejected ({}): {}", ehlo2_code, ehlo2_resp));
            }
            run_smtp_session(&mut tls_reader, cfg, &ehlo2_resp, messages).await
        }
        SmtpSecurity::None => {
            let mut reader = BufReader::new(tcp);
            let (code, banner) = tokio::time::timeout(timeout, read_smtp_response(&mut reader))
                .await
                .map_err(|_| "Timed out waiting for SMTP greeting.".to_string())??;
            if code != 220 {
                return Err(format!("Unexpected SMTP greeting ({}): {}", code, banner));
            }
            let (ehlo_code, ehlo_resp) = send_cmd(&mut reader, "EHLO tcraft.local").await?;
            if !(200..300).contains(&ehlo_code) {
                return Err(format!("EHLO rejected ({}): {}", ehlo_code, ehlo_resp));
            }
            run_smtp_session(&mut reader, cfg, &ehlo_resp, messages).await
        }
    }
}

fn run_blocking<T, F>(fut: F) -> Result<T, String>
where
    F: std::future::Future<Output = Result<T, String>>,
{
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("Failed to initialize async runtime: {}", e))?;
    rt.block_on(fut)
}

/// Synchronously test full encrypted TLS upgrade + SMTP authentication without sending mail.
pub fn test_smtp_auth(cfg: &SmtpConfig) -> Result<String, String> {
    let (_, errs) = run_blocking(send_smtp_batch_async(cfg, &[]))?;
    if let Some(first) = errs.first() {
        return Err(first.clone());
    }
    let mode = match cfg.security {
        SmtpSecurity::StartTls => "STARTTLS",
        SmtpSecurity::SslTls => "SSL/TLS",
        SmtpSecurity::None => "Plain",
    };
    Ok(format!(
        "Authenticated via {} at {}:{} as {}",
        mode,
        cfg.host.trim(),
        cfg.port,
        if cfg.username.trim().is_empty() {
            "(anonymous)"
        } else {
            cfg.username.trim()
        }
    ))
}

/// Synchronously send a single email over encrypted SMTP.
pub fn send_email_smtp(cfg: &SmtpConfig, msg: &SmtpMessage) -> Result<String, String> {
    let (sent, errs) = run_blocking(send_smtp_batch_async(cfg, std::slice::from_ref(msg)))?;
    if sent == 1 {
        Ok(format!(
            "Delivered to {} via {}:{} (Message-ID: {})",
            msg.to.trim(),
            cfg.host.trim(),
            cfg.port,
            msg.message_id
        ))
    } else {
        Err(errs
            .into_iter()
            .next()
            .unwrap_or_else(|| "SMTP delivery failed without server error text.".to_string()))
    }
}

/// Synchronously send a batch of emails over a single authenticated TLS SMTP connection.
pub fn send_email_smtp_batch(
    cfg: &SmtpConfig,
    messages: &[SmtpMessage],
) -> Result<(usize, Vec<String>), String> {
    if messages.is_empty() {
        return Ok((0, Vec::new()));
    }
    run_blocking(send_smtp_batch_async(cfg, messages))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_builder_handles_utf8_and_dot_stuffing() {
        let mut cfg = SmtpConfig::default();
        cfg.from_name = "TCraft Sales".into();
        cfg.from_email = "sales@tcraft.in".into();
        cfg.reply_to = "support@tcraft.in".into();

        let msg = SmtpMessage::new(
            "buyer@example.in",
            "Festival Offer 🎉",
            "Hello!\n.leading dot line\nRegards",
            "<p>Hello!</p>",
        );
        let mime_bytes = build_mime_message(&cfg, &msg);
        let mime = String::from_utf8(mime_bytes).expect("utf8 mime");

        assert!(mime.contains("From: TCraft Sales <sales@tcraft.in>\r\n"));
        assert!(mime.contains("To: <buyer@example.in>\r\n"));
        assert!(mime.contains("Reply-To: <support@tcraft.in>\r\n"));
        assert!(mime.contains("Subject: =?UTF-8?B?"));
        assert!(mime.contains("multipart/alternative"));
        assert!(mime.contains("\r\n..leading dot line\r\n"));
        assert!(mime.contains("<p>Hello!</p>"));
    }

    #[test]
    fn tls_connector_initializes_with_ring_provider() {
        assert!(build_tls_connector().is_ok());
    }
}
