//! Email & SMS Marketing: Mailing Lists, Segmentation, Campaigns, TRAI DLT & Analytics.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
pub use tcraft_core::*;

// ---------------------------------------------------------------------------
// 1. Mailing Lists & Dynamic Segmentation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailingContact {
    pub id: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub tags: Vec<String>,
    pub opt_in_at: Option<String>,
    pub bounced: bool,
    pub unsubscribed: bool,
    pub dnd: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SegmentOperator {
    Contains,
    Equals,
    NotEquals,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentFilterRule {
    pub field: String,
    pub op: SegmentOperator,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MailingList {
    pub id: String,
    pub name: String,
    pub description: String,
    pub rules: Vec<SegmentFilterRule>,
}

/// Filters eligible contacts matching all segment rules, suppressing bounced,
/// unsubscribed, and duplicate email addresses.
pub fn filter_matching_contacts<'a>(
    contacts: &'a [MailingContact],
    list: &MailingList,
) -> Vec<&'a MailingContact> {
    let mut seen_emails = HashSet::new();
    let mut out = Vec::new();
    for c in contacts {
        if c.bounced || c.unsubscribed {
            continue;
        }
        let email_key = c.email.trim().to_lowercase();
        if !email_key.is_empty() && !seen_emails.insert(email_key) {
            continue;
        }
        let matches_all = list.rules.iter().all(|r| {
            let field_val = match r.field.as_str() {
                "name" => c.name.clone(),
                "email" => c.email.clone(),
                "phone" => c.phone.clone(),
                "tag" | "tags" => c.tags.join(","),
                _ => String::new(),
            };
            let fv_low = field_val.to_lowercase();
            let v_low = r.value.to_lowercase();
            match r.op {
                SegmentOperator::Contains => fv_low.contains(&v_low),
                SegmentOperator::Equals => fv_low == v_low,
                SegmentOperator::NotEquals => fv_low != v_low,
            }
        });
        if matches_all {
            out.push(c);
        }
    }
    out
}

pub fn handle_unsubscribe_or_bounce(
    contacts: &mut [MailingContact],
    email_or_phone: &str,
    is_bounce: bool,
) -> usize {
    let needle = email_or_phone.trim().to_lowercase();
    let mut updated = 0usize;
    for c in contacts.iter_mut() {
        if c.email.trim().to_lowercase() == needle || c.phone.trim().to_lowercase() == needle {
            if is_bounce {
                c.bounced = true;
            } else {
                c.unsubscribed = true;
            }
            updated += 1;
        }
    }
    updated
}

// ---------------------------------------------------------------------------
// 2. Email & SMS Campaigns
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CampaignState {
    Draft,
    Scheduled,
    Sending,
    Sent,
    Cancelled,
}

impl CampaignState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Scheduled => "Scheduled",
            Self::Sending => "Sending",
            Self::Sent => "Sent",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailCampaign {
    pub id: String,
    pub name: String,
    pub subject: String,
    pub preview_text: String,
    pub template_html: String,
    pub template_text: String,
    pub ab_variant_b_subject: Option<String>,
    pub utm_source: String,
    pub utm_medium: String,
    pub utm_campaign: String,
    pub mailing_list_id: String,
    pub scheduled_at: Option<String>,
    pub state: CampaignState,
    pub sent_count: u64,
    pub delivered_count: u64,
    pub opened_count: u64,
    pub clicked_count: u64,
    pub bounced_count: u64,
    pub unsubscribed_count: u64,
}

