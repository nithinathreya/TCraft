use crate::gst::round2;
use crate::models::{Company, DrCr, Voucher, VoucherLedgerEntry, VoucherMode, VoucherType};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankStatementRow {
    pub id: String,
    pub date: String,
    pub description: String,
    pub instrument_no: String,
    pub withdrawal: f64,
    pub deposit: f64,
    pub matched_voucher_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrsSummary {
    pub bank_name: String,
    pub balance_as_per_books: f64,
    pub unpresented_cheques_add: f64,   // Payments/Contra out not cleared in bank
    pub uncredited_deposits_less: f64, // Receipts/Contra in not cleared in bank
    pub balance_as_per_bank: f64,
    pub reconciled_count: usize,
    pub unreconciled_count: usize,
}

pub fn compute_brs_summary(company: &Company, bank_ledger_id: &str) -> BrsSummary {
    let bank_ledger = company.ledgers.iter().find(|l| l.id == bank_ledger_id);
    let bank_name = bank_ledger
        .map(|l| l.name.clone())
        .unwrap_or_else(|| "All Bank Accounts".into());

    let mut book_bal = bank_ledger
        .map(|l| match l.opening_drcr {
            DrCr::Dr => l.opening_balance,
            DrCr::Cr => -l.opening_balance,
        })
        .unwrap_or(crate::models::Decimal::ZERO);

    let mut unpresented_add = crate::models::Decimal::ZERO;
    let mut uncredited_less = crate::models::Decimal::ZERO;
    let mut reconciled_count = 0usize;
    let mut unreconciled_count = 0usize;

    for v in &company.vouchers {
        if v.is_optional || v.is_cancelled || v.is_post_dated {
            continue;
        }
        if !matches!(
            v.voucher_type,
            VoucherType::Receipt | VoucherType::Payment | VoucherType::Contra
        ) {
            continue;
        }

        // Check if this voucher touches the selected bank ledger (or any bank ledger if none specified)
        let mut net_bank_effect = crate::models::Decimal::ZERO;
        let mut touches = false;
        for e in &v.entries {
            let is_target = if bank_ledger_id.is_empty() {
                company
                    .ledgers
                    .iter()
                    .find(|l| l.id == e.ledger_id)
                    .map(|l| l.group == "Bank Accounts")
                    .unwrap_or(false)
            } else {
                e.ledger_id == bank_ledger_id
            };
            if is_target {
                touches = true;
                match e.drcr {
                    DrCr::Dr => net_bank_effect += e.amount,
                    DrCr::Cr => net_bank_effect -= e.amount,
                }
            }
        }
        if !touches {
            continue;
        }

        book_bal = round2(book_bal + net_bank_effect);

        if v.reconciled_date.is_some() {
            reconciled_count += 1;
        } else {
            unreconciled_count += 1;
            if net_bank_effect < crate::models::Decimal::ZERO {
                // Payment issued but not yet presented in bank -> ADD to Cash Book balance
                unpresented_add = round2(unpresented_add + (-net_bank_effect));
            } else if net_bank_effect > crate::models::Decimal::ZERO {
                // Deposit / Receipt recorded in books but not yet cleared by bank -> DEDUCT
                uncredited_less = round2(uncredited_less + net_bank_effect);
            }
        }
    }

    let balance_as_per_bank = round2(book_bal + unpresented_add - uncredited_less);

    BrsSummary {
        bank_name,
        balance_as_per_books: crate::models::dec_to_f64(round2(book_bal)),
        unpresented_cheques_add: crate::models::dec_to_f64(unpresented_add),
        uncredited_deposits_less: crate::models::dec_to_f64(uncredited_less),
        balance_as_per_bank: crate::models::dec_to_f64(balance_as_per_bank),
        reconciled_count,
        unreconciled_count,
    }
}

pub fn parse_bank_statement_csv(csv_text: &str) -> Vec<BankStatementRow> {
    let mut rows = Vec::new();
    for (idx, line) in csv_text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cols: Vec<&str> = trimmed.split(',').map(|c| c.trim()).collect();
        if cols.len() < 4 {
            continue;
        }
        // Skip header row
        if idx == 0 && cols[0].to_lowercase().contains("date") {
            continue;
        }
        let date = cols[0].to_string();
        let desc = cols[1].to_string();
        let instr = cols[2].to_string();
        let withdrawal: f64 = cols[3].parse().unwrap_or(0.0);
        let deposit: f64 = cols.get(4).and_then(|s| s.parse().ok()).unwrap_or(0.0);
        rows.push(BankStatementRow {
            id: format!("bsr_{}", idx),
            date,
            description: desc,
            instrument_no: instr,
            withdrawal: crate::models::dec_to_f64(round2(crate::models::dec(withdrawal))),
            deposit: crate::models::dec_to_f64(round2(crate::models::dec(deposit))),
            matched_voucher_id: None,
        });
    }
    rows
}

