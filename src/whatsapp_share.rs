use crate::models::{Company, Voucher, WhatsAppConfig};
use std::time::Duration;

fn percent_encode_wa(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 2);
    for b in input.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            b'\n' => out.push_str("%0A"),
            other => out.push_str(&format!("%{:02X}", other)),
        }
    }
    out
}

pub fn normalize_whatsapp_phone(phone: &str, default_country_code: &str) -> String {
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return String::new();
    }
    let cc: String = default_country_code
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    if digits.len() == 10 && !cc.is_empty() {
        format!("{}{}", cc, digits)
    } else {
        digits
    }
}

pub fn build_whatsapp_invoice_text(company: &Company, voucher: &Voucher) -> String {
    let party_name = company
        .ledgers
        .iter()
        .find(|l| l.id == voucher.party_ledger_id)
        .map(|l| l.name.as_str())
        .unwrap_or(&voucher.party_ledger_id);
    let mut lines = vec![
        format!("*{} — Tax Invoice {}*", company.name, voucher.voucher_number),
        format!("Date: {}", voucher.date),
        format!("Party: {}", party_name),
        format!("Taxable Amount: ₹ {:.2}", voucher.total_taxable),
    ];
    if voucher.total_cgst > crate::models::Decimal::ZERO || voucher.total_sgst > crate::models::Decimal::ZERO {
        lines.push(format!(
            "CGST: ₹ {:.2} | SGST: ₹ {:.2}",
            voucher.total_cgst, voucher.total_sgst
        ));
    }
    if voucher.total_igst > crate::models::Decimal::ZERO {
        lines.push(format!("IGST: ₹ {:.2}", voucher.total_igst));
    }
    lines.push(format!("*Grand Total: ₹ {:.2}*", voucher.grand_total));
    if let Some(bank) = company
        .bank_accounts
        .iter()
        .find(|b| !b.upi_id.trim().is_empty())
    {
        lines.push(format!(
            "Pay via UPI: {} ({})",
            bank.upi_id.trim(),
            bank.bank_name
        ));
    }
    if !company.features.gstin.trim().is_empty() {
        lines.push(format!("GSTIN: {}", company.features.gstin.trim()));
    }
    lines.join("\n")
}

pub fn build_whatsapp_report_summary(
    company: &Company,
    report_title: &str,
    summary_rows: &[(&str, String)],
) -> String {
    let mut lines = vec![
        format!("*{} — {}*", company.name, report_title),
        format!(
            "Generated: {}",
            chrono::Local::now().format("%Y-%m-%d %H:%M")
        ),
        String::new(),
    ];
    for (k, v) in summary_rows {
        lines.push(format!("• {}: {}", k, v));
    }
    lines.join("\n")
}

pub fn build_whatsapp_wa_me_url(phone: &str, default_country_code: &str, message: &str) -> String {
    let normalized = normalize_whatsapp_phone(phone, default_country_code);
    let encoded = percent_encode_wa(message);
    if normalized.is_empty() {
        format!("https://wa.me/?text={}", encoded)
    } else {
        format!("https://wa.me/{}?text={}", normalized, encoded)
    }
}

/// Opens WhatsApp Desktop directly (if installed on macOS) or falls back to `wa.me` in the browser.
pub fn open_whatsapp_chat(phone: &str, default_country_code: &str, message: &str) -> Result<String, String> {
    let normalized = normalize_whatsapp_phone(phone, default_country_code);
    let encoded = percent_encode_wa(message);
    let desktop_uri = if normalized.is_empty() {
        format!("whatsapp://send?text={}", encoded)
    } else {
        format!("whatsapp://send?phone={}&text={}", normalized, encoded)
    };
    let web_url = build_whatsapp_wa_me_url(phone, default_country_code, message);

    #[cfg(target_os = "macos")]
    {
        let has_desktop = std::path::Path::new("/Applications/WhatsApp.app").exists()
            || directories::UserDirs::new()
                .map(|u| u.home_dir().join("Applications/WhatsApp.app").exists())
                .unwrap_or(false);
        if has_desktop {
            if let Ok(st) = std::process::Command::new("/usr/bin/open")
                .arg(&desktop_uri)
                .status()
            {
                if st.success() {
                    return Ok(desktop_uri);
                }
            }
        }
        if let Ok(st) = std::process::Command::new("/usr/bin/open")
            .arg(&web_url)
            .status()
        {
            if st.success() {
                return Ok(web_url);
            }
        }
    }
    Ok(web_url)
}

fn validate_whatsapp_phone_id(raw: &str) -> Result<&str, String> {
    let phone_id = raw.trim();
    if phone_id.is_empty() || phone_id.len() > 32 || !phone_id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Invalid WhatsApp Cloud API Phone Number ID (digits only)".into());
    }
    Ok(phone_id)
}

