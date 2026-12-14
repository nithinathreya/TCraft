use crate::accounting::FinancialSummary;
use crate::gst::{amount_in_indian_words, build_hsn_summary, Gstr1Summary, Gstr3bSummary};
use crate::models::{BankAccount, Company, InvoiceTemplate, Voucher};
use crate::upi::{build_upi_uri, generate_qr_bitmap, QrBitmap};
use std::fs::File;
use std::io::Write;
use std::path::Path;

struct PdfBuilder {
    objects: Vec<Vec<u8>>,
}

impl PdfBuilder {
    fn new() -> Self {
        Self {
            objects: Vec::new(),
        }
    }

    fn add_object(&mut self, data: Vec<u8>) -> usize {
        self.objects.push(data);
        self.objects.len()
    }

    fn add_image_rgb(&mut self, bmp: &QrBitmap) -> usize {
        let mut obj = format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length {} >>\nstream\n",
            bmp.width,
            bmp.height,
            bmp.rgb.len()
        )
        .into_bytes();
        obj.extend_from_slice(&bmp.rgb);
        obj.extend_from_slice(b"\nendstream");
        self.add_object(obj)
    }

    fn build_single_page(&mut self, content_stream: &str, qr_obj_id: Option<usize>) -> Vec<u8> {
        let font_reg = self.add_object(
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
                .to_vec(),
        );
        let font_bold = self.add_object(
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
                .to_vec(),
        );
        let font_mono = self.add_object(
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>"
                .to_vec(),
        );

        let stream_bytes = content_stream.as_bytes();
        let mut content_obj =
            format!("<< /Length {} >>\nstream\n", stream_bytes.len()).into_bytes();
        content_obj.extend_from_slice(stream_bytes);
        content_obj.extend_from_slice(b"\nendstream");
        let content_id = self.add_object(content_obj);

        let xobj_str = if let Some(qid) = qr_obj_id {
            format!("/XObject << /QR {} 0 R >>", qid)
        } else {
            String::new()
        };

        let pages_id = self.objects.len() + 2;
        let page_obj = format!(
            "<< /Type /Page /Parent {} 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 {} 0 R /F2 {} 0 R /F3 {} 0 R >> {} >> /Contents {} 0 R >>",
            pages_id, font_reg, font_bold, font_mono, xobj_str, content_id
        )
        .into_bytes();
        let page_id = self.add_object(page_obj);

        let pages_obj = format!(
            "<< /Type /Pages /Kids [{} 0 R] /Count 1 >>",
            page_id
        )
        .into_bytes();
        let actual_pages_id = self.add_object(pages_obj);

        let catalog_id = self.add_object(
            format!("<< /Type /Catalog /Pages {} 0 R >>", actual_pages_id).into_bytes(),
        );

        let mut out = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
        let mut offsets = Vec::with_capacity(self.objects.len() + 1);
        offsets.push(0usize);

        for (i, obj) in self.objects.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
            out.extend_from_slice(obj);
            out.extend_from_slice(b"\nendobj\n");
        }

        let xref_pos = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n", self.objects.len() + 1).as_bytes());
        out.extend_from_slice(b"0000000000 65535 f \n");
        for off in offsets.iter().skip(1) {
            out.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
        }
        out.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root {} 0 R >>\nstartxref\n{}\n%%EOF\n",
                self.objects.len() + 1,
                catalog_id,
                xref_pos
            )
            .as_bytes(),
        );
        out
    }
}

fn pdf_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        let mapped = match ch {
            '₹' => "Rs.",
            '—' | '–' => "-",
            '(' => "\\(",
            ')' => "\\)",
            '\\' => "\\\\",
            c if c.is_ascii_control() => continue,
            c if c.is_ascii() => {
                out.push(c);
                continue;
            }
            _ => "?",
        };
        out.push_str(mapped);
    }
    out
}

fn draw_text(s: &mut String, font: &str, size: f32, x: f32, y: f32, text: &str) {
    s.push_str(&format!(
        "BT /{} {:.1} Tf {:.1} {:.1} Td ({}) Tj ET\n",
        font,
        size,
        x,
        y,
        pdf_escape(text)
    ));
}

fn draw_rect(s: &mut String, x: f32, y: f32, w: f32, h: f32, fill: bool, stroke: bool) {
    let op = match (fill, stroke) {
        (true, true) => "B",
        (true, false) => "f",
        (false, true) => "S",
        (false, false) => "n",
    };
    s.push_str(&format!("{:.1} {:.1} {:.1} {:.1} re {}\n", x, y, w, h, op));
}

fn draw_line(s: &mut String, x1: f32, y1: f32, x2: f32, y2: f32) {
    s.push_str(&format!("{:.1} {:.1} m {:.1} {:.1} l S\n", x1, y1, x2, y2));
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max.saturating_sub(2)).collect();
        out.push_str("..");
        out
    }
}

