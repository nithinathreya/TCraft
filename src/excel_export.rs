use crate::audit::AuditReport;
use crate::gst::{is_inter_state, round2};
use crate::models::{Company, VoucherType};
use std::fs::File;
use std::io::Write;
use std::path::Path;

pub fn export_invoices_to_excel(
    path: &Path,
    company: &Company,
    from_date: &str,
    to_date: &str,
) -> Result<usize, String> {
    let mut rows: Vec<Vec<String>> = Vec::new();

    // Indian Chartered Accountant (ICAI) & TCraft GST Invoice Register Header
    rows.push(vec![
        format!("{} — GST Invoice Register (ICAI & TCraft Standard)", company.name),
        format!("GSTIN: {}", company.features.gstin),
        format!("Period: {} to {}", from_date, to_date),
    ]);
    rows.push(vec![
        "Date".into(),
        "Voucher No".into(),
        "Voucher Type".into(),
        "Party Name".into(),
        "Party GSTIN".into(),
        "Place of Supply".into(),
        "Supply Type".into(),
        "HSN/SAC".into(),
        "Taxable Value (INR)".into(),
        "CGST (INR)".into(),
        "SGST (INR)".into(),
        "IGST (INR)".into(),
        "Cess (INR)".into(),
        "Grand Total (INR)".into(),
        "IRN".into(),
        "e-Way Bill".into(),
        "Status".into(),
        "Narration".into(),
    ]);

    let mut count = 0usize;
    let mut sum_taxable = crate::models::Decimal::ZERO;
    let mut sum_cgst = crate::models::Decimal::ZERO;
    let mut sum_sgst = crate::models::Decimal::ZERO;
    let mut sum_igst = crate::models::Decimal::ZERO;
    let mut sum_cess = crate::models::Decimal::ZERO;
    let mut sum_total = crate::models::Decimal::ZERO;

    for v in &company.vouchers {
        if !matches!(
            v.voucher_type,
            VoucherType::Sales | VoucherType::Purchase | VoucherType::CreditNote | VoucherType::DebitNote
        ) {
            continue;
        }
        if !from_date.trim().is_empty() && v.date.as_str() < from_date.trim() {
            continue;
        }
        if !to_date.trim().is_empty() && v.date.as_str() > to_date.trim() {
            continue;
        }

        let party = company.ledgers.iter().find(|l| l.id == v.party_ledger_id);
        let party_name = party.map(|p| p.name.as_str()).unwrap_or("Cash / Misc");
        let party_gstin = party.map(|p| p.gstin.as_str()).unwrap_or("Unregistered");
        let inter = is_inter_state(&company.state_code, &v.place_of_supply_code);
        let hsn_list: Vec<String> = v.items.iter().map(|i| i.hsn_sac.clone()).collect();
        let status = if v.is_cancelled {
            "Cancelled"
        } else if v.is_optional {
            "Optional"
        } else if v.is_post_dated {
            "Post-Dated"
        } else {
            "Posted"
        };

        rows.push(vec![
            v.date.clone(),
            v.voucher_number.clone(),
            v.voucher_type.label().into(),
            party_name.into(),
            party_gstin.into(),
            format!("{} ({})", v.place_of_supply, v.place_of_supply_code),
            if inter { "Inter-State" } else { "Intra-State" }.into(),
            hsn_list.join(", "),
            format!("{:.2}", v.total_taxable),
            format!("{:.2}", v.total_cgst),
            format!("{:.2}", v.total_sgst),
            format!("{:.2}", v.total_igst),
            format!("{:.2}", v.total_cess),
            format!("{:.2}", v.grand_total),
            v.irn.clone(),
            v.eway_bill_no.clone(),
            status.into(),
            v.narration.clone(),
        ]);

        if !v.is_cancelled && !v.is_optional {
            sum_taxable = round2(sum_taxable + v.total_taxable);
            sum_cgst = round2(sum_cgst + v.total_cgst);
            sum_sgst = round2(sum_sgst + v.total_sgst);
            sum_igst = round2(sum_igst + v.total_igst);
            sum_cess = round2(sum_cess + v.total_cess);
            sum_total = round2(sum_total + v.grand_total);
        }
        count += 1;
    }

    rows.push(vec![
        "TOTAL".into(),
        format!("{} Invoices", count),
        "".into(),
        "".into(),
        "".into(),
        "".into(),
        "".into(),
        "".into(),
        format!("{:.2}", sum_taxable),
        format!("{:.2}", sum_cgst),
        format!("{:.2}", sum_sgst),
        format!("{:.2}", sum_igst),
        format!("{:.2}", sum_cess),
        format!("{:.2}", sum_total),
        "".into(),
        "".into(),
        "".into(),
        "".into(),
    ]);

    let xlsx_bytes = build_minimal_xlsx(&rows);
    let mut f = File::create(path).map_err(|e| format!("Failed to create Excel file: {}", e))?;
    f.write_all(&xlsx_bytes)
        .map_err(|e| format!("Failed to write Excel file: {}", e))?;
    Ok(count)
}