pub fn render_campaign_template(tpl: &str, partner_name: &str, company_name: &str) -> String {
    tpl.replace("{{partner.name}}", partner_name)
        .replace("{{company.name}}", company_name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmsEncoding {
    Gsm7,
    Unicode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SmsSegmentInfo {
    pub encoding: SmsEncoding,
    pub chars: usize,
    pub segments: usize,
}

pub fn count_sms_segments(text: &str) -> SmsSegmentInfo {
    let is_ascii = text.chars().all(|c| c.is_ascii());
    let encoding = if is_ascii {
        SmsEncoding::Gsm7
    } else {
        SmsEncoding::Unicode
    };
    let chars = text.chars().count();
    let segments = if chars == 0 {
        0
    } else {
        match encoding {
            SmsEncoding::Gsm7 => {
                if chars <= 160 {
                    1
                } else {
                    (chars + 152) / 153
                }
            }
            SmsEncoding::Unicode => {
                if chars <= 70 {
                    1
                } else {
                    (chars + 66) / 67
                }
            }
        }
    };
    SmsSegmentInfo {
        encoding,
        chars,
        segments,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmsCampaign {
    pub id: String,
    pub name: String,
    pub body_tpl: String,
    pub dlt_template_id: String,
    pub dlt_entity_id: String,
    pub sender_id: String,
    pub mailing_list_id: String,
    pub scheduled_at: Option<String>,
    pub state: CampaignState,
    pub sent_count: u64,
    pub delivered_count: u64,
    pub clicked_count: u64,
    pub failed_count: u64,
}

// ---------------------------------------------------------------------------
// 3. Pluggable Email & SMS Provider Traits
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EmailProviderKind {
    Smtp,
    AwsSes,
    Postmark,
    SendGrid,
    Resend,
}

pub trait EmailProvider {
    fn send_email(&self, to: &str, subject: &str, html: &str) -> Result<String, String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SmsProviderKind {
    Twilio,
    Msg91,
    AwsSns,
}

pub trait SmsProvider {
    fn send_sms(
        &self,
        to: &str,
        body: &str,
        dlt_template_id: &str,
        sender_id: &str,
    ) -> Result<String, String>;
}

pub struct MockMarketingProvider;

impl EmailProvider for MockMarketingProvider {
    fn send_email(&self, to: &str, subject: &str, _html: &str) -> Result<String, String> {
        if !to.contains('@') {
            return Err("Invalid email address".to_string());
        }
        Ok(format!("msg_email_{}_{}", to, subject.len()))
    }
}

impl SmsProvider for MockMarketingProvider {
    fn send_sms(
        &self,
        to: &str,
        _body: &str,
        dlt_template_id: &str,
        sender_id: &str,
    ) -> Result<String, String> {
        if dlt_template_id.trim().is_empty() || sender_id.trim().is_empty() {
            return Err("TRAI DLT Template ID and Sender ID are required".to_string());
        }
        Ok(format!("msg_sms_{}_{}", to, sender_id))
    }
}

pub fn pct_rate(num: u64, den: u64) -> Decimal {
    if den == 0 {
        return Decimal::ZERO;
    }
    ((Decimal::from(num) * Decimal::from(100)) / Decimal::from(den)).round_dp(1)
}

/// Rewrite `<a href="...">` links to click-tracking URLs with UTM params and append a 1x1 open-tracking pixel.
pub fn rewrite_links_and_inject_pixel(
    html: &str,
    base_url: &str,
    delivery_id: &str,
    utm_source: &str,
    utm_medium: &str,
    utm_campaign: &str,
) -> String {
    let base = base_url.trim_end_matches('/');
    let mut out = String::with_capacity(html.len() + 256);
    let mut rest = html;
    while let Some(pos) = rest.find("href=\"") {
        let (before, after_prefix) = rest.split_at(pos + 6);
        out.push_str(before);
        if let Some(end_q) = after_prefix.find('"') {
            let url = &after_prefix[..end_q];
            let tracked = format!(
                "{}/api/mkt/click/{}?u={}&utm_source={}&utm_medium={}&utm_campaign={}",
                base, delivery_id, url, utm_source, utm_medium, utm_campaign
            );
            out.push_str(&tracked);
            out.push('"');
            rest = &after_prefix[end_q + 1..];
        } else {
            out.push_str(after_prefix);
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out.push_str(&format!(
        "<img src=\"{}/api/mkt/open/{}.png\" width=\"1\" height=\"1\" alt=\"\" />",
        base, delivery_id
    ));
    out
}

/// Sign an unsubscribe token for `contact_id` using HMAC-SHA256 (hex lowercase).
pub fn sign_unsubscribe_hmac(contact_id: &str, secret: &[u8]) -> String {
    let mac = tcraft_core::hmac_sha256(secret, contact_id.as_bytes());
    mac.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Verify an HMAC-SHA256 unsubscribe signature in constant-ish time.
pub fn verify_unsubscribe_hmac(contact_id: &str, sig: &str, secret: &[u8]) -> bool {
    let expected = sign_unsubscribe_hmac(contact_id, secret);
    expected.len() == sig.len()
        && expected
            .bytes()
            .zip(sig.bytes())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
}

// ---------------------------------------------------------------------------
// 4. SMTP Configuration, Provider Presets & Connection Tester
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SmtpProviderPreset {
    #[default]
    Gmail,
    Outlook,
    Yahoo,
    Zoho,
    ICloud,
    AwsSes,
    Custom,
}

impl SmtpProviderPreset {
    pub fn all() -> &'static [Self] {
        &[
            Self::Gmail,
            Self::Outlook,
            Self::Yahoo,
            Self::Zoho,
            Self::ICloud,
            Self::AwsSes,
            Self::Custom,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Gmail => "Google (Gmail)",
            Self::Outlook => "Outlook / Microsoft 365",
            Self::Yahoo => "Yahoo Mail",
            Self::Zoho => "Zoho Mail",
            Self::ICloud => "iCloud Mail",
            Self::AwsSes => "AWS SES",
            Self::Custom => "Custom SMTP",
        }
    }

    pub fn default_host(self) -> &'static str {
        match self {
            Self::Gmail => "smtp.gmail.com",
            Self::Outlook => "smtp.office365.com",
            Self::Yahoo => "smtp.mail.yahoo.com",
            Self::Zoho => "smtp.zoho.in",
            Self::ICloud => "smtp.mail.me.com",
            Self::AwsSes => "email-smtp.ap-south-1.amazonaws.com",
            Self::Custom => "",
        }
    }

    pub fn default_port(self) -> u16 {
        match self {
            Self::Gmail | Self::Outlook | Self::Yahoo | Self::ICloud | Self::AwsSes => 587,
            Self::Zoho => 465,
            Self::Custom => 587,
        }
    }

    pub fn default_security(self) -> SmtpSecurity {
        match self {
            Self::Zoho => SmtpSecurity::SslTls,
            _ => SmtpSecurity::StartTls,
        }
    }

    pub fn setup_tip(self) -> &'static str {
        match self {
            Self::Gmail => "Enable 2-Step Verification in your Google Account and generate a 16-character App Password (myaccount.google.com/apppasswords).",
            Self::Outlook => "Use your full Outlook/M365 email. Enable 'Authenticated SMTP' in Microsoft 365 Admin Center, or use an App Password if MFA is enabled.",
            Self::Yahoo => "Enable 2-Step Verification in Yahoo Account Security and generate a Yahoo App Password for desktop mail apps.",
            Self::Zoho => "Use smtp.zoho.in (or smtp.zoho.com for US region) with an App-Specific Password if Two-Factor Authentication is enabled.",
            Self::ICloud => "Use your full iCloud email address and generate an App-Specific Password at appleid.apple.com.",
            Self::AwsSes => "Create SMTP Credentials in the AWS SES Console (different from IAM access keys) and verify your sender domain/email.",
            Self::Custom => "Enter your mail server hostname, port (587 for STARTTLS, 465 for SSL/TLS, or 25 for plain relay), and authentication credentials.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SmtpSecurity {
    #[default]
    StartTls,
    SslTls,
    None,
}

impl SmtpSecurity {
    pub fn all() -> &'static [Self] {
        &[Self::StartTls, Self::SslTls, Self::None]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::StartTls => "STARTTLS (587)",
            Self::SslTls => "SSL / TLS (465)",
            Self::None => "None (Plain)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SmtpConfig {
    pub enabled: bool,
    pub preset: SmtpProviderPreset,
    pub host: String,
    pub port: u16,
    pub security: SmtpSecurity,
    pub username: String,
    pub password: String,
    pub from_name: String,
    pub from_email: String,
    pub reply_to: String,
    pub daily_limit: u32,
    pub timeout_secs: u64,
    pub last_test_status: String,
    pub last_tested_at: Option<String>,
}

impl Default for SmtpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: SmtpProviderPreset::Gmail,
            host: SmtpProviderPreset::Gmail.default_host().to_string(),
            port: SmtpProviderPreset::Gmail.default_port(),
            security: SmtpProviderPreset::Gmail.default_security(),
            username: String::new(),
            password: String::new(),
            from_name: String::new(),
            from_email: String::new(),
            reply_to: String::new(),
            daily_limit: 500,
            timeout_secs: 8,
            last_test_status: String::new(),
            last_tested_at: None,
        }
    }
}

impl SmtpConfig {
    pub fn apply_preset(&mut self, preset: SmtpProviderPreset) {
        self.preset = preset;
        if preset != SmtpProviderPreset::Custom {
            self.host = preset.default_host().to_string();
            self.port = preset.default_port();
            self.security = preset.default_security();
        }
    }

    pub fn is_ready(&self) -> bool {
        self.enabled && validate_smtp_config(self).is_ok()
    }
}

pub fn validate_smtp_config(cfg: &SmtpConfig) -> Result<(), String> {
    let host = cfg.host.trim();
    if host.is_empty() || host.contains(' ') {
        return Err("SMTP host is required and must not contain spaces.".to_string());
    }
    if cfg.port == 0 {
        return Err("SMTP port must be between 1 and 65535.".to_string());
    }
    let from = cfg.from_email.trim();
    if !from.is_empty() && (!from.contains('@') || from.len() < 5) {
        return Err("Sender (From) email address is invalid.".to_string());
    }
    let reply = cfg.reply_to.trim();
    if !reply.is_empty() && (!reply.contains('@') || reply.len() < 5) {
        return Err("Reply-To email address is invalid.".to_string());
    }
    if cfg.enabled && from.is_empty() {
        return Err("From email address is required when SMTP is enabled.".to_string());
    }
    if cfg.enabled && cfg.username.trim().is_empty() && cfg.security != SmtpSecurity::None {
        return Err("SMTP username is required for authenticated TLS/STARTTLS connections.".to_string());
    }
    Ok(())
}

/// Performs a lightweight TCP + SMTP EHLO handshake test without sending any email.
/// For implicit SSL/TLS (port 465), verifies TCP reachability cleanly.
pub fn test_smtp_handshake(cfg: &SmtpConfig) -> Result<String, String> {
    use std::io::{BufRead, BufReader, Write};
    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::Duration;

    validate_smtp_config(cfg)?;
    let addr_str = format!("{}:{}", cfg.host.trim(), cfg.port);
    let timeout = Duration::from_secs(cfg.timeout_secs.clamp(2, 30));
    let mut addrs = addr_str
        .to_socket_addrs()
        .map_err(|e| format!("DNS lookup failed for {}: {}", cfg.host.trim(), e))?;
    let addr = addrs
        .next()
        .ok_or_else(|| format!("No network address resolved for {}", addr_str))?;

    let mut stream = TcpStream::connect_timeout(&addr, timeout)
        .map_err(|e| format!("TCP connection failed ({}): {}", addr_str, e))?;
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    if cfg.security == SmtpSecurity::SslTls {
        return Ok(format!(
            "TCP reachable at {} (SSL/TLS port). Ready for encrypted session.",
            addr_str
        ));
    }

    let mut reader = BufReader::new(
        stream
            .try_clone()
            .map_err(|e| format!("Failed to clone socket: {}", e))?,
    );
    let mut banner = String::new();
    let n = reader
        .read_line(&mut banner)
        .map_err(|e| format!("Failed reading SMTP greeting from {}: {}", addr_str, e))?;
    if n == 0 || !banner.starts_with("220") {
        return Err(format!("Unexpected SMTP greeting: {}", banner.trim()));
    }

    let _ = write!(stream, "EHLO tcraft.local\r\n");
    let _ = stream.flush();
    let mut caps = Vec::new();
    for _ in 0..32 {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                let trimmed = line.trim().to_string();
                if trimmed.to_uppercase().contains("STARTTLS") {
                    caps.push("STARTTLS");
                }
                if trimmed.to_uppercase().contains("AUTH") && !caps.contains(&"AUTH") {
                    caps.push("AUTH");
                }
                if line.len() >= 4 && line.as_bytes()[3] == b' ' {
                    break;
                }
            }
        }
    }
    let _ = write!(stream, "QUIT\r\n");
    let _ = stream.flush();

    let cap_str = if caps.is_empty() {
        "standard SMTP".to_string()
    } else {
        caps.join(", ")
    };
    Ok(format!(
        "Connected to {} ({}) — {}",
        addr_str,
        cap_str,
        banner.trim()
    ))
}

pub mod smtp_client;
pub use smtp_client::{
    build_mime_message, send_email_smtp, send_email_smtp_batch, send_smtp_batch_async,
    test_smtp_auth, SmtpMessage,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smtp_presets_and_validation() {
        let mut cfg = SmtpConfig::default();
        assert_eq!(cfg.preset, SmtpProviderPreset::Gmail);
        assert_eq!(cfg.host, "smtp.gmail.com");
        assert_eq!(cfg.port, 587);

        cfg.apply_preset(SmtpProviderPreset::Outlook);
        assert_eq!(cfg.host, "smtp.office365.com");
        assert_eq!(cfg.port, 587);

        cfg.apply_preset(SmtpProviderPreset::Yahoo);
        assert_eq!(cfg.host, "smtp.mail.yahoo.com");

        cfg.apply_preset(SmtpProviderPreset::Zoho);
        assert_eq!(cfg.port, 465);
        assert_eq!(cfg.security, SmtpSecurity::SslTls);

        cfg.enabled = true;
        assert!(validate_smtp_config(&cfg).is_err()); // missing from_email/username
        cfg.from_email = "sales@tcraft.in".into();
        cfg.username = "sales@tcraft.in".into();
        assert!(validate_smtp_config(&cfg).is_ok());
        assert!(cfg.is_ready());

        cfg.host = "bad host with spaces".into();
        assert!(validate_smtp_config(&cfg).is_err());
    }

    #[test]
    fn test_segmentation_sms_segments_and_unsubscribe() {
        let mut contacts = vec![
            MailingContact {
                id: "c1".into(),
                name: "Bharat Heavy Electricals".into(),
                email: "proc@bhel.in".into(),
                phone: "9811001122".into(),
                tags: vec!["VIP".into(), "Manufacturing".into()],
                opt_in_at: Some("2026-12-01".into()),
                bounced: false,
                unsubscribed: false,
                dnd: false,
            },
            MailingContact {
                id: "c2".into(),
                name: "Dup Email".into(),
                email: "proc@bhel.in".into(),
                phone: "9811001122".into(),
                tags: vec!["VIP".into()],
                opt_in_at: None,
                bounced: false,
                unsubscribed: false,
                dnd: false,
            },
            MailingContact {
                id: "c3".into(),
                name: "Bounced User".into(),
                email: "dead@old.in".into(),
                phone: "9000000000".into(),
                tags: vec!["VIP".into()],
                opt_in_at: None,
                bounced: true,
                unsubscribed: false,
                dnd: false,
            },
        ];

        let list = MailingList {
            id: "ml_vip".into(),
            name: "VIP Buyers".into(),
            description: "Tagged VIP".into(),
            rules: vec![SegmentFilterRule {
                field: "tag".into(),
                op: SegmentOperator::Contains,
                value: "VIP".into(),
            }],
        };

        let matched = filter_matching_contacts(&contacts, &list);
        assert_eq!(matched.len(), 1); // deduplicated & bounced suppressed

        let seg = count_sms_segments("Hi {{partner.name}}, your invoice is ready!");
        assert_eq!(seg.encoding, SmsEncoding::Gsm7);
        assert_eq!(seg.segments, 1);

        let uni = count_sms_segments("नमस्ते, आपका चालान तैयार है।");
        assert_eq!(uni.encoding, SmsEncoding::Unicode);

        assert_eq!(handle_unsubscribe_or_bounce(&mut contacts, "proc@bhel.in", false), 2);
        assert_eq!(filter_matching_contacts(&contacts, &list).len(), 0);

        let sig = sign_unsubscribe_hmac("c1", b"mkt_secret");
        assert!(verify_unsubscribe_hmac("c1", &sig, b"mkt_secret"));
        assert!(!verify_unsubscribe_hmac("c1", "0000", b"mkt_secret"));

        let tracked = rewrite_links_and_inject_pixel(
            "<a href=\"https://example.com\">Buy</a>",
            "http://127.0.0.1:8080",
            "del_1",
            "newsletter",
            "email",
            "diwali",
        );
        assert!(tracked.contains("/api/mkt/click/del_1?u=https://example.com"));
        assert!(tracked.contains("/api/mkt/open/del_1.png"));
    }
}