pub fn export_invoice_pdf(
    path: &Path,
    company: &Company,
    voucher: &Voucher,
    template: InvoiceTemplate,
    bank: Option<&BankAccount>,
) -> Result<(), String> {
    if matches!(
        template,
        InvoiceTemplate::ClassicGoodsInvoice | InvoiceTemplate::ClassicServicesInvoice
    ) {
        return export_classic_style_invoice_pdf(path, company, voucher, template, bank);
    }

    let mut builder = PdfBuilder::new();
    let party = company
        .ledgers
        .iter()
        .find(|l| l.id == voucher.party_ledger_id);

    let qr_obj_id = bank.and_then(|b| {
        if b.upi_id.trim().is_empty() {
            None
        } else {
            let uri = build_upi_uri(
                b,
                crate::models::dec_to_f64(voucher.grand_total),
                &voucher.voucher_number,
                &format!("Payment for {}", voucher.voucher_number),
            );
            generate_qr_bitmap(&uri, 4).map(|bmp| builder.add_image_rgb(&bmp))
        }
    });

    let mut s = String::new();
    let (accent_r, accent_g, accent_b) = match template {
        InvoiceTemplate::ClassicTaxInvoice => (0.10, 0.22, 0.38),
        InvoiceTemplate::ModernMinimal => (0.24, 0.28, 0.65),
        InvoiceTemplate::CompactPos => (0.08, 0.35, 0.28),
        InvoiceTemplate::DetailedGstEInvoice => (0.14, 0.20, 0.32),
        InvoiceTemplate::ClassicGoodsInvoice | InvoiceTemplate::ClassicServicesInvoice => (0.35, 0.56, 0.78),
    };

    // Header banner or border
    match template {
        InvoiceTemplate::ModernMinimal => {
            s.push_str(&format!("{:.2} {:.2} {:.2} rg\n", accent_r, accent_g, accent_b));
            draw_rect(&mut s, 36.0, 742.0, 523.0, 68.0, true, false);
            s.push_str("1 1 1 rg\n");
            draw_text(&mut s, "F2", 16.0, 48.0, 785.0, &company.name);
            draw_text(
                &mut s,
                "F1",
                9.0,
                48.0,
                768.0,
                &format!(
                    "{} | State: {} ({}) | GSTIN: {}",
                    company.addresses.first().map(|a| a.as_str()).unwrap_or(""),
                    company.state,
                    company.state_code,
                    company.features.gstin
                ),
            );
            draw_text(
                &mut s,
                "F1",
                9.0,
                48.0,
                754.0,
                &format!("Phone: {} | Email: {}", company.mobile, company.email),
            );
            draw_text(&mut s, "F2", 14.0, 445.0, 785.0, "TAX INVOICE");
            s.push_str("0 0 0 rg\n");
        }
        InvoiceTemplate::CompactPos => {
            s.push_str("0.1 0.1 0.1 RG 0.8 w\n");
            draw_rect(&mut s, 120.0, 100.0, 355.0, 710.0, false, true);
            s.push_str(&format!("{:.2} {:.2} {:.2} rg\n", accent_r, accent_g, accent_b));
            draw_text(&mut s, "F2", 13.0, 136.0, 786.0, &company.name);
            s.push_str("0 0 0 rg\n");
            draw_text(
                &mut s,
                "F1",
                8.5,
                136.0,
                770.0,
                &format!("GSTIN: {} | State: {}", company.features.gstin, company.state_code),
            );
            draw_text(
                &mut s,
                "F2",
                10.0,
                136.0,
                752.0,
                &format!(
                    "TAX INVOICE #{}  Date: {}",
                    voucher.voucher_number, voucher.date
                ),
            );
            draw_line(&mut s, 128.0, 744.0, 467.0, 744.0);
        }
        InvoiceTemplate::ClassicTaxInvoice
        | InvoiceTemplate::DetailedGstEInvoice
        | InvoiceTemplate::ClassicGoodsInvoice
        | InvoiceTemplate::ClassicServicesInvoice => {
            s.push_str("0.2 0.2 0.2 RG 0.8 w\n");
            draw_rect(&mut s, 36.0, 42.0, 523.0, 764.0, false, true);
            s.push_str("0.94 0.96 0.98 rg\n");
            draw_rect(&mut s, 36.0, 780.0, 523.0, 26.0, true, true);
            s.push_str(&format!("{:.2} {:.2} {:.2} rg\n", accent_r, accent_g, accent_b));
            let title = if template == InvoiceTemplate::DetailedGstEInvoice {
                "GST TAX INVOICE (e-INVOICE COMPLIANT)"
            } else {
                "TAX INVOICE"
            };
            draw_text(&mut s, "F2", 12.0, 46.0, 789.0, title);
            s.push_str("0 0 0 rg\n");
            draw_text(&mut s, "F2", 13.0, 46.0, 762.0, &company.name);
            draw_text(
                &mut s,
                "F1",
                8.5,
                46.0,
                748.0,
                company.addresses.first().map(|a| a.as_str()).unwrap_or(""),
            );
            draw_text(
                &mut s,
                "F1",
                8.5,
                46.0,
                736.0,
                &format!(
                    "GSTIN/UIN: {} | State: {} (Code: {}) | Ph: {}",
                    company.features.gstin, company.state, company.state_code, company.mobile
                ),
            );
            draw_line(&mut s, 36.0, 728.0, 559.0, 728.0);
        }
    }

    if template == InvoiceTemplate::CompactPos {
        let mut y = 728.0;
        let party_name = party.map(|p| p.name.as_str()).unwrap_or("Cash / Walk-in");
        draw_text(&mut s, "F1", 8.5, 136.0, y, &format!("Bill To: {}", party_name));
        y -= 14.0;
        if let Some(p) = party {
            if !p.gstin.is_empty() {
                draw_text(&mut s, "F1", 8.0, 136.0, y, &format!("Party GSTIN: {}", p.gstin));
                y -= 14.0;
            }
        }
        draw_line(&mut s, 128.0, y, 467.0, y);
        y -= 14.0;
        draw_text(&mut s, "F2", 8.0, 136.0, y, "Item / HSN");
        draw_text(&mut s, "F2", 8.0, 310.0, y, "Qty");
        draw_text(&mut s, "F2", 8.0, 355.0, y, "Rate");
        draw_text(&mut s, "F2", 8.0, 415.0, y, "Total");
        y -= 10.0;
        draw_line(&mut s, 128.0, y, 467.0, y);
        y -= 14.0;

        for line in &voucher.items {
            if y < 290.0 {
                break;
            }
            draw_text(
                &mut s,
                "F1",
                8.0,
                136.0,
                y,
                &truncate(&format!("{} ({})", line.description, line.hsn_sac), 30),
            );
            draw_text(&mut s, "F1", 8.0, 310.0, y, &format!("{:.1}", line.qty));
            draw_text(&mut s, "F1", 8.0, 355.0, y, &format!("{:.2}", line.rate));
            draw_text(&mut s, "F1", 8.0, 415.0, y, &format!("{:.2}", line.total));
            y -= 14.0;
        }

        draw_line(&mut s, 128.0, y, 467.0, y);
        y -= 16.0;
        draw_text(
            &mut s,
            "F1",
            8.5,
            136.0,
            y,
            &format!("Taxable: Rs.{:.2} | CGST: Rs.{:.2} | SGST: Rs.{:.2}", voucher.total_taxable, voucher.total_cgst, voucher.total_sgst),
        );
        y -= 14.0;
        if voucher.total_igst > crate::models::Decimal::ZERO {
            draw_text(&mut s, "F1", 8.5, 136.0, y, &format!("IGST: Rs.{:.2}", voucher.total_igst));
            y -= 14.0;
        }
        draw_text(
            &mut s,
            "F2",
            11.0,
            136.0,
            y,
            &format!("GRAND TOTAL: Rs. {:.2}", voucher.grand_total),
        );

        if qr_obj_id.is_some() {
            s.push_str("q 96 0 0 96 248 140 cm /QR Do Q\n");
            draw_text(&mut s, "F2", 8.5, 240.0, 126.0, "Scan UPI QR to Pay");
            if let Some(b) = bank {
                draw_text(&mut s, "F1", 8.0, 220.0, 114.0, &format!("UPI ID: {}", b.upi_id));
            }
        }
        let pdf_bytes = builder.build_single_page(&s, qr_obj_id);
        let mut f = File::create(path).map_err(|e| format!("Failed to create PDF: {}", e))?;
        f.write_all(&pdf_bytes)
            .map_err(|e| format!("Failed to write PDF: {}", e))?;
        return Ok(());
    }

    // Standard / Modern / Detailed GST layout
    let mut y = 710.0;
    let party_name = party.map(|p| p.name.as_str()).unwrap_or("Cash / Walk-in");
    let party_addr = party.map(|p| p.address.as_str()).unwrap_or("");
    let party_gstin = party.map(|p| p.gstin.as_str()).unwrap_or("Unregistered");

    draw_text(&mut s, "F2", 9.0, 46.0, y, "Buyer (Bill To):");
    draw_text(&mut s, "F2", 9.5, 46.0, y - 13.0, party_name);
    draw_text(&mut s, "F1", 8.5, 46.0, y - 25.0, &truncate(party_addr, 55));
    draw_text(
        &mut s,
        "F1",
        8.5,
        46.0,
        y - 37.0,
        &format!(
            "GSTIN: {} | Place of Supply: {} ({})",
            party_gstin, voucher.place_of_supply, voucher.place_of_supply_code
        ),
    );

    // Right side metadata
    draw_text(
        &mut s,
        "F2",
        9.0,
        355.0,
        y,
        &format!("Invoice No: {}", voucher.voucher_number),
    );
    draw_text(&mut s, "F1", 9.0, 355.0, y - 13.0, &format!("Date: {}", voucher.date));
    draw_text(
        &mut s,
        "F1",
        8.5,
        355.0,
        y - 25.0,
        &format!(
            "Reverse Charge: {}",
            if voucher.reverse_charge { "Yes" } else { "No" }
        ),
    );
    if !voucher.eway_bill_no.is_empty() {
        draw_text(
            &mut s,
            "F1",
            8.5,
            355.0,
            y - 37.0,
            &format!("e-Way Bill: {}", voucher.eway_bill_no),
        );
    }

    y -= 50.0;
    if template == InvoiceTemplate::DetailedGstEInvoice && !voucher.irn.is_empty() {
        draw_text(
            &mut s,
            "F3",
            7.5,
            46.0,
            y,
            &format!("IRN: {}", truncate(&voucher.irn, 68)),
        );
        draw_text(
            &mut s,
            "F1",
            8.0,
            46.0,
            y - 11.0,
            &format!("Ack No: {} | Ack Date: {}", voucher.ack_no, voucher.ack_date),
        );
        y -= 20.0;
    }

    // Items Table Header
    s.push_str("0.92 0.94 0.97 rg\n");
    draw_rect(&mut s, 40.0, y - 18.0, 515.0, 18.0, true, true);
    s.push_str("0 0 0 rg\n");
    let ty = y - 12.0;
    draw_text(&mut s, "F2", 8.0, 44.0, ty, "#");
    draw_text(&mut s, "F2", 8.0, 62.0, ty, "Description of Goods/Services");
    draw_text(&mut s, "F2", 8.0, 232.0, ty, "HSN/SAC");
    draw_text(&mut s, "F2", 8.0, 282.0, ty, "Qty");
    draw_text(&mut s, "F2", 8.0, 325.0, ty, "Rate");
    draw_text(&mut s, "F2", 8.0, 378.0, ty, "Taxable");
    draw_text(&mut s, "F2", 8.0, 434.0, ty, "GST%");
    draw_text(&mut s, "F2", 8.0, 468.0, ty, "Tax");
    draw_text(&mut s, "F2", 8.0, 512.0, ty, "Total");

    y -= 32.0;
    for (idx, line) in voucher.items.iter().enumerate() {
        if y < 290.0 {
            break;
        }
        let tax_amt = line.cgst + line.sgst + line.igst + line.cess;
        draw_text(&mut s, "F1", 8.0, 44.0, y, &format!("{}", idx + 1));
        draw_text(&mut s, "F1", 8.0, 62.0, y, &truncate(&line.description, 32));
        draw_text(&mut s, "F1", 8.0, 232.0, y, &line.hsn_sac);
        draw_text(
            &mut s,
            "F1",
            8.0,
            282.0,
            y,
            &format!("{:.1} {}", line.qty, line.unit),
        );
        draw_text(&mut s, "F1", 8.0, 325.0, y, &format!("{:.2}", line.rate));
        draw_text(&mut s, "F1", 8.0, 378.0, y, &format!("{:.2}", line.taxable_value));
        draw_text(&mut s, "F1", 8.0, 434.0, y, &format!("{:.0}%", line.gst_rate));
        draw_text(&mut s, "F1", 8.0, 468.0, y, &format!("{:.2}", tax_amt));
        draw_text(&mut s, "F2", 8.0, 512.0, y, &format!("{:.2}", line.total));
        draw_line(&mut s, 40.0, y - 4.0, 555.0, y - 4.0);
        y -= 16.0;
    }

    // Totals & HSN Summary
    y -= 8.0;
    draw_text(
        &mut s,
        "F2",
        9.0,
        350.0,
        y,
        &format!("Taxable Value:   Rs. {:.2}", voucher.total_taxable),
    );
    y -= 13.0;
    if voucher.total_igst > crate::models::Decimal::ZERO {
        draw_text(
            &mut s,
            "F1",
            9.0,
            350.0,
            y,
            &format!("IGST:            Rs. {:.2}", voucher.total_igst),
        );
        y -= 13.0;
    } else {
        draw_text(
            &mut s,
            "F1",
            9.0,
            350.0,
            y,
            &format!("CGST:            Rs. {:.2}", voucher.total_cgst),
        );
        y -= 13.0;
        draw_text(
            &mut s,
            "F1",
            9.0,
            350.0,
            y,
            &format!("SGST/UTGST:      Rs. {:.2}", voucher.total_sgst),
        );
        y -= 13.0;
    }
    if voucher.total_cess > crate::models::Decimal::ZERO {
        draw_text(
            &mut s,
            "F1",
            9.0,
            350.0,
            y,
            &format!("Cess:            Rs. {:.2}", voucher.total_cess),
        );
        y -= 13.0;
    }
    draw_text(
        &mut s,
        "F2",
        11.0,
        350.0,
        y - 2.0,
        &format!("Grand Total:     Rs. {:.2}", voucher.grand_total),
    );

    // Amount in Indian Words
    let words = amount_in_indian_words(
        voucher.grand_total,
        &company.currency_formal_name,
        &company.sub_unit,
    );
    draw_text(&mut s, "F2", 8.5, 46.0, y - 22.0, "Amount Chargeable (in words):");
    draw_text(&mut s, "F1", 8.5, 46.0, y - 34.0, &truncate(&words, 85));

    // HSN Summary Table if DetailedGstEInvoice or Classic
    let hsn_rows = build_hsn_summary(voucher);
    let mut hy = y - 56.0;
    if !hsn_rows.is_empty() && hy > 220.0 {
        draw_text(&mut s, "F2", 8.5, 46.0, hy, "HSN/SAC Tax Summary:");
        hy -= 12.0;
        for row in hsn_rows.iter().take(4) {
            draw_text(
                &mut s,
                "F1",
                7.8,
                46.0,
                hy,
                &format!(
                    "HSN {} | Taxable: {:.2} | CGST: {:.2} | SGST: {:.2} | IGST: {:.2} | Total Tax: {:.2}",
                    row.hsn_sac, row.taxable_value, row.cgst, row.sgst, row.igst, row.total_tax
                ),
            );
            hy -= 11.0;
        }
    }

    // Bank Details + UPI QR Code Box at Bottom
    s.push_str("0.2 0.2 0.2 RG 0.6 w\n");
    draw_rect(&mut s, 40.0, 56.0, 515.0, 118.0, false, true);
    draw_text(&mut s, "F2", 9.0, 48.0, 158.0, "Company's Bank Details & UPI Payment:");
    if let Some(b) = bank {
        draw_text(
            &mut s,
            "F1",
            8.5,
            48.0,
            144.0,
            &format!("Bank Name : {} ({})", b.bank_name, b.branch),
        );
        draw_text(
            &mut s,
            "F1",
            8.5,
            48.0,
            131.0,
            &format!("A/c Holder: {}", b.account_holder),
        );
        draw_text(
            &mut s,
            "F1",
            8.5,
            48.0,
            118.0,
            &format!("A/c Number: {}  |  IFSC: {}", b.account_number, b.ifsc_code),
        );
        draw_text(
            &mut s,
            "F2",
            8.5,
            48.0,
            105.0,
            &format!("UPI ID    : {}", b.upi_id),
        );
    } else {
        draw_text(&mut s, "F1", 8.5, 48.0, 144.0, "No bank account configured in Company Settings.");
    }

    if qr_obj_id.is_some() {
        s.push_str("q 84 0 0 84 318 78 cm /QR Do Q\n");
        draw_text(&mut s, "F2", 7.5, 326.0, 66.0, "Scan & Pay (UPI)");
    }

    draw_text(&mut s, "F1", 8.0, 430.0, 158.0, &format!("For {}", truncate(&company.name, 22)));
    draw_text(&mut s, "F2", 8.5, 440.0, 68.0, "Authorised Signatory");

    let pdf_bytes = builder.build_single_page(&s, qr_obj_id);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create PDF folder: {}", e))?;
        }
    }
    let mut f = File::create(path).map_err(|e| format!("Failed to create PDF: {}", e))?;
    f.write_all(&pdf_bytes)
        .map_err(|e| format!("Failed to write PDF: {}", e))?;
    Ok(())
}

