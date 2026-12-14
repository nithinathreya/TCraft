//! Core ERP Extensions: TDS/TCS Compliance, Budgets vs Actuals, Cost Centre P&L,
//! Overdue Interest Calculation, Inventory Batches/Reorder Alerts, Attendance Payroll,
//! Data Verification/Repair, and Financial Year Data Splitting.

use crate::accounting::{compute_financials, compute_stock_summary, ledger_closing_balance};
use crate::bill_allocation::{get_payables_ageing_report, get_receivables_ageing_report};
use crate::gst::round2;
use crate::models::{dec, Company, Decimal, DrCr, TdsTcsEntry};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct OverdueInterestRow {
    pub ledger_name: String,
    pub bill_name: String,
    pub is_receivable: bool,
    pub principal: Decimal,
    pub days_overdue: i64,
    pub interest_amount: Decimal,
}

/// Computes simple daily overdue interest (`principal * rate% * days / 365`) on pending bills.
pub fn compute_overdue_interest(
    company: &Company,
    annual_rate_pct: Decimal,
    as_of_date: &str,
) -> Vec<OverdueInterestRow> {
    let mut rows = Vec::new();
    let hundred = Decimal::from(100);
    let days_year = Decimal::from(365);
    for (is_recv, list) in [
        (true, get_receivables_ageing_report(company, as_of_date)),
        (false, get_payables_ageing_report(company, as_of_date)),
    ] {
        for led in list {
            for b in led.bills {
                if b.days_overdue > 0 && b.pending_amount > dec(0.01) {
                    let interest = round2(
                        b.pending_amount * (annual_rate_pct / hundred) * Decimal::from(b.days_overdue)
                            / days_year,
                    );
                    rows.push(OverdueInterestRow {
                        ledger_name: led.ledger_name.clone(),
                        bill_name: b.bill_name,
                        is_receivable: is_recv,
                        principal: b.pending_amount,
                        days_overdue: b.days_overdue,
                        interest_amount: interest,
                    });
                }
            }
        }
    }
    rows
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct BudgetVarianceRow {
    pub budget_name: String,
    pub target: String,
    pub period: String,
    pub budgeted: Decimal,
    pub actual: Decimal,
    pub variance: Decimal,
    pub utilization_pct: Decimal,
}

/// Compares configured budgets against actual ledger/group closing balances.
pub fn compute_budget_variance(company: &Company) -> Vec<BudgetVarianceRow> {
    let fin = compute_financials(company, false);
    let hundred = Decimal::from(100);
    company
        .budgets
        .iter()
        .map(|b| {
            let t = b.target_ledger_or_group.trim();
            let actual: Decimal = fin
                .trial_balance
                .iter()
                .filter(|lb| {
                    lb.ledger_name.eq_ignore_ascii_case(t) || lb.group.eq_ignore_ascii_case(t)
                })
                .map(|lb| (lb.closing_dr - lb.closing_cr).abs())
                .sum();
            let actual = round2(actual);
            let variance = round2(b.budgeted_amount - actual);
            let utilization_pct = if b.budgeted_amount > Decimal::ZERO {
                round2((actual / b.budgeted_amount) * hundred)
            } else {
                Decimal::ZERO
            };
            BudgetVarianceRow {
                budget_name: b.name.clone(),
                target: b.target_ledger_or_group.clone(),
                period: b.period.clone(),
                budgeted: round2(b.budgeted_amount),
                actual,
                variance,
                utilization_pct,
            }
        })
        .collect()
}

/// Computes Cost Centre-wise Dr/Cr totals from all active vouchers.
pub fn compute_cost_centre_summary(company: &Company) -> Vec<(String, Decimal, Decimal, Decimal)> {
    let mut map: BTreeMap<String, (Decimal, Decimal)> = BTreeMap::new();
    for v in &company.vouchers {
        if v.is_cancelled || v.is_optional {
            continue;
        }
        for e in &v.entries {
            let cc = e.cost_centre.trim();
            if cc.is_empty() {
                continue;
            }
            let entry = map.entry(cc.to_string()).or_insert((Decimal::ZERO, Decimal::ZERO));
            match e.drcr {
                DrCr::Dr => entry.0 += e.amount,
                DrCr::Cr => entry.1 += e.amount,
            }
        }
    }
    map.into_iter()
        .map(|(k, (dr, cr))| (k, round2(dr), round2(cr), round2(dr - cr)))
        .collect()
}

/// Computes TDS/TCS deduction rate (enforcing Sec 206AA 20% rate if PAN is missing for TDS).
pub fn compute_tds_tcs_tax(gross: Decimal, base_rate_pct: Decimal, pan: &str, is_tcs: bool) -> (Decimal, Decimal) {
    let eff_rate = if !is_tcs && pan.trim().len() != 10 {
        base_rate_pct.max(Decimal::from(20))
    } else {
        base_rate_pct.max(Decimal::ZERO)
    };
    let tax = round2(gross.max(Decimal::ZERO) * eff_rate / Decimal::from(100));
    (eff_rate, tax)
}

#[derive(Debug, Clone)]
pub struct TdsTcsSummary {
    pub tds_total: Decimal,
    pub tds_pending: Decimal,
    pub tcs_total: Decimal,
    pub tcs_pending: Decimal,
}

pub fn compute_tds_tcs_summary(entries: &[TdsTcsEntry]) -> TdsTcsSummary {
    let mut s = TdsTcsSummary {
        tds_total: Decimal::ZERO,
        tds_pending: Decimal::ZERO,
        tcs_total: Decimal::ZERO,
        tcs_pending: Decimal::ZERO,
    };
    for e in entries {
        if e.is_tcs {
            s.tcs_total = round2(s.tcs_total + e.tax_amount);
            if !e.settled {
                s.tcs_pending = round2(s.tcs_pending + e.tax_amount);
            }
        } else {
            s.tds_total = round2(s.tds_total + e.tax_amount);
            if !e.settled {
                s.tds_pending = round2(s.tds_pending + e.tax_amount);
            }
        }
    }
    s
}

#[derive(Debug, Clone)]
pub struct ReorderAlert {
    pub item_name: String,
    pub closing_qty: Decimal,
    pub reorder_level: Decimal,
    pub shortage: Decimal,
}

pub fn compute_reorder_alerts(company: &Company) -> Vec<ReorderAlert> {
    let stock = compute_stock_summary(company, false);
    let mut alerts = Vec::new();
    for row in stock {
        if let Some(&min_qty) = company.reorder_levels.get(&row.item_id) {
            if min_qty > Decimal::ZERO && row.closing_qty < min_qty {
                alerts.push(ReorderAlert {
                    item_name: row.name,
                    closing_qty: round2(row.closing_qty),
                    reorder_level: round2(min_qty),
                    shortage: round2(min_qty - row.closing_qty),
                });
            }
        }
    }
    alerts
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct DataIntegrityReport {
    pub unbalanced_vouchers: Vec<String>,
    pub orphan_entries_repaired: usize,
    pub duplicate_ledger_ids: usize,
    pub is_clean: bool,
}

/// Verifies double-entry balance and repairs orphaned ledger references.
pub fn verify_and_repair_company_data(company: &mut Company) -> DataIntegrityReport {
    let valid_ids: std::collections::HashSet<String> =
        company.ledgers.iter().map(|l| l.id.clone()).collect();
    let mut seen = std::collections::HashSet::new();
    let mut duplicate_ledger_ids = 0usize;
    for l in &company.ledgers {
        if !seen.insert(l.id.clone()) {
            duplicate_ledger_ids += 1;
        }
    }

    let mut unbalanced_vouchers = Vec::new();
    let mut orphan_entries_repaired = 0usize;
    for v in &mut company.vouchers {
        let before = v.entries.len();
        v.entries.retain(|e| valid_ids.contains(&e.ledger_id));
        orphan_entries_repaired += before - v.entries.len();
        if v.is_cancelled || v.is_optional || v.entries.is_empty() {
            continue;
        }
        let dr: Decimal = v.entries.iter().filter(|e| e.drcr == DrCr::Dr).map(|e| e.amount).sum();
        let cr: Decimal = v.entries.iter().filter(|e| e.drcr == DrCr::Cr).map(|e| e.amount).sum();
        if (dr - cr).abs() > dec(0.05) {
            unbalanced_vouchers.push(v.voucher_number.clone());
        }
    }

    let is_clean = unbalanced_vouchers.is_empty() && duplicate_ledger_ids == 0;
    DataIntegrityReport {
        unbalanced_vouchers,
        orphan_entries_repaired,
        duplicate_ledger_ids,
        is_clean,
    }
}

/// Splits company data at a new Financial Year by carrying forward closing balances as opening balances.
pub fn split_company_at_fy(company: &Company, new_fy_start: &str) -> Company {
    let mut next = company.clone();
    next.id = format!("{}_fy_{}", company.id, new_fy_start.replace('-', ""));
    next.name = format!("{} (FY {})", company.name, new_fy_start);
    next.financial_year_start = new_fy_start.to_string();
    next.books_beginning_from = new_fy_start.to_string();

    let stock = compute_stock_summary(company, false);
    for l in &mut next.ledgers {
        let (bal, drcr) = ledger_closing_balance(company, l);
        l.opening_balance = bal;
        l.opening_drcr = drcr;
    }
    for it in &mut next.stock_items {
        if let Some(sr) = stock.iter().find(|s| s.item_id == it.id) {
            it.opening_qty = sr.closing_qty;
            it.opening_rate = sr.avg_rate;
        }
    }
    next.vouchers.clear();
    next.edit_logs.clear();
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::BudgetEntry;
    use crate::sample_data::create_default_workspace;

    #[test]
    fn test_erp_extensions_tds_budgets_interest_and_fy_split() {
        let ws = create_default_workspace();
        let mut comp = ws.companies[0].clone();

        // 1. TDS Sec 206AA missing PAN -> 20%
        let (rate_nopan, tax_nopan) = compute_tds_tcs_tax(dec(50_000.0), dec(10.0), "", false);
        assert_eq!((rate_nopan, tax_nopan), (dec(20.0), dec(10_000.0)));
        let (rate_pan, tax_pan) = compute_tds_tcs_tax(dec(50_000.0), dec(10.0), "AABCS1429B", false);
        assert_eq!((rate_pan, tax_pan), (dec(10.0), dec(5_000.0)));

        // 2. Budget vs Actual
        comp.budgets.push(BudgetEntry {
            id: "b1".into(),
            name: "Sales Target".into(),
            target_ledger_or_group: "Sales Accounts".into(),
            period: "FY 2026-27".into(),
            budgeted_amount: dec(500_000.0),
        });
        let bvars = compute_budget_variance(&comp);
        assert_eq!(bvars.len(), 1);
        assert!(bvars[0].actual > Decimal::ZERO);

        // 3. Overdue interest (add an overdue bill to verify exact daily interest math)
        comp.vouchers.push(crate::models::Voucher {
            id: "v_int_test".into(),
            voucher_type: crate::models::VoucherType::Sales,
            voucher_number: "INT-001".into(),
            date: "2026-12-01".into(),
            mode: crate::models::VoucherMode::ItemInvoice,
            party_ledger_id: "l_debtor_1".into(),
            sales_or_purchase_ledger_id: String::new(),
            place_of_supply: comp.state.clone(),
            place_of_supply_code: comp.state_code.clone(),
            reverse_charge: false,
            is_post_dated: false,
            is_optional: false,
            is_cancelled: false,
            entries: Vec::new(),
            items: Vec::new(),
            total_taxable: dec(100_000.0),
            total_cgst: Decimal::ZERO,
            total_sgst: Decimal::ZERO,
            total_igst: Decimal::ZERO,
            total_cess: Decimal::ZERO,
            grand_total: dec(100_000.0),
            narration: String::new(),
            irn: String::new(),
            ack_no: String::new(),
            ack_date: String::new(),
            eway_bill_no: String::new(),
            bank_account_id: String::new(),
            cheque_no: String::new(),
            reconciled_date: None,
            bank_ref: String::new(),
            bill_allocations: vec![crate::models::BillAllocation {
                ledger_id: comp.ledgers.iter().find(|l| l.group == "Sundry Debtors").unwrap().id.clone(),
                bill_name: "INT-BILL-1".into(),
                reference_type: crate::models::BillReferenceType::NewRef,
                credit_period_days: 31,
                due_date: "2027-01-01".into(),
                amount: dec(100_000.0),
                drcr: DrCr::Dr,
            }],
            bank_tx_type: crate::models::BankTransactionType::Cheque,
            round_off: Decimal::ZERO,
            ..Default::default()
        });
        let int_rows = compute_overdue_interest(&comp, dec(18.0), "2027-03-31");
        assert!(!int_rows.is_empty());
        let row = int_rows.iter().find(|r| r.bill_name == "INT-BILL-1").unwrap();
        assert_eq!(row.days_overdue, 89);
        assert!((row.interest_amount - dec(4389.04)).abs() < dec(0.05));

        // 4. Data integrity & FY split
        let rep = verify_and_repair_company_data(&mut comp);
        assert!(rep.is_clean);
        let next_fy = split_company_at_fy(&comp, "2027-04-01");
        assert_eq!(next_fy.financial_year_start, "2027-04-01");
        assert!(next_fy.vouchers.is_empty());
    }
}
