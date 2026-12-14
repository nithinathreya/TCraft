use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChequePrintConfig {
    pub preset_name: String,
    pub width_mm: u16,
    pub height_mm: u16,
    pub date_xy_mm: (u16, u16),
    pub payee_xy_mm: (u16, u16),
    pub words_xy_mm: (u16, u16),
    pub amount_xy_mm: (u16, u16),
    pub ac_payee_crossing: bool,
}

pub fn cts2010_preset(bank: &str) -> ChequePrintConfig {
    let name = match bank.trim().to_uppercase().as_str() {
        "HDFC" => "HDFC CTS-2010",
        "ICICI" => "ICICI CTS-2010",
        "SBI" => "SBI CTS-2010",
        "AXIS" => "Axis CTS-2010",
        "KOTAK" => "Kotak CTS-2010",
        _ => "Standard CTS-2010",
    };
    ChequePrintConfig {
        preset_name: name.to_string(),
        width_mm: 203,
        height_mm: 92,
        date_xy_mm: (155, 10),
        payee_xy_mm: (22, 24),
        words_xy_mm: (22, 34),
        amount_xy_mm: (152, 36),
        ac_payee_crossing: true,
    }
}

pub fn project_pdc_bank_balance(
    current_balance: Decimal,
    pdc_received: Decimal,
    pdc_issued: Decimal,
) -> Decimal {
    (current_balance + pdc_received - pdc_issued).round_dp(2)
}

fn pdf_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            '₹' => out.push_str("Rs. "),
            _ => out.push(' '),
        }
    }
    out
}

/// Converts millimeters to PDF points using integer/Decimal math (`mm * 72 / 25.4`).
fn mm_to_pt(mm: Decimal) -> Decimal {
    (mm * Decimal::from(72) / Decimal::new(254, 1)).round_dp(2)
}