pub fn auto_reconcile_statement(
    company: &mut Company,
    stmt_rows: &mut [BankStatementRow],
) -> usize {
    let mut matched_count = 0usize;

    for row in stmt_rows.iter_mut() {
        if row.matched_voucher_id.is_some() {
            continue;
        }
        let stmt_amt = if row.deposit > 0.0 {
            row.deposit
        } else {
            row.withdrawal
        };
        if stmt_amt <= 0.0 {
            continue;
        }

        // Priority 1: Instrument / Cheque No + Amount match
        let mut found_idx = company.vouchers.iter().position(|v| {
            !v.is_optional
                && !v.is_cancelled
                && v.reconciled_date.is_none()
                && !row.instrument_no.is_empty()
                && !v.cheque_no.is_empty()
                && v.cheque_no.eq_ignore_ascii_case(&row.instrument_no)
                && (v.grand_total - crate::models::dec(stmt_amt)).abs() < crate::models::dec(0.01)
        });

        // Priority 2: Exact Amount + Type match (Receipt for deposit, Payment for withdrawal)
        if found_idx.is_none() {
            found_idx = company.vouchers.iter().position(|v| {
                let type_ok = if row.deposit > 0.0 {
                    matches!(v.voucher_type, VoucherType::Receipt | VoucherType::Contra)
                } else {
                    matches!(v.voucher_type, VoucherType::Payment | VoucherType::Contra)
                };
                type_ok
                    && !v.is_optional
                    && !v.is_cancelled
                    && v.reconciled_date.is_none()
                    && (v.grand_total - crate::models::dec(stmt_amt)).abs() < crate::models::dec(0.01)
            });
        }

        if let Some(vi) = found_idx {
            let vid = company.vouchers[vi].id.clone();
            company.vouchers[vi].reconciled_date = Some(row.date.clone());
            company.vouchers[vi].bank_ref = row.description.clone();
            row.matched_voucher_id = Some(vid);
            matched_count += 1;
        }
    }

    matched_count
}

pub fn create_spot_voucher_from_statement(
    company: &mut Company,
    row: &mut BankStatementRow,
    bank_ledger_id: &str,
) -> String {
    let is_deposit = row.deposit > 0.0;
    let amt = if is_deposit { row.deposit } else { row.withdrawal };
    let vtype = if is_deposit {
        VoucherType::Receipt
    } else {
        VoucherType::Payment
    };

    let counter_ledger_id = if is_deposit {
        company
            .ledgers
            .iter()
            .find(|l| l.group == "Indirect Incomes" || l.group == "Sundry Debtors")
            .map(|l| l.id.clone())
            .unwrap_or_else(|| bank_ledger_id.to_string())
    } else {
        company
            .ledgers
            .iter()
            .find(|l| l.group == "Indirect Expenses" || l.group == "Sundry Creditors")
            .map(|l| l.id.clone())
            .unwrap_or_else(|| bank_ledger_id.to_string())
    };

    let amt_dec = crate::models::dec(amt);
    let (e1, e2) = if is_deposit {
        (
            VoucherLedgerEntry { ledger_id: bank_ledger_id.into(), drcr: DrCr::Dr, amount: amt_dec, cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: counter_ledger_id, drcr: DrCr::Cr, amount: amt_dec, cost_centre: String::new() },
        )
    } else {
        (
            VoucherLedgerEntry { ledger_id: counter_ledger_id, drcr: DrCr::Dr, amount: amt_dec, cost_centre: String::new() },
            VoucherLedgerEntry { ledger_id: bank_ledger_id.into(), drcr: DrCr::Cr, amount: amt_dec, cost_centre: String::new() },
        )
    };

    let count = company
        .vouchers
        .iter()
        .filter(|v| v.voucher_type == vtype)
        .count()
        + 1;
    let prefix = if is_deposit { "RCT" } else { "PMT" };
    let vno = format!("{}/BRS/{:03}", prefix, count);
    let vid = format!("v_brs_{}", chrono::Utc::now().timestamp_millis());

    let v = Voucher {
        id: vid.clone(),
        voucher_type: vtype,
        voucher_number: vno.clone(),
        date: row.date.clone(),
        mode: VoucherMode::AsVoucher,
        party_ledger_id: String::new(),
        sales_or_purchase_ledger_id: String::new(),
        place_of_supply: company.state.clone(),
        place_of_supply_code: company.state_code.clone(),
        reverse_charge: false,
        is_post_dated: false,
        is_optional: false,
        is_cancelled: false,
        entries: vec![e1, e2],
        items: Vec::new(),
        total_taxable: amt_dec,
        total_cgst: crate::models::Decimal::ZERO,
        total_sgst: crate::models::Decimal::ZERO,
        total_igst: crate::models::Decimal::ZERO,
        total_cess: crate::models::Decimal::ZERO,
        grand_total: amt_dec,
        narration: format!("Spot entry from Bank Statement: {}", row.description),
        irn: String::new(),
        ack_no: String::new(),
        ack_date: String::new(),
        eway_bill_no: String::new(),
        bank_account_id: String::new(),
        cheque_no: row.instrument_no.clone(),
        reconciled_date: Some(row.date.clone()),
        bank_ref: row.description.clone(),
        bill_allocations: Vec::new(),
        bank_tx_type: crate::models::BankTransactionType::Cheque,
        round_off: crate::models::Decimal::ZERO,
        ..Default::default()
    };

    company.vouchers.push(v);
    row.matched_voucher_id = Some(vid);
    vno
}

