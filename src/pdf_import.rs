use crate::gst::{is_inter_state, round2, state_name_from_code, validate_gstin};
use crate::models::{Company, DrCr, Ledger, Voucher, VoucherLedgerEntry, VoucherMode, VoucherType};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ParsedPdfInvoice {
    pub invoice_number: String,
    pub date: String,
    pub party_name: String,
    pub party_gstin: String,
    pub place_of_supply_code: String,
    pub taxable_value: f64,
    pub cgst: f64,
    pub sgst: f64,
    pub igst: f64,
    pub grand_total: f64,
    #[allow(dead_code)]
    pub raw_text_preview: String,
}

pub fn parse_pdf_invoice_file(path: &Path) -> Result<ParsedPdfInvoice, String> {
    let meta = fs::metadata(path).map_err(|e| format!("Could not inspect PDF file: {}", e))?;
    if !meta.is_file() || meta.len() > 25 * 1024 * 1024 {
        return Err("PDF file must be a regular file under 25 MB".into());
    }
    let bytes = fs::read(path).map_err(|e| format!("Could not read PDF file: {}", e))?;
    if !bytes.starts_with(b"%PDF") {
        return Err("Selected file is not a valid PDF (%PDF header missing)".into());
    }
    let text = extract_pdf_text(&bytes);
    if text.trim().is_empty() {
        return Err("No extractable text found in PDF (scanned image PDFs require OCR)".into());
    }
    Ok(parse_invoice_text(&text))
}

fn extract_pdf_text(bytes: &[u8]) -> String {
    let raw = String::from_utf8_lossy(bytes);
    let mut collected = String::new();

    // Extract literal strings (...) inside BT ... ET or general PDF streams
    let mut i = 0;
    let b = raw.as_bytes();
    while i < b.len() {
        if b[i] == b'(' {
            i += 1;
            let mut s = String::new();
            while i < b.len() {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 1;
                    s.push(b[i] as char);
                    i += 1;
                } else if b[i] == b')' {
                    break;
                } else {
                    if b[i].is_ascii_graphic() || b[i] == b' ' {
                        s.push(b[i] as char);
                    }
                    i += 1;
                }
            }
            if !s.trim().is_empty() {
                collected.push_str(&s);
                collected.push('\n');
            }
        }
        i += 1;
    }
    collected
}

pub fn parse_invoice_text(text: &str) -> ParsedPdfInvoice {
    let mut inv_no = "IMP/26-27/001".to_string();
    let mut date = "2026-11-27".to_string();
    let mut party_name = "Imported Vendor / Party".to_string();
    let mut party_gstin = String::new();
    let mut pos_code = "27".to_string();
    let mut taxable = 0.0;
    let mut cgst = 0.0;
    let mut sgst = 0.0;
    let mut igst = 0.0;
    let mut grand_total = 0.0;

    let lines: Vec<&str> = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    for (idx, line) in lines.iter().enumerate() {
        let lower = line.to_lowercase();
        if lower.contains("invoice no") || lower.contains("inv no") {
            if let Some(val) = line.split(':').nth(1) {
                let v = val.trim();
                if !v.is_empty() {
                    inv_no = v.to_string();
                }
            }
        }
        if lower.starts_with("date:") || lower.contains("date:") {
            if let Some(val) = line.split(':').nth(1) {
                let v = val.trim();
                if v.len() >= 8 {
                    date = v.chars().take(10).collect();
                }
            }
        }
        if (lower.contains("buyer") || lower.contains("bill to")) && idx + 1 < lines.len() {
            let next = lines[idx + 1].trim();
            if !next.is_empty() && !next.to_lowercase().contains("gstin") {
                party_name = next.to_string();
            }
        }
        // Detect 15-char Indian GSTIN anywhere in line
        for token in line.split_whitespace() {
            let clean = token.trim_matches(|c: char| !c.is_ascii_alphanumeric());
            if clean.len() == 15 && validate_gstin(clean).is_ok() {
                // Take the second or party GSTIN if multiple appear
                party_gstin = clean.to_string();
                pos_code = clean[0..2].to_string();
            }
        }
        if lower.contains("taxable value") || lower.contains("taxable:") {
            if let Some(n) = extract_number_after(&lower, "taxable") {
                taxable = n;
            }
        }
        if lower.contains("cgst:") {
            if let Some(n) = extract_number_after(&lower, "cgst:") {
                cgst = n;
            }
        }
        if lower.contains("sgst") && lower.contains(':') {
            if let Some(n) = extract_number_after(&lower, "sgst") {
                sgst = n;
            }
        }
        if lower.contains("igst:") {
            if let Some(n) = extract_number_after(&lower, "igst:") {
                igst = n;
            }
        }
        if lower.contains("grand total") {
            if let Some(n) = extract_number_after(&lower, "grand total") {
                grand_total = n;
            }
        }
    }

    if grand_total == 0.0 {
        grand_total = round2(taxable + cgst + sgst + igst);
    }
    if taxable == 0.0 && grand_total > 0.0 {
        taxable = round2(grand_total - cgst - sgst - igst);
    }

    ParsedPdfInvoice {
        invoice_number: inv_no,
        date,
        party_name,
        party_gstin,
        place_of_supply_code: pos_code,
        taxable_value: round2(taxable),
        cgst: round2(cgst),
        sgst: round2(sgst),
        igst: round2(igst),
        grand_total: round2(grand_total),
        raw_text_preview: lines.iter().take(12).copied().collect::<Vec<_>>().join(" | "),
    }
}