/// Renders a valid PDF 1.4 CTS-2010 cheque leaf at exact millimeter coordinates (`203 x 92 mm`).
pub fn render_cts2010_cheque_pdf(
    cfg: &ChequePrintConfig,
    date_ddmmyyyy: &str,
    payee: &str,
    amount_words: &str,
    amount_figures: Decimal,
) -> Vec<u8> {
    let page_w = mm_to_pt(Decimal::from(cfg.width_mm));
    let page_h = mm_to_pt(Decimal::from(cfg.height_mm));
    let pt_y = |y_mm: u16| -> Decimal { page_h - mm_to_pt(Decimal::from(y_mm)) };
    let pt_x = |x_mm: u16| -> Decimal { mm_to_pt(Decimal::from(x_mm)) };

    let mut stream = String::new();
    // Subtle cheque border
    stream.push_str(&format!(
        "0.5 w 0.65 0.65 0.65 RG 2 2 {} {} re S\n0 0 0 RG 0 0 0 rg\n",
        page_w - Decimal::from(4),
        page_h - Decimal::from(4)
    ));

    // A/C PAYEE ONLY crossing (top-left)
    if cfg.ac_payee_crossing {
        let top = page_h - Decimal::from(8);
        stream.push_str(&format!(
            "1 w 10 {} m 75 {} l S\n10 {} m 75 {} l S\n\
             BT /F2 7 Tf 20 {} Td (A/C PAYEE ONLY) Tj ET\n",
            top - Decimal::from(24),
            top,
            top - Decimal::from(36),
            top - Decimal::from(12),
            top - Decimal::from(18),
        ));
    }

    // Bank preset label (subtle top-center)
    stream.push_str(&format!(
        "BT /F2 8 Tf 0.4 0.4 0.4 rg 200 {} Td ({}) Tj 0 0 0 rg ET\n",
        page_h - Decimal::from(16),
        pdf_escape(&cfg.preset_name)
    ));

    // Date boxes (DDMMYYYY spaced across 8 cells)
    let digits: String = date_ddmmyyyy
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(8)
        .collect();
    let dx0 = pt_x(cfg.date_xy_mm.0);
    let dy0 = pt_y(cfg.date_xy_mm.1);
    for idx in 0..8usize {
        let bx = dx0 + Decimal::from(idx as u32 * 14);
        stream.push_str(&format!(
            "0.4 w {} {} 13 15 re S\n",
            bx,
            dy0 - Decimal::from(12)
        ));
        if let Some(ch) = digits.chars().nth(idx) {
            stream.push_str(&format!(
                "BT /F2 10 Tf {} {} Td ({}) Tj ET\n",
                bx + Decimal::from(3),
                dy0 - Decimal::from(8),
                ch
            ));
        }
    }

    // Payee line
    stream.push_str(&format!(
        "BT /F2 10 Tf {} {} Td ({}) Tj ET\n",
        pt_x(cfg.payee_xy_mm.0),
        pt_y(cfg.payee_xy_mm.1),
        pdf_escape(&format!("** {} **", payee.trim()))
    ));

    // Amount in words (wrap cleanly at 58 chars across 2 lines)
    let words_clean = amount_words.trim();
    let (line1, line2) = if words_clean.len() > 58 {
        let split_at = words_clean[..58].rfind(' ').unwrap_or(58);
        (&words_clean[..split_at], words_clean[split_at..].trim())
    } else {
        (words_clean, "")
    };
    stream.push_str(&format!(
        "BT /F1 9.5 Tf {} {} Td ({}) Tj ET\n",
        pt_x(cfg.words_xy_mm.0),
        pt_y(cfg.words_xy_mm.1),
        pdf_escape(line1)
    ));
    if !line2.is_empty() {
        stream.push_str(&format!(
            "BT /F1 9.5 Tf {} {} Td ({}) Tj ET\n",
            pt_x(cfg.words_xy_mm.0),
            pt_y(cfg.words_xy_mm.1) - Decimal::from(16),
            pdf_escape(line2)
        ));
    }

    // Amount in figures box
    let ax = pt_x(cfg.amount_xy_mm.0);
    let ay = pt_y(cfg.amount_xy_mm.1);
    stream.push_str(&format!(
        "0.8 w {} {} 128 24 re S\nBT /F2 11 Tf {} {} Td (Rs. {}/-) Tj ET\n",
        ax - Decimal::from(6),
        ay - Decimal::from(8),
        ax,
        ay,
        amount_figures.round_dp(2)
    ));

    // MICR band placeholder line at bottom (16mm from bottom per CTS-2010)
    stream.push_str(&format!(
        "0.3 w 0.8 0.8 0.8 RG 20 {} m {} {} l S\n",
        mm_to_pt(Decimal::from(16)),
        page_w - Decimal::from(20),
        mm_to_pt(Decimal::from(16))
    ));

    // Assemble PDF 1.4 objects with exact byte-offset xref table
    let mut pdf = Vec::new();
    let mut offsets = vec![0usize];
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let push_obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &str| {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{id} 0 obj\n{body}\nendobj\n").as_bytes());
    };

    push_obj(&mut pdf, &mut offsets, 1, "<< /Type /Catalog /Pages 2 0 R >>");
    push_obj(&mut pdf, &mut offsets, 2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    push_obj(
        &mut pdf,
        &mut offsets,
        3,
        &format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {page_w} {page_h}] /Resources << /Font << /F1 4 0 R /F2 5 0 R >> >> /Contents 6 0 R >>"
        ),
    );
    push_obj(&mut pdf, &mut offsets, 4, "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>");
    push_obj(&mut pdf, &mut offsets, 5, "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>");
    push_obj(
        &mut pdf,
        &mut offsets,
        6,
        &format!("<< /Length {} >>\nstream\n{}endstream", stream.len(), stream),
    );

    let xref_pos = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len()).as_bytes());
    for off in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_cts2010_cheque_pdf_valid_structure() {
        let cfg = cts2010_preset("HDFC");
        let bytes = render_cts2010_cheque_pdf(
            &cfg,
            "14122026",
            "Acme Suppliers Pvt Ltd",
            "Rupees Twenty Five Thousand Only",
            Decimal::from(25000),
        );
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-1.4\n"));
        assert!(text.contains("/MediaBox [0 0"));
        assert!(text.contains("A/C PAYEE ONLY"));
        assert!(text.contains("Acme Suppliers Pvt Ltd"));
        assert!(text.contains("Rs. 25000/-"));
        assert!(text.trim_end().ends_with("%%EOF"));
    }
}