pub fn send_whatsapp_cloud_message(
    cfg: &WhatsAppConfig,
    to_phone: &str,
    message: &str,
) -> Result<String, String> {
    let phone_id = validate_whatsapp_phone_id(&cfg.cloud_api_phone_id)?;
    let token = cfg.cloud_api_token.trim();
    if token.is_empty() {
        return Err(
            "Configure WhatsApp Cloud API Phone Number ID and Bearer Token first".into(),
        );
    }
    let to = normalize_whatsapp_phone(to_phone, &cfg.default_country_code);
    if to.is_empty() {
        return Err("Recipient WhatsApp phone number is required".into());
    }
    let url = format!("https://graph.facebook.com/v20.0/{}/messages", phone_id);
    let body = serde_json::json!({
        "messaging_product": "whatsapp",
        "to": to,
        "type": "text",
        "text": { "body": message }
    });
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| e.to_string())?;
        let resp = client
            .post(&url)
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("WhatsApp API error: {}", e))?;
        if resp.status().is_success() {
            Ok(format!("Sent WhatsApp message to +{}", to))
        } else {
            Err(format!("WhatsApp API returned HTTP {}", resp.status().as_u16()))
        }
    })
}

/// Uploads a PDF file to WhatsApp Business Cloud API and sends it as a document attachment.
pub fn send_whatsapp_cloud_pdf(
    cfg: &WhatsAppConfig,
    to_phone: &str,
    pdf_path: &std::path::Path,
    caption: &str,
) -> Result<String, String> {
    let phone_id = validate_whatsapp_phone_id(&cfg.cloud_api_phone_id)?;
    let token = cfg.cloud_api_token.trim();
    if token.is_empty() {
        return Err(
            "Configure WhatsApp Cloud API Phone Number ID and Bearer Token first".into(),
        );
    }
    let to = normalize_whatsapp_phone(to_phone, &cfg.default_country_code);
    if to.is_empty() {
        return Err("Recipient WhatsApp phone number is required".into());
    }
    let ext_ok = pdf_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false);
    if !ext_ok {
        return Err("Only .pdf files can be uploaded to WhatsApp".into());
    }
    let meta = std::fs::metadata(pdf_path)
        .map_err(|e| format!("Failed to inspect PDF {}: {}", pdf_path.display(), e))?;
    if !meta.is_file() || meta.len() > 25 * 1024 * 1024 {
        return Err("PDF file must be a regular file under 25 MB".into());
    }
    let bytes = std::fs::read(pdf_path)
        .map_err(|e| format!("Failed to read PDF {}: {}", pdf_path.display(), e))?;
    if !bytes.starts_with(b"%PDF") {
        return Err("Selected file is not a valid PDF (%PDF header missing)".into());
    }
    let raw_name = pdf_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "TCraft_Document.pdf".into());
    let filename: String = raw_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' })
        .collect();

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| e.to_string())?;

        // 1. Upload PDF media
        let media_url = format!("https://graph.facebook.com/v20.0/{}/media", phone_id);
        let part = reqwest::multipart::Part::bytes(bytes)
            .file_name(filename.clone())
            .mime_str("application/pdf")
            .map_err(|e| e.to_string())?;
        let form = reqwest::multipart::Form::new()
            .text("messaging_product", "whatsapp")
            .part("file", part);

        let up_resp = client
            .post(&media_url)
            .bearer_auth(token)
            .multipart(form)
            .send()
            .await
            .map_err(|e| format!("WhatsApp media upload error: {}", e))?;
        if !up_resp.status().is_success() {
            let status = up_resp.status().as_u16();
            let err_body = up_resp.text().await.unwrap_or_default();
            return Err(format!("WhatsApp media upload HTTP {}: {}", status, err_body));
        }
        let up_json: serde_json::Value = up_resp
            .json()
            .await
            .map_err(|e| format!("Invalid media upload response: {}", e))?;
        let media_id = up_json
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| "WhatsApp media upload did not return media id".to_string())?;

        // 2. Send document message
        let msg_url = format!("https://graph.facebook.com/v20.0/{}/messages", phone_id);
        let body = serde_json::json!({
            "messaging_product": "whatsapp",
            "to": to,
            "type": "document",
            "document": {
                "id": media_id,
                "filename": filename,
                "caption": caption,
            }
        });
        let msg_resp = client
            .post(&msg_url)
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("WhatsApp document send error: {}", e))?;
        if msg_resp.status().is_success() {
            Ok(format!("Sent PDF '{}' to +{} via WhatsApp Cloud API", filename, to))
        } else {
            let status = msg_resp.status().as_u16();
            let err_body = msg_resp.text().await.unwrap_or_default();
            Err(format!("WhatsApp document send HTTP {}: {}", status, err_body))
        }
    })
}