fn export_classic_style_invoice_pdf(
    path: &Path,
    company: &Company,
    voucher: &Voucher,
    template: InvoiceTemplate,
    bank: Option<&BankAccount>,
) -> Result<(), String> {
    let is_services = template == InvoiceTemplate::ClassicServicesInvoice;
    let mut builder = PdfBuilder::new();
    let party = company
        .ledgers
        .iter()
        .find(|l| l.id == voucher.party_ledger_id);

    let qr_obj_id = bank.and_then(|b| {
        if b.upi_id.trim().is_empty() {
            None
        } else {
            let uri = build_upi_uri(
                b,
                crate::models::dec_to_f64(voucher.grand_total),
                &voucher.voucher_number,
                &format!("Payment for {}", voucher.voucher_number),
            );
            generate_qr_bitmap(&uri, 4).map(|bmp| builder.add_image_rgb(&bmp))
        }
    });

    let mut s = String::new();
    // 1. Blue top banner ("Invoice")
    s.push_str("0.35 0.56 0.78 rg 0 0 0 RG 0.6 w\n");
    draw_rect(&mut s, 36.0, 782.0, 523.0, 24.0, true, true);
    s.push_str("1 1 1 rg\n");
    draw_text(&mut s, "F2", 13.0, 275.0, 789.0, "Invoice");

    // 2. Top Header Grid: Left (Company + Consignee + Buyer) x = 36..296, Right x = 296..559
    s.push_str("0 0 0 rg 0 0 0 RG 0.5 w\n");
    draw_rect(&mut s, 36.0, 702.0, 260.0, 80.0, false, true);
    draw_text(&mut s, "F2", 10.0, 42.0, 768.0, &truncate(&company.name, 42));
    draw_text(
        &mut s,
        "F1",
        8.0,
        42.0,
        755.0,
        &truncate(company.addresses.first().map(|a| a.as_str()).unwrap_or(""), 50),
    );
    draw_text(&mut s, "F1", 8.0, 42.0, 742.0, &format!("GSTIN/UIN: {}", company.features.gstin));
    draw_text(&mut s, "F1", 8.0, 42.0, 730.0, &format!("State: {} ({})", company.state, company.state_code));
    draw_text(&mut s, "F1", 8.0, 42.0, 718.0, &format!("Contact: {}", company.mobile));
    draw_text(&mut s, "F1", 8.0, 42.0, 707.0, &format!("e-Mail: {}", company.email));

    // Consignee (Ship to) header (cream) & body
    s.push_str("1.0 0.95 0.80 rg\n");
    draw_rect(&mut s, 36.0, 686.0, 260.0, 16.0, true, true);
    s.push_str("0 0 0 rg\n");
    draw_text(&mut s, "F2", 8.5, 42.0, 690.0, "Consignee (Ship to)");
    draw_rect(&mut s, 36.0, 632.0, 260.0, 54.0, false, true);
    if let Some(p) = party {
        draw_text(&mut s, "F2", 8.5, 42.0, 673.0, &truncate(&p.name, 42));
        draw_text(&mut s, "F1", 7.8, 42.0, 661.0, &truncate(&p.address, 48));
        draw_text(&mut s, "F1", 7.8, 42.0, 649.0, &format!("GSTIN/UIN: {}", p.gstin));
        draw_text(&mut s, "F1", 7.8, 42.0, 637.0, &format!("State: {} ({})", p.state, p.state_code));
    }

    // Buyer (Bill to) header (cream) & body
    s.push_str("1.0 0.95 0.80 rg\n");
    draw_rect(&mut s, 36.0, 616.0, 260.0, 16.0, true, true);
    s.push_str("0 0 0 rg\n");
    draw_text(&mut s, "F2", 8.5, 42.0, 620.0, "Buyer (Bill to)");
    draw_rect(&mut s, 36.0, 562.0, 260.0, 54.0, false, true);
    if let Some(p) = party {
        draw_text(&mut s, "F2", 8.5, 42.0, 603.0, &truncate(&p.name, 42));
        draw_text(&mut s, "F1", 7.8, 42.0, 591.0, &truncate(&p.address, 48));
        draw_text(&mut s, "F1", 7.8, 42.0, 579.0, &format!("GSTIN/UIN: {}", p.gstin));
        draw_text(&mut s, "F1", 7.8, 42.0, 567.0, &format!("State: {} ({})", p.state, p.state_code));
    }

    // Right Metadata Grid
    let meta_rows: Vec<(&str, String, &str, String)> = if is_services {
        vec![
            ("Invoice No.", voucher.voucher_number.clone(), "Dated", voucher.date.clone()),
            ("Mode of Payment", "Online / Bank".into(), "Other References", String::new()),
            ("Reference No. & Date.", voucher.voucher_number.clone(), "Buyer's Order No.", String::new()),
            ("Terms of Delivery", format!("Place of Supply: {}", voucher.place_of_supply), "Dated", voucher.date.clone()),
        ]
    } else {
        vec![
            ("Invoice No.", voucher.voucher_number.clone(), "Dated", voucher.date.clone()),
            ("Delivery Note", String::new(), "Mode/Terms of Payment", "Due within 30 days".into()),
            ("Reference No. & Date.", voucher.voucher_number.clone(), "Other References", String::new()),
            ("Buyer's Order No.", String::new(), "Dated", voucher.date.clone()),
            ("Dispatch Doc No.", voucher.eway_bill_no.clone(), "Delivery Note Date", String::new()),
            ("Dispatched through", String::new(), "Destination", voucher.place_of_supply.clone()),
            ("Bill of Lading/LR-RR No.", String::new(), "Motor Vehicle No.", String::new()),
        ]
    };

    let row_h = 26.0;
    let mut my = 782.0;
    for (l1, v1, l2, v2) in &meta_rows {
        my -= row_h;
        draw_rect(&mut s, 296.0, my, 131.0, row_h, false, true);
        draw_rect(&mut s, 427.0, my, 132.0, row_h, false, true);
        draw_text(&mut s, "F1", 7.2, 301.0, my + 16.0, l1);
        draw_text(&mut s, "F2", 8.2, 301.0, my + 5.0, &truncate(v1, 22));
        draw_text(&mut s, "F1", 7.2, 432.0, my + 16.0, l2);
        draw_text(&mut s, "F2", 8.2, 432.0, my + 5.0, &truncate(v2, 22));
    }
    if my > 562.0 {
        draw_rect(&mut s, 296.0, 562.0, 263.0, my - 562.0, false, true);
        draw_text(&mut s, "F1", 7.5, 301.0, my - 12.0, "Terms of Delivery");
        draw_text(
            &mut s,
            "F1",
            7.8,
            301.0,
            my - 24.0,
            &format!("Place of Supply: {} ({})", voucher.place_of_supply, voucher.place_of_supply_code),
        );
    }

    // 3. Items Table
    let ty = 540.0;
    s.push_str("1.0 0.95 0.80 rg\n");
    draw_rect(&mut s, 36.0, ty, 523.0, 20.0, true, true);
    s.push_str("0 0 0 rg\n");

    if is_services {
        for cx in [74.0, 368.0, 456.0] {
            draw_line(&mut s, cx, ty, cx, ty + 20.0);
        }
        draw_text(&mut s, "F2", 8.2, 42.0, ty + 6.0, "Sl. No.");
        draw_text(&mut s, "F2", 8.2, 180.0, ty + 6.0, "Particulars");
        draw_text(&mut s, "F2", 8.2, 398.0, ty + 6.0, "SAC");
        draw_text(&mut s, "F2", 8.2, 492.0, ty + 6.0, "Amount");
    } else {
        for cx in [70.0, 270.0, 336.0, 394.0, 448.0, 488.0] {
            draw_line(&mut s, cx, ty, cx, ty + 20.0);
        }
        draw_text(&mut s, "F2", 8.0, 40.0, ty + 6.0, "Sl. No.");
        draw_text(&mut s, "F2", 8.0, 125.0, ty + 6.0, "Description of Goods");
        draw_text(&mut s, "F2", 8.0, 280.0, ty + 6.0, "HSN/SAC");
        draw_text(&mut s, "F2", 8.0, 344.0, ty + 6.0, "Quantity");
        draw_text(&mut s, "F2", 8.0, 406.0, ty + 6.0, "Rate");
        draw_text(&mut s, "F2", 8.0, 458.0, ty + 6.0, "per");
        draw_text(&mut s, "F2", 8.0, 505.0, ty + 6.0, "Amount");
    }

    let body_h = 140.0;
    let body_y = ty - body_h;
    draw_rect(&mut s, 36.0, body_y, 523.0, body_h, false, true);
    if is_services {
        for cx in [74.0, 368.0, 456.0] {
            draw_line(&mut s, cx, body_y, cx, ty);
        }
    } else {
        for cx in [70.0, 270.0, 336.0, 394.0, 448.0, 488.0] {
            draw_line(&mut s, cx, body_y, cx, ty);
        }
    }

    let mut iy = ty - 14.0;
    for (idx, it) in voucher.items.iter().take(6).enumerate() {
        draw_text(&mut s, "F1", 8.2, 46.0, iy, &format!("{}", idx + 1));
        if is_services {
            draw_text(&mut s, "F2", 8.2, 80.0, iy, &truncate(&it.description, 48));
            draw_text(&mut s, "F1", 8.2, 382.0, iy, &it.hsn_sac);
            draw_text(&mut s, "F2", 8.2, 476.0, iy, &format!("{:.2}", it.taxable_value));
        } else {
            draw_text(&mut s, "F2", 8.2, 75.0, iy, &truncate(&it.description, 32));
            draw_text(&mut s, "F1", 8.2, 276.0, iy, &it.hsn_sac);
            draw_text(&mut s, "F1", 8.2, 342.0, iy, &format!("{:.1}", it.qty));
            draw_text(&mut s, "F1", 8.2, 400.0, iy, &format!("{:.2}", it.rate));
            draw_text(&mut s, "F1", 8.2, 454.0, iy, &it.unit);
            draw_text(&mut s, "F2", 8.2, 496.0, iy, &format!("{:.2}", it.taxable_value));
        }
        iy -= 14.0;
    }

    let tax_x = if is_services { 315.0 } else { 225.0 };
    let amt_x = if is_services { 476.0 } else { 496.0 };
    if voucher.total_igst > crate::models::Decimal::ZERO {
        draw_text(&mut s, "F2", 8.2, tax_x, body_y + 22.0, "IGST");
        draw_text(&mut s, "F2", 8.2, amt_x, body_y + 22.0, &format!("{:.2}", voucher.total_igst));
    } else {
        draw_text(&mut s, "F2", 8.2, tax_x, body_y + 26.0, "CGST");
        draw_text(&mut s, "F2", 8.2, amt_x, body_y + 26.0, &format!("{:.2}", voucher.total_cgst));
        draw_text(&mut s, "F2", 8.2, tax_x, body_y + 12.0, "SGST");
        draw_text(&mut s, "F2", 8.2, amt_x, body_y + 12.0, &format!("{:.2}", voucher.total_sgst));
    }

    // Total Row
    let tot_y = body_y - 18.0;
    draw_rect(&mut s, 36.0, tot_y, 523.0, 18.0, false, true);
    draw_text(&mut s, "F2", 8.5, tax_x, tot_y + 5.0, "Total");
    draw_text(&mut s, "F2", 8.5, amt_x, tot_y + 5.0, &format!("{:.2}", voucher.grand_total));

    // Amount Chargeable in words
    let words_y = tot_y - 24.0;
    draw_rect(&mut s, 36.0, words_y, 523.0, 24.0, false, true);
    draw_text(&mut s, "F1", 7.5, 42.0, words_y + 14.0, "Amount Chargeable (in words):");
    draw_text(
        &mut s,
        "F2",
        8.2,
        42.0,
        words_y + 4.0,
        &truncate(&amount_in_indian_words(voucher.grand_total, "Rupees", "Paise"), 88),
    );

    // 4. HSN/SAC Tax Summary Table (cream header)
    let hsn_y = words_y - 22.0;
    s.push_str("1.0 0.95 0.80 rg\n");
    draw_rect(&mut s, 36.0, hsn_y, 523.0, 18.0, true, true);
    s.push_str("0 0 0 rg\n");
    draw_text(&mut s, "F2", 8.0, 42.0, hsn_y + 5.0, if is_services { "SAC" } else { "HSN/SAC" });
    draw_text(&mut s, "F2", 8.0, 185.0, hsn_y + 5.0, "Taxable");
    draw_text(&mut s, "F2", 8.0, 275.0, hsn_y + 5.0, "CGST");
    draw_text(&mut s, "F2", 8.0, 370.0, hsn_y + 5.0, "SGST/UTGST");
    draw_text(&mut s, "F2", 8.0, 475.0, hsn_y + 5.0, "Total Tax Amount");

    let hsn_rows = build_hsn_summary(voucher);
    let mut hy = hsn_y - 16.0;
    for hr in hsn_rows.iter().take(4) {
        draw_rect(&mut s, 36.0, hy, 523.0, 16.0, false, true);
        draw_text(&mut s, "F1", 7.8, 42.0, hy + 4.0, &hr.hsn_sac);
        draw_text(&mut s, "F1", 7.8, 185.0, hy + 4.0, &format!("{:.2}", hr.taxable_value));
        draw_text(&mut s, "F1", 7.8, 275.0, hy + 4.0, &format!("{:.2}", hr.cgst));
        draw_text(&mut s, "F1", 7.8, 370.0, hy + 4.0, &format!("{:.2}", hr.sgst));
        draw_text(&mut s, "F2", 7.8, 475.0, hy + 4.0, &format!("{:.2}", hr.cgst + hr.sgst + hr.igst));
        hy -= 16.0;
    }

    // Tax Amount in words + Declaration + Signatory
    let tax_tot = voucher.total_cgst + voucher.total_sgst + voucher.total_igst + voucher.total_cess;
    let decl_y = hy - 54.0;
    draw_rect(&mut s, 36.0, decl_y, 260.0, 54.0, false, true);
    draw_rect(&mut s, 296.0, decl_y, 263.0, 54.0, false, true);
    draw_text(
        &mut s,
        "F1",
        7.5,
        42.0,
        decl_y + 42.0,
        &truncate(&format!("Tax Amount (in words): {}", amount_in_indian_words(tax_tot, "Rupees", "Paise")), 46),
    );
    draw_text(&mut s, "F2", 7.5, 42.0, decl_y + 28.0, "Declaration");
    draw_text(&mut s, "F1", 7.0, 42.0, decl_y + 17.0, "We declare that this invoice shows the actual price of the");
    draw_text(&mut s, "F1", 7.0, 42.0, decl_y + 7.0, "goods/services described and all particulars are true and correct.");

    draw_text(&mut s, "F2", 8.0, 304.0, decl_y + 40.0, &format!("for {}", truncate(&company.name, 34)));
    draw_text(&mut s, "F1", 7.5, 42.0, decl_y - 12.0, "Customer's Seal and Signature");
    draw_text(&mut s, "F2", 8.0, 445.0, decl_y + 8.0, "Authorised Signatory");

    let foot_y = decl_y - 30.0;
    s.push_str("0.35 0.56 0.78 rg\n");
    draw_rect(&mut s, 36.0, foot_y, 523.0, 16.0, true, true);
    s.push_str("1 1 1 rg\n");
    draw_text(&mut s, "F1", 7.5, 165.0, foot_y + 4.0, "Generated with TCraft — GST & Ind AS Accounting Suite");

    if qr_obj_id.is_some() {
        s.push_str("q 64 0 0 64 310 150 cm /QR Do Q\n");
    }

    let pdf_bytes = builder.build_single_page(&s, qr_obj_id);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create PDF folder: {}", e))?;
        }
    }
    let mut f = File::create(path).map_err(|e| format!("Failed to create PDF: {}", e))?;
    f.write_all(&pdf_bytes)
        .map_err(|e| format!("Failed to write PDF: {}", e))?;
    Ok(())
}