fn extract_number_after(s: &str, key: &str) -> Option<f64> {
    let pos = s.find(key)?;
    let tail = &s[pos + key.len()..];
    for tok in tail.split_whitespace() {
        let cleaned: String = tok
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if let Ok(v) = cleaned.parse::<f64>() {
            if v.is_finite() {
                return Some(v);
            }
        }
    }
    None
}

pub fn convert_parsed_invoice_to_journal(
    company: &mut Company,
    parsed: &ParsedPdfInvoice,
    as_purchase_expense: bool,
) -> Voucher {
    // Find or create party ledger
    let party_id = if let Some(l) = company
        .ledgers
        .iter()
        .find(|l| l.name.eq_ignore_ascii_case(&parsed.party_name))
    {
        l.id.clone()
    } else {
        let lid = format!("l_imp_{}", chrono::Utc::now().timestamp_millis());
        let group = if as_purchase_expense {
            "Sundry Creditors"
        } else {
            "Sundry Debtors"
        };
        company.ledgers.push(Ledger {
            id: lid.clone(),
            name: parsed.party_name.clone(),
            group: group.into(),
            opening_balance: 0.0,
            opening_drcr: if as_purchase_expense { DrCr::Cr } else { DrCr::Dr },
            gstin: parsed.party_gstin.clone(),
            state: state_name_from_code(&parsed.place_of_supply_code).into(),
            state_code: parsed.place_of_supply_code.clone(),
            pan: String::new(),
            address: String::new(),
            phone: String::new(),
            email: String::new(),
            credit_limit: 0.0,
            gst_rate: 0.0,
            is_bank_ledger: false,
            maintain_bill_by_bill: false,
            default_credit_days: 0,
        });
        lid
    };

    let base_ledger_id = if as_purchase_expense {
        company
            .ledgers
            .iter()
            .find(|l| l.group == "Purchase Accounts" || l.group == "Indirect Expenses")
            .map(|l| l.id.clone())
            .unwrap_or_else(|| party_id.clone())
    } else {
        company
            .ledgers
            .iter()
            .find(|l| l.group == "Sales Accounts")
            .map(|l| l.id.clone())
            .unwrap_or_else(|| party_id.clone())
    };

    let mut entries = Vec::new();
    let exp_drcr = if as_purchase_expense { DrCr::Dr } else { DrCr::Cr };
    let party_drcr = if as_purchase_expense { DrCr::Cr } else { DrCr::Dr };

    let mut posted_sum = 0.0;
    if parsed.taxable_value > 0.0 {
        entries.push(VoucherLedgerEntry {
            ledger_id: base_ledger_id,
            drcr: exp_drcr,
            amount: parsed.taxable_value,
            cost_centre: String::new(),
        });
        posted_sum = round2(posted_sum + parsed.taxable_value);
    }
    if parsed.cgst > 0.0 {
        if let Some(l) = company.ledgers.iter().find(|l| l.name == "CGST") {
            entries.push(VoucherLedgerEntry {
                ledger_id: l.id.clone(),
                drcr: exp_drcr,
                amount: parsed.cgst,
                cost_centre: String::new(),
            });
            posted_sum = round2(posted_sum + parsed.cgst);
        }
    }
    if parsed.sgst > 0.0 {
        if let Some(l) = company.ledgers.iter().find(|l| l.name == "SGST") {
            entries.push(VoucherLedgerEntry {
                ledger_id: l.id.clone(),
                drcr: exp_drcr,
                amount: parsed.sgst,
                cost_centre: String::new(),
            });
            posted_sum = round2(posted_sum + parsed.sgst);
        }
    }
    if parsed.igst > 0.0 {
        if let Some(l) = company.ledgers.iter().find(|l| l.name == "IGST") {
            entries.push(VoucherLedgerEntry {
                ledger_id: l.id.clone(),
                drcr: exp_drcr,
                amount: parsed.igst,
                cost_centre: String::new(),
            });
            posted_sum = round2(posted_sum + parsed.igst);
        }
    }
    let party_amount = if posted_sum > 0.0 {
        posted_sum
    } else {
        parsed.grand_total
    };
    entries.push(VoucherLedgerEntry {
        ledger_id: party_id.clone(),
        drcr: party_drcr,
        amount: party_amount,
        cost_centre: String::new(),
    });

    let _inter = is_inter_state(&company.state_code, &parsed.place_of_supply_code);

    Voucher {
        id: format!("v_jrn_{}", chrono::Utc::now().timestamp_millis()),
        voucher_type: VoucherType::Journal,
        voucher_number: format!("JRN/IMP/{}", parsed.invoice_number),
        date: parsed.date.clone(),
        mode: VoucherMode::AsVoucher,
        party_ledger_id: party_id,
        sales_or_purchase_ledger_id: String::new(),
        place_of_supply: state_name_from_code(&parsed.place_of_supply_code).into(),
        place_of_supply_code: parsed.place_of_supply_code.clone(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries,
        items: Vec::new(),
        total_taxable: parsed.taxable_value,
        total_cgst: parsed.cgst,
        total_sgst: parsed.sgst,
        total_igst: parsed.igst,
        total_cess: 0.0,
        grand_total: parsed.grand_total,
        narration: format!(
            "Journal entry imported from PDF Invoice {} ({})",
            parsed.invoice_number, parsed.party_name
        ),
        irn: String::new(),
        ack_no: String::new(),
        ack_date: String::new(),
        eway_bill_no: String::new(),
        bank_account_id: String::new(),
        cheque_no: String::new(),
        reconciled_date: None,
        bank_ref: String::new(),
        bill_allocations: Vec::new(),
        bank_tx_type: crate::models::BankTransactionType::Cheque,
        round_off: 0.0,
    }
}