pub fn export_brs_pdf(path: &Path, company: &Company, brs: &BrsSummary) -> Result<(), String> {
    let mut s = String::new();
    let esc = |t: &str| -> String {
        t.replace('₹', "Rs.")
            .replace('\\', "\\\\")
            .replace('(', "\\(")
            .replace(')', "\\)")
    };
    let add_line = |s: &mut String, font: &str, size: f32, x: f32, y: f32, text: &str| {
        s.push_str(&format!(
            "BT /{} {:.1} Tf {:.1} {:.1} Td ({}) Tj ET\n",
            font,
            size,
            x,
            y,
            esc(text)
        ));
    };

    add_line(&mut s, "F2", 14.0, 42.0, 795.0, &company.name);
    add_line(&mut s, "F2", 11.5, 42.0, 775.0, &format!("BANK RECONCILIATION STATEMENT (ICAI STANDARD) — {}", brs.bank_name));
    s.push_str("40.0 766.0 m 555.0 766.0 l S\n");

    let mut y = 742.0;
    add_line(&mut s, "F2", 10.0, 46.0, y, &format!("Balance as per Company Books (Cash Book):       Rs. {:.2}", brs.balance_as_per_books));
    y -= 20.0;
    add_line(&mut s, "F1", 10.0, 46.0, y, &format!("(+) Add: Cheques issued / Payments not yet cleared: Rs. {:.2}", brs.unpresented_cheques_add));
    y -= 18.0;
    add_line(&mut s, "F1", 10.0, 46.0, y, &format!("(-) Less: Cheques deposited / Receipts not cleared: Rs. {:.2}", brs.uncredited_deposits_less));
    y -= 14.0;
    s.push_str(&format!("46.0 {:.1} m 510.0 {:.1} l S\n", y, y));
    y -= 18.0;
    add_line(&mut s, "F2", 11.0, 46.0, y, &format!("(=) Balance as per Bank Statement (Pass Book):   Rs. {:.2}", brs.balance_as_per_bank));
    y -= 24.0;
    add_line(&mut s, "F1", 9.0, 46.0, y, &format!("Reconciled Vouchers: {}  |  Unreconciled Vouchers: {}", brs.reconciled_count, brs.unreconciled_count));

    let stream_bytes = s.as_bytes();
    let objs: Vec<Vec<u8>> = vec![
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec(),
        [
            format!("<< /Length {} >>\nstream\n", stream_bytes.len()).as_bytes(),
            stream_bytes,
            b"\nendstream",
        ]
        .concat(),
        b"<< /Type /Page /Parent 5 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 1 0 R /F2 2 0 R >> >> /Contents 3 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Catalog /Pages 5 0 R >>".to_vec(),
    ];

    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = vec![0usize];
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(o);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for off in offsets.iter().skip(1) {
        out.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 6 0 R >>\nstartxref\n{}\n%%EOF\n",
            objs.len() + 1,
            xref
        )
        .as_bytes(),
    );

    let mut f = File::create(path).map_err(|e| format!("Failed to create BRS PDF: {}", e))?;
    f.write_all(&out)
        .map_err(|e| format!("Failed to write BRS PDF: {}", e))?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChequeValidationResult {
    Valid,
    WarningLast5Leaves { remaining: u64 },
    WarningLastLeaf,
    ErrorOutOfRange(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChequeLeafStatus {
    Available,
    Issued,
    Cancelled,
}

impl ChequeLeafStatus {
    #[allow(dead_code)]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Available => "Available",
            Self::Issued => "Issued",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ChequeRegisterEntry {
    pub cheque_no: u64,
    pub status: ChequeLeafStatus,
    pub voucher_number: String,
    pub date: String,
    pub amount: f64,
}

/// Validates a cheque number against a bank account's configured cheque book ranges (Module 13).
pub fn validate_cheque_number(bank: &crate::models::BankAccount, cheque_no: &str) -> ChequeValidationResult {
    if bank.cheque_books.is_empty() {
        return ChequeValidationResult::Valid;
    }
    let Ok(num) = cheque_no.trim().parse::<u64>() else {
        return ChequeValidationResult::ErrorOutOfRange(
            "Cheque number must be numeric when cheque books are configured".into(),
        );
    };
    for book in &bank.cheque_books {
        if num >= book.from_no && num <= book.to_no {
            let remaining = book.to_no - num;
            if remaining == 0 {
                return ChequeValidationResult::WarningLastLeaf;
            }
            if remaining < 5 {
                return ChequeValidationResult::WarningLast5Leaves { remaining };
            }
            return ChequeValidationResult::Valid;
        }
    }
    ChequeValidationResult::ErrorOutOfRange(
        "The cheque number you entered is not in the selected cheque range".into(),
    )
}

/// Builds the complete cheque register across all configured cheque book ranges for a bank account.
pub fn build_cheque_register(bank: &crate::models::BankAccount, company: &Company) -> Vec<ChequeRegisterEntry> {
    let mut entries = Vec::new();
    for book in &bank.cheque_books {
        let span = book.to_no.saturating_sub(book.from_no).min(500);
        for num in book.from_no..=(book.from_no + span) {
            let num_str = num.to_string();
            let mut status = ChequeLeafStatus::Available;
            let mut voucher_number = String::new();
            let mut date = String::new();
            let mut amount = 0.0;
            for v in &company.vouchers {
                if v.bank_account_id == bank.id && v.cheque_no.trim() == num_str {
                    voucher_number = v.voucher_number.clone();
                    date = v.date.clone();
                    amount = crate::models::dec_to_f64(v.grand_total);
                    status = if v.is_cancelled {
                        ChequeLeafStatus::Cancelled
                    } else {
                        ChequeLeafStatus::Issued
                    };
                    break;
                }
            }
            entries.push(ChequeRegisterEntry {
                cheque_no: num,
                status,
                voucher_number,
                date,
                amount,
            });
        }
    }
    entries
}

/// Returns the next available (neither Issued nor Cancelled) cheque number across configured cheque books.
pub fn next_available_cheque_number(bank: &crate::models::BankAccount, company: &Company) -> Option<u64> {
    build_cheque_register(bank, company)
        .into_iter()
        .find(|e| e.status == ChequeLeafStatus::Available)
        .map(|e| e.cheque_no)
}

/// Auto-detect and parse OFX, QIF, CAMT.053 (XML), MT940, or CSV bank statements.
pub fn import_bank_statement_auto(
    path: &Path,
    company: &Company,
) -> Result<Vec<BankStatementRow>, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let parsed = match ext.as_str() {
        "ofx" | "qfx" => tcraft_accounting::parse_ofx_statement(&content),
        "qif" => tcraft_accounting::parse_qif_statement(&content),
        "xml" => tcraft_accounting::parse_camt053_statement(&content),
        "mt940" | "sta" | "txt" if content.contains(":61:") => {
            tcraft_accounting::parse_mt940_statement(&content)
        }
        _ => {
            if content.contains("<OFX>") || content.contains("<STMTTRN>") {
                tcraft_accounting::parse_ofx_statement(&content)
            } else if content.contains("<Ntry>") {
                tcraft_accounting::parse_camt053_statement(&content)
            } else if content.contains(":61:") {
                tcraft_accounting::parse_mt940_statement(&content)
            } else if content.trim_start().starts_with("!Type") {
                tcraft_accounting::parse_qif_statement(&content)
            } else {
                return Ok(Vec::new());
            }
        }
    };

    Ok(parsed
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            let matched_voucher_id = company
                .vouchers
                .iter()
                .find(|v| {
                    !v.is_cancelled
                        && !v.is_proforma
                        && (v.grand_total - (p.withdrawal + p.deposit)).abs()
                            <= crate::models::dec(1.0)
                        && (!p.reference.is_empty()
                            && (v.cheque_no == p.reference || v.bank_ref == p.reference))
                })
                .map(|v| v.id.clone());
            BankStatementRow {
                id: format!("stmt_{}_{}", i + 1, p.date),
                date: p.date,
                description: p.description,
                instrument_no: p.reference,
                withdrawal: crate::models::dec_to_f64(p.withdrawal),
                deposit: crate::models::dec_to_f64(p.deposit),
                matched_voucher_id,
            }
        })
        .collect())
}