pub fn export_audit_to_excel(path: &Path, report: &AuditReport) -> Result<(), String> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    rows.push(vec![
        format!("{} — Indian Accounting Standard Audit Pack", report.company_name),
        report.period_label.clone(),
        format!("{} to {}", report.from_date, report.to_date),
    ]);
    rows.push(vec![
        "Standard".into(),
        "Audit Check".into(),
        "Status".into(),
        "Details".into(),
    ]);
    for c in &report.checks {
        rows.push(vec![
            c.standard.clone(),
            c.title.clone(),
            c.status.label().into(),
            c.detail.clone(),
        ]);
    }
    rows.push(vec![
        "SUMMARY".into(),
        format!("Vouchers: {}", report.voucher_count),
        format!("Sales: {:.2}", report.period_sales),
        format!("Net Profit: {:.2} | Closing Stock: {:.2}", report.period_net_profit, report.closing_stock),
    ]);
    let xlsx_bytes = build_minimal_xlsx(&rows);
    let mut f = File::create(path).map_err(|e| format!("Failed to create Audit Excel: {}", e))?;
    f.write_all(&xlsx_bytes)
        .map_err(|e| format!("Failed to write Audit Excel: {}", e))?;
    Ok(())
}

fn sanitize_excel_formula_cell(s: &str) -> String {
    let trimmed = s.trim_start();
    if trimmed.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{}", s)
    } else {
        s.to_string()
    }
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        // Strip disallowed XML 1.0 control characters
        if matches!(ch as u32, 0x00..=0x08 | 0x0B..=0x0C | 0x0E..=0x1F) {
            continue;
        }
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn col_letter(mut col_idx: usize) -> String {
    let mut out = String::new();
    col_idx += 1;
    while col_idx > 0 {
        let rem = (col_idx - 1) % 26;
        out.insert(0, (b'A' + rem as u8) as char);
        col_idx = (col_idx - 1) / 26;
    }
    out
}

fn build_minimal_xlsx(rows: &[Vec<String>]) -> Vec<u8> {
    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#;

    let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;

    let workbook = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Invoice Register" sheetId="1" r:id="rId1"/>
  </sheets>
</workbook>"#;

    let wb_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#;

    let mut sheet = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#,
    );
    for (r_idx, row) in rows.iter().enumerate() {
        sheet.push_str(&format!("<row r=\"{}\">", r_idx + 1));
        for (c_idx, val) in row.iter().enumerate() {
            let cell_ref = format!("{}{}", col_letter(c_idx), r_idx + 1);
            if r_idx >= 2 && (8..=13).contains(&c_idx) {
                if let Ok(num) = val.parse::<f64>() {
                    if num.is_finite() {
                        sheet.push_str(&format!("<c r=\"{}\"><v>{:.2}</v></c>", cell_ref, num));
                        continue;
                    }
                }
            }
            let safe_val = sanitize_excel_formula_cell(val);
            sheet.push_str(&format!(
                "<c r=\"{}\" t=\"inlineStr\"><is><t>{}</t></is></c>",
                cell_ref,
                xml_escape(&safe_val)
            ));
        }
        sheet.push_str("</row>");
    }
    sheet.push_str("</sheetData></worksheet>");

    build_zip(&[
        ("[Content_Types].xml", content_types.as_bytes()),
        ("_rels/.rels", root_rels.as_bytes()),
        ("xl/workbook.xml", workbook.as_bytes()),
        ("xl/_rels/workbook.xml.rels", wb_rels.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ])
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFFFFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB88320 & mask);
        }
    }
    !crc
}

fn build_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for &(name, data) in files {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let size = data.len() as u32;
        let name_bytes = name.as_bytes();
        let name_len = name_bytes.len() as u16;

        // Local file header (STORE method = 0)
        out.extend_from_slice(&0x04034B50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // method: store
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory header
        central.extend_from_slice(&0x02014B50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&name_len.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    let count = files.len() as u16;
    out.extend_from_slice(&central);

    // End of central directory
    out.extend_from_slice(&0x06054B50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());

    out
}
