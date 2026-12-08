use crate::models::BankAccount;
use egui::ColorImage;
use qrcode::{EcLevel, QrCode};

pub fn build_upi_uri(bank: &BankAccount, amount: f64, invoice_no: &str, note: &str) -> String {
    let pa = url_encode(bank.upi_id.trim());
    let pn = url_encode(if bank.upi_merchant_name.trim().is_empty() {
        bank.account_holder.trim()
    } else {
        bank.upi_merchant_name.trim()
    });
    let tr = url_encode(invoice_no.trim());
    let tn = url_encode(note.trim());
    let safe_amount = if amount.is_finite() { amount.max(0.0) } else { 0.0 };
    format!(
        "upi://pay?pa={}&pn={}&tr={}&tn={}&am={:.2}&cu=INR",
        pa,
        pn,
        tr,
        tn,
        safe_amount
    )
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

pub struct QrBitmap {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

pub fn generate_qr_bitmap(data: &str, scale: usize) -> Option<QrBitmap> {
    let code = QrCode::with_error_correction_level(data.as_bytes(), EcLevel::M).ok()?;
    let modules = code.width();
    let quiet = 2;
    let total_modules = modules + quiet * 2;
    let size = total_modules * scale;
    let mut rgb = vec![255u8; size * size * 3];

    for my in 0..modules {
        for mx in 0..modules {
            let dark = code[(mx, my)] == qrcode::Color::Dark;
            if dark {
                let px0 = (mx + quiet) * scale;
                let py0 = (my + quiet) * scale;
                for dy in 0..scale {
                    for dx in 0..scale {
                        let idx = ((py0 + dy) * size + (px0 + dx)) * 3;
                        rgb[idx] = 15;
                        rgb[idx + 1] = 23;
                        rgb[idx + 2] = 42;
                    }
                }
            }
        }
    }

    Some(QrBitmap {
        width: size,
        height: size,
        rgb,
    })
}

pub fn generate_qr_color_image(data: &str, scale: usize) -> Option<ColorImage> {
    let bmp = generate_qr_bitmap(data, scale)?;
    Some(ColorImage::from_rgb([bmp.width, bmp.height], &bmp.rgb))
}