pub fn export_financial_report_pdf(
    path: &Path,
    company: &Company,
    fin: &FinancialSummary,
    gstr1: &Gstr1Summary,
    gstr3b: &Gstr3bSummary,
) -> Result<(), String> {
    let mut builder = PdfBuilder::new();
    let mut s = String::new();

    draw_text(&mut s, "F2", 14.0, 42.0, 795.0, &company.name);
    draw_text(
        &mut s,
        "F1",
        9.0,
        42.0,
        780.0,
        &format!(
            "Financial & GST Summary Report | FY from {} | GSTIN: {}",
            company.financial_year_start, company.features.gstin
        ),
    );
    draw_line(&mut s, 40.0, 772.0, 555.0, 772.0);

    let mut y = 752.0;
    draw_text(&mut s, "F2", 11.0, 42.0, y, "1. Profit & Loss & Balance Sheet Highlights");
    y -= 16.0;
    let lines = [
        format!("Sales Accounts: Rs. {:.2} | Purchase Accounts: Rs. {:.2}", fin.sales_total, fin.purchase_total),
        format!("Closing Stock Value: Rs. {:.2} | Gross Profit: Rs. {:.2}", fin.closing_stock_value, fin.gross_profit),
        format!("Net Profit: Rs. {:.2} | Cash & Bank: Rs. {:.2}", fin.net_profit, fin.cash_and_bank),
        format!("Total Assets: Rs. {:.2} | Total Liabilities: Rs. {:.2}", fin.total_assets, fin.total_liabilities),
    ];
    for l in lines {
        draw_text(&mut s, "F1", 9.0, 48.0, y, &l);
        y -= 14.0;
    }

    y -= 10.0;
    draw_text(&mut s, "F2", 11.0, 42.0, y, "2. Trial Balance (Top Ledgers)");
    y -= 16.0;
    for lb in fin.trial_balance.iter().take(16) {
        draw_text(
            &mut s,
            "F1",
            8.5,
            48.0,
            y,
            &format!(
                "{:<32} ({:<18})  Dr: {:>10.2}  Cr: {:>10.2}",
                truncate(&lb.ledger_name, 30),
                truncate(&lb.group, 18),
                lb.closing_dr,
                lb.closing_cr
            ),
        );
        y -= 12.0;
    }

    y -= 12.0;
    draw_text(&mut s, "F2", 11.0, 42.0, y, "3. GST Compliance (GSTR-1 & GSTR-3B)");
    y -= 16.0;
    draw_text(
        &mut s,
        "F1",
        9.0,
        48.0,
        y,
        &format!(
            "GSTR-1 B2B: {} inv (Taxable {:.2}, Tax {:.2}) | B2CS: {} inv (Taxable {:.2}, Tax {:.2})",
            gstr1.b2b_count, gstr1.b2b_taxable, gstr1.b2b_tax, gstr1.b2cs_count, gstr1.b2cs_taxable, gstr1.b2cs_tax
        ),
    );
    y -= 14.0;
    draw_text(
        &mut s,
        "F1",
        9.0,
        48.0,
        y,
        &format!(
            "GSTR-3B Net Payable -> IGST: {:.2} | CGST: {:.2} | SGST: {:.2} | Cess: {:.2}",
            gstr3b.net_payable_igst, gstr3b.net_payable_cgst, gstr3b.net_payable_sgst, gstr3b.net_payable_cess
        ),
    );

    let pdf_bytes = builder.build_single_page(&s, None);
    let mut f = File::create(path).map_err(|e| format!("Failed to create PDF: {}", e))?;
    f.write_all(&pdf_bytes)
        .map_err(|e| format!("Failed to write PDF: {}", e))?;
    Ok(())
}
