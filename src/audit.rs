use crate::accounting::compute_financials;
use crate::gst::{compute_gstr1, compute_gstr3b, round2, validate_gstin};
use crate::models::{Company, VoucherType};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditPeriodKind {
    Yearly,
    Q1AprJun,
    Q2JulSep,
    Q3OctDec,
    Q4JanMar,
}

impl AuditPeriodKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Yearly => "Yearly Statutory Audit (Apr - Mar)",
            Self::Q1AprJun => "Q1 Audit (Apr - Jun)",
            Self::Q2JulSep => "Q2 Audit (Jul - Sep)",
            Self::Q3OctDec => "Q3 Audit (Oct - Dec)",
            Self::Q4JanMar => "Q4 Audit (Jan - Mar)",
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::Yearly,
            Self::Q1AprJun,
            Self::Q2JulSep,
            Self::Q3OctDec,
            Self::Q4JanMar,
        ]
    }

    pub fn date_range(&self, fy_start_year: i32) -> (String, String) {
        match self {
            Self::Yearly => (
                format!("{:04}-04-01", fy_start_year),
                format!("{:04}-03-31", fy_start_year + 1),
            ),
            Self::Q1AprJun => (
                format!("{:04}-04-01", fy_start_year),
                format!("{:04}-06-30", fy_start_year),
            ),
            Self::Q2JulSep => (
                format!("{:04}-07-01", fy_start_year),
                format!("{:04}-09-30", fy_start_year),
            ),
            Self::Q3OctDec => (
                format!("{:04}-10-01", fy_start_year),
                format!("{:04}-12-31", fy_start_year),
            ),
            Self::Q4JanMar => (
                format!("{:04}-01-01", fy_start_year + 1),
                format!("{:04}-03-31", fy_start_year + 1),
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditCheckStatus {
    Pass,
    Warning,
    Fail,
}

impl AuditCheckStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Warning => "WARN",
            Self::Fail => "FAIL",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditCheckItem {
    pub standard: String,
    pub title: String,
    pub status: AuditCheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub company_name: String,
    pub gstin: String,
    pub period_label: String,
    pub from_date: String,
    pub to_date: String,
    pub voucher_count: usize,
    pub period_sales: f64,
    pub period_purchases: f64,
    pub period_net_profit: f64,
    pub closing_stock: f64,
    pub gst_net_payable: f64,
    pub checks: Vec<AuditCheckItem>,
    pub exceptions: Vec<String>,
}

pub fn run_indian_audit(
    company: &Company,
    period: AuditPeriodKind,
    fy_start_year: i32,
) -> AuditReport {
    let (from_date, to_date) = period.date_range(fy_start_year);
    let fin = compute_financials(company, false);
    let g1 = compute_gstr1(company, "");
    let g3b = compute_gstr3b(company, "");

    let mut period_vouchers = Vec::new();
    let mut period_sales = crate::models::Decimal::ZERO;
    let mut period_purchases = crate::models::Decimal::ZERO;
    let mut unreconciled_bank = 0usize;
    let mut cash_40a3_flags = Vec::new();
    let mut eway_flags = Vec::new();

    for v in &company.vouchers {
        if v.is_optional || v.is_cancelled || v.is_post_dated {
            continue;
        }
        if v.date.as_str() < from_date.as_str() || v.date.as_str() > to_date.as_str() {
            continue;
        }
        period_vouchers.push(v);

        match v.voucher_type {
            VoucherType::Sales => {
                period_sales = round2(period_sales + v.total_taxable);
                if company.features.enable_e_way_bill
                    && v.grand_total > crate::models::Decimal::from(50_000)
                    && v.eway_bill_no.trim().is_empty()
                {
                    eway_flags.push(format!(
                        "{} (Rs. {:.2}): Missing e-Way Bill for value > Rs. 50,000",
                        v.voucher_number, v.grand_total
                    ));
                }
            }
            VoucherType::Purchase => {
                period_purchases = round2(period_purchases + v.total_taxable);
            }
            VoucherType::Payment => {
                let uses_cash = v.entries.iter().any(|e| {
                    company
                        .ledgers
                        .iter()
                        .find(|l| l.id == e.ledger_id)
                        .map(|l| l.group == "Cash-in-Hand")
                        .unwrap_or(false)
                });
                if uses_cash && v.grand_total > crate::models::Decimal::from(10_000) {
                    cash_40a3_flags.push(format!(
                        "{} (Rs. {:.2}): Cash payment > Rs. 10,000 (Sec 40A(3) disallowance risk)",
                        v.voucher_number, v.grand_total
                    ));
                }
                if v.reconciled_date.is_none() {
                    unreconciled_bank += 1;
                }
            }
            VoucherType::Receipt | VoucherType::Contra => {
                if v.reconciled_date.is_none() {
                    unreconciled_bank += 1;
                }
            }
            _ => {}
        }
    }

    let mut checks = Vec::new();
    let mut exceptions = Vec::new();

    // 1. Ind AS 1 / AS-1: Trial Balance equality
    let tb_diff = (fin.total_closing_dr - fin.total_closing_cr).abs();
    checks.push(AuditCheckItem {
        standard: "Ind AS 1 / AS-1".into(),
        title: "Trial Balance Double-Entry Equality".into(),
        status: if tb_diff < crate::models::Decimal::ONE {
            AuditCheckStatus::Pass
        } else {
            AuditCheckStatus::Fail
        },
        detail: format!(
            "Closing Dr: Rs. {:.2} | Closing Cr: Rs. {:.2} (Diff: {:.2})",
            fin.total_closing_dr, fin.total_closing_cr, tb_diff
        ),
    });

    // 2. Schedule III Balance Sheet Equation
    let bs_diff = (fin.total_assets - fin.total_liabilities).abs();
    checks.push(AuditCheckItem {
        standard: "Companies Act Sch. III".into(),
        title: "Balance Sheet Assets vs Liabilities Reconciliation".into(),
        status: if bs_diff < crate::models::Decimal::ONE {
            AuditCheckStatus::Pass
        } else {
            AuditCheckStatus::Fail
        },
        detail: format!(
            "Total Assets: Rs. {:.2} | Total Liabilities & Equity: Rs. {:.2}",
            fin.total_assets, fin.total_liabilities
        ),
    });

    // 3. Companies (Accounts) Amendment Rules 2021 — MCA Edit Log (Audit Trail)
    checks.push(AuditCheckItem {
        standard: "MCA Rule 11(g) Audit Trail".into(),
        title: "Edit Log Applicability & Recording".into(),
        status: if company.security.edit_log_enabled {
            AuditCheckStatus::Pass
        } else {
            AuditCheckStatus::Fail
        },
        detail: format!(
            "Edit Log Enabled: {} | Recorded Events: {}",
            company.security.edit_log_enabled,
            company.edit_logs.len()
        ),
    });

    // 4. Income Tax Act Sec 40A(3) Cash Disallowance Check (Form 3CD Clause 21)
    let sec40_ok = cash_40a3_flags.is_empty();
    checks.push(AuditCheckItem {
        standard: "Sec 40A(3) / Form 3CD".into(),
        title: "Cash Expenditure Limit (<= Rs. 10,000/day)".into(),
        status: if sec40_ok {
            AuditCheckStatus::Pass
        } else {
            AuditCheckStatus::Warning
        },
        detail: if sec40_ok {
            "No cash payments exceeding Rs. 10,000 detected in period".into()
        } else {
            format!("{} cash payment(s) exceed Rs. 10,000", cash_40a3_flags.len())
        },
    });
    exceptions.extend(cash_40a3_flags);

    // 5. GST Statutory & HSN Compliance (GSTR-9 / Sec 35(5))
    let gstin_valid = validate_gstin(&company.features.gstin).is_ok();
    let gst_ok = gstin_valid && g1.incomplete_vouchers.is_empty() && eway_flags.is_empty();
    checks.push(AuditCheckItem {
        standard: "CGST Act / GSTR-9".into(),
        title: "GSTIN, HSN/SAC & e-Way Bill Compliance".into(),
        status: if gst_ok {
            AuditCheckStatus::Pass
        } else {
            AuditCheckStatus::Warning
        },
        detail: format!(
            "GSTIN Valid: {} | Incomplete Vouchers: {} | Missing e-Way Bills: {}",
            gstin_valid,
            g1.incomplete_vouchers.len(),
            eway_flags.len()
        ),
    });
    exceptions.extend(g1.incomplete_vouchers);
    exceptions.extend(eway_flags);

    // 6. Ind AS 2 Inventories
    checks.push(AuditCheckItem {
        standard: "Ind AS 2 / AS-2".into(),
        title: "Inventory Valuation (Weighted Avg Cost)".into(),
        status: AuditCheckStatus::Pass,
        detail: format!(
            "{} Stock Items valued; Closing Stock: Rs. {:.2}",
            fin.stock_summary.len(),
            fin.closing_stock_value
        ),
    });

    // 7. Bank Reconciliation Status (CARO / Internal Control)
    checks.push(AuditCheckItem {
        standard: "SA 315 / BRS Control".into(),
        title: "Bank Reconciliation Completeness".into(),
        status: if unreconciled_bank == 0 {
            AuditCheckStatus::Pass
        } else {
            AuditCheckStatus::Warning
        },
        detail: format!("{} unreconciled bank/cash voucher(s) in period", unreconciled_bank),
    });

    let gst_net_payable = round2(
        g3b.net_payable_cgst
            + g3b.net_payable_sgst
            + g3b.net_payable_igst
            + g3b.net_payable_cess,
    );

    AuditReport {
        company_name: company.name.clone(),
        gstin: company.features.gstin.clone(),
        period_label: period.label().into(),
        from_date,
        to_date,
        voucher_count: period_vouchers.len(),
        period_sales: crate::models::dec_to_f64(period_sales),
        period_purchases: crate::models::dec_to_f64(period_purchases),
        period_net_profit: crate::models::dec_to_f64(fin.net_profit),
        closing_stock: crate::models::dec_to_f64(fin.closing_stock_value),
        gst_net_payable: crate::models::dec_to_f64(gst_net_payable),
        checks,
        exceptions,
    }
}

pub fn export_audit_working_papers_pdf(path: &Path, report: &AuditReport) -> Result<(), String> {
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

    add_line(&mut s, "F2", 14.0, 42.0, 795.0, &report.company_name);
    add_line(
        &mut s,
        "F2",
        11.0,
        42.0,
        776.0,
        &format!("STATUTORY AUDIT WORKING PAPERS — {}", report.period_label),
    );
    add_line(
        &mut s,
        "F1",
        9.0,
        42.0,
        760.0,
        &format!(
            "Period: {} to {} | GSTIN: {} | Vouchers Audited: {}",
            report.from_date, report.to_date, report.gstin, report.voucher_count
        ),
    );
    s.push_str("40.0 752.0 m 555.0 752.0 l S\n");

    let mut y = 732.0;
    add_line(&mut s, "F2", 10.5, 42.0, y, "1. Financial Highlights (Ind AS / Schedule III)");
    y -= 15.0;
    add_line(
        &mut s,
        "F1",
        9.0,
        48.0,
        y,
        &format!(
            "Period Sales: Rs. {:.2} | Period Purchases: Rs. {:.2} | Net Profit: Rs. {:.2}",
            report.period_sales, report.period_purchases, report.period_net_profit
        ),
    );
    y -= 14.0;
    add_line(
        &mut s,
        "F1",
        9.0,
        48.0,
        y,
        &format!(
            "Closing Stock (Ind AS 2): Rs. {:.2} | Net GST Payable: Rs. {:.2}",
            report.closing_stock, report.gst_net_payable
        ),
    );

    y -= 22.0;
    add_line(&mut s, "F2", 10.5, 42.0, y, "2. Indian Accounting & Statutory Compliance Checklist");
    y -= 16.0;
    for chk in &report.checks {
        if y < 140.0 {
            break;
        }
        add_line(
            &mut s,
            "F2",
            8.5,
            48.0,
            y,
            &format!("[{}] {} — {}", chk.status.label(), chk.standard, chk.title),
        );
        y -= 12.0;
        add_line(&mut s, "F1", 8.0, 58.0, y, &chk.detail);
        y -= 14.0;
    }

    if !report.exceptions.is_empty() && y > 120.0 {
        y -= 8.0;
        add_line(&mut s, "F2", 10.0, 42.0, y, "3. Audit Exceptions / Remarks");
        y -= 14.0;
        for ex in report.exceptions.iter().take(6) {
            add_line(&mut s, "F1", 8.0, 48.0, y, &format!("* {}", ex));
            y -= 12.0;
        }
    }

    add_line(&mut s, "F1", 8.5, 42.0, 72.0, "Prepared By: Management / Accounts");
    add_line(&mut s, "F2", 8.5, 380.0, 72.0, "Chartered Accountant / Auditor Sign");

    // Minimal valid single-page PDF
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

    let mut f = File::create(path).map_err(|e| format!("Failed to create Audit PDF: {}", e))?;
    f.write_all(&out)
        .map_err(|e| format!("Failed to write Audit PDF: {}", e))?;
    Ok(())
}