/// Copies a generated PDF file reference to the OS clipboard so `Cmd+V` / `Ctrl+V` pastes the PDF file directly into WhatsApp.
pub fn copy_pdf_file_to_clipboard(pdf_path: &std::path::Path) -> bool {
    let Ok(canon) = std::fs::canonicalize(pdf_path) else {
        return false;
    };
    if !canon.is_file() {
        return false;
    }
    let is_pdf = canon
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false);
    if !is_pdf {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        // Use Cocoa NSPasteboard via JXA so WhatsApp Desktop / Web receives a proper public.file-url pasteboard item.
        if let Ok(out) = std::process::Command::new("/usr/bin/osascript")
            .arg("-l")
            .arg("JavaScript")
            .arg("-e")
            .arg("ObjC.import('AppKit'); function run(argv) { var pb = $.NSPasteboard.generalPasteboard; pb.clearContents(); var url = $.NSURL.fileURLWithPath(argv[0]); return pb.writeObjects($([url])) ? '1' : '0'; }")
            .arg(canon.as_os_str())
            .output()
        {
            if out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "1" {
                return true;
            }
        }
        // Fallback: AppleScript «class furl» coercion
        if let Ok(status) = std::process::Command::new("/usr/bin/osascript")
            .arg("-e")
            .arg("on run argv")
            .arg("-e")
            .arg("set the clipboard to (POSIX file (item 1 of argv)) as «class furl»")
            .arg("-e")
            .arg("end run")
            .arg(canon.as_os_str())
            .status()
        {
            return status.success();
        }
    }
    #[cfg(target_os = "windows")]
    {
        let mut cmd = std::process::Command::new("powershell");
        cmd.arg("-NoProfile")
            .arg("-Command")
            .arg("Set-Clipboard -Path $args[0]")
            .arg(canon.as_os_str());
        if let Ok(status) = cmd.status() {
            return status.success();
        }
    }
    false
}

/// Reveals a generated PDF file in the OS file manager (Finder / Explorer / xdg-open) as a drag-and-drop fallback.
pub fn reveal_pdf_in_file_manager(pdf_path: &std::path::Path) -> bool {
    let Ok(canon) = std::fs::canonicalize(pdf_path) else {
        return false;
    };
    #[cfg(target_os = "macos")]
    {
        if let Ok(st) = std::process::Command::new("/usr/bin/open")
            .arg("-R")
            .arg(&canon)
            .status()
        {
            return st.success();
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(st) = std::process::Command::new("explorer")
            .arg(format!("/select,{}", canon.display()))
            .status()
        {
            return st.success();
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(parent) = canon.parent() {
            if let Ok(st) = std::process::Command::new("xdg-open")
                .arg(parent)
                .status()
            {
                return st.success();
            }
        }
    }
    false
}

/// Waits briefly for WhatsApp Desktop on macOS to open the target chat and pastes the PDF from the clipboard (`Cmd+V`).
pub fn attach_pdf_to_whatsapp_desktop(pdf_path: &std::path::Path) -> Result<(), String> {
    if !copy_pdf_file_to_clipboard(pdf_path) {
        return Err("Could not copy PDF file to clipboard".into());
    }
    #[cfg(target_os = "macos")]
    {
        // Wait up to ~3.5s for WhatsApp Desktop to launch / come to the foreground
        let mut frontmost = false;
        for _ in 0..14 {
            std::thread::sleep(Duration::from_millis(250));
            if let Ok(out) = std::process::Command::new("/usr/bin/osascript")
                .arg("-e")
                .arg("tell application \"System Events\" to get name of first application process whose frontmost is true")
                .output()
            {
                if out.status.success() {
                    let name = String::from_utf8_lossy(&out.stdout);
                    if name.trim().eq_ignore_ascii_case("WhatsApp") {
                        frontmost = true;
                        break;
                    }
                }
            }
        }
        if !frontmost {
            let _ = std::process::Command::new("/usr/bin/osascript")
                .arg("-e")
                .arg("tell application \"WhatsApp\" to activate")
                .status();
            std::thread::sleep(Duration::from_millis(600));
        }
        // Allow the whatsapp:// deep link to finish opening the chat and focusing the compose box
        std::thread::sleep(Duration::from_millis(750));

        let paste_out = std::process::Command::new("/usr/bin/osascript")
            .arg("-e")
            .arg("tell application \"WhatsApp\" to activate")
            .arg("-e")
            .arg("delay 0.2")
            .arg("-e")
            .arg("tell application \"System Events\" to tell process \"WhatsApp\" to keystroke \"v\" using command down")
            .output()
            .map_err(|e| format!("Failed to run osascript: {}", e))?;

        if paste_out.status.success() {
            return Ok(());
        } else {
            let err = String::from_utf8_lossy(&paste_out.stderr).trim().to_string();
            return Err(if err.is_empty() {
                "Auto-paste blocked (Accessibility permission required)".into()
            } else {
                err
            });
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err("Auto-paste is only supported on macOS".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_default_workspace;

    #[test]
    fn test_whatsapp_url_and_invoice_summary() {
        let ws = create_default_workspace();
        let comp = &ws.companies[0];
        let v = &comp.vouchers[0];
        let txt = build_whatsapp_invoice_text(comp, v);
        assert!(txt.contains(&v.voucher_number));
        assert!(txt.contains("Grand Total"));
        let url = build_whatsapp_wa_me_url("9876543210", "+91", &txt);
        assert!(url.starts_with("https://wa.me/919876543210?text="));
    }

    #[test]
    fn test_copy_pdf_rejects_missing_and_non_pdf() {
        assert!(!copy_pdf_file_to_clipboard(std::path::Path::new("/nonexistent/path/invoice.pdf")));
        assert!(!copy_pdf_file_to_clipboard(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml").as_path()));
    }
}
