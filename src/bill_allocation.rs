use crate::gst::round2;
use crate::models::{dec, BillReferenceType, Company, Decimal, DrCr};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct PendingBill {
    pub bill_name: String,
    pub bill_date: String,
    pub due_date: String,
    pub original_amount: Decimal,
    pub cleared_amount: Decimal,
    pub pending_amount: Decimal,
    pub pending_type: DrCr,
    pub days_overdue: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct LedgerAgeingSummary {
    pub ledger_id: String,
    pub ledger_name: String,
    pub total_outstanding: Decimal,
    pub bucket_0_to_30: Decimal,
    pub bucket_31_to_60: Decimal,
    pub bucket_61_to_90: Decimal,
    pub bucket_beyond_90: Decimal,
    pub bills: Vec<PendingBill>,
}

fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

pub fn get_pending_bills_for_ledger(
    company: &Company,
    ledger_id: &str,
    as_of_date: &str,
) -> Vec<PendingBill> {
    let as_of = parse_date(as_of_date)
        .unwrap_or_else(|| chrono::Local::now().date_naive());

    // Group allocations by lowercase bill_name
    let mut groups: HashMap<String, (String, Vec<(&str, &crate::models::BillAllocation)>)> =
        HashMap::new();

    for v in &company.vouchers {
        if v.is_cancelled || v.is_optional {
            continue;
        }
        if let Some(v_date) = parse_date(&v.date) {
            if v_date > as_of {
                continue;
            }
        }
        for alloc in &v.bill_allocations {
            if alloc.ledger_id != ledger_id {
                continue;
            }
            let key = alloc.bill_name.trim().to_lowercase();
            if key.is_empty() {
                continue;
            }
            let entry = groups
                .entry(key)
                .or_insert_with(|| (alloc.bill_name.trim().to_string(), Vec::new()));
            entry.1.push((&v.date, alloc));
        }
    }

    let mut pending = Vec::new();
    for (_key, (display_name, items)) in groups {
        let new_ref = items
            .iter()
            .find(|(_, a)| a.reference_type == BillReferenceType::NewRef);

        let bill_date_str = new_ref
            .map(|(d, _)| (*d).to_string())
            .unwrap_or_else(|| {
                items
                    .iter()
                    .map(|(d, _)| *d)
                    .min()
                    .unwrap_or(as_of_date)
                    .to_string()
            });

        let bill_date = parse_date(&bill_date_str).unwrap_or(as_of);

        let due_date = new_ref
            .and_then(|(_, a)| {
                if !a.due_date.trim().is_empty() {
                    parse_date(&a.due_date)
                } else if a.credit_period_days > 0 {
                    Some(bill_date + chrono::Duration::days(a.credit_period_days as i64))
                } else {
                    None
                }
            })
            .unwrap_or(bill_date);

        let mut total_original = Decimal::ZERO;
        let mut total_adjusted = Decimal::ZERO;
        let mut primary_type = DrCr::Dr;

        for (_, item) in &items {
            match item.reference_type {
                BillReferenceType::NewRef | BillReferenceType::Advance => {
                    total_original += item.amount;
                    primary_type = item.drcr;
                }
                BillReferenceType::AgstRef => {
                    total_adjusted += item.amount;
                }
                BillReferenceType::OnAccount => {
                    total_original += item.amount;
                    primary_type = item.drcr;
                }
            }
        }

        let pending_amount = round2(total_original - total_adjusted);
        if pending_amount > dec(0.01) {
            let days_overdue = (as_of - due_date).num_days().max(0);
            pending.push(PendingBill {
                bill_name: display_name,
                bill_date: bill_date_str,
                due_date: due_date.format("%Y-%m-%d").to_string(),
                original_amount: round2(total_original),
                cleared_amount: round2(total_adjusted),
                pending_amount,
                pending_type: primary_type,
                days_overdue,
            });
        }
    }

    pending.sort_by(|a, b| a.due_date.cmp(&b.due_date));
    pending
}

#[allow(dead_code)]
pub fn get_ledger_ageing_report(
    company: &Company,
    ledger_id: &str,
    as_of_date: &str,
) -> LedgerAgeingSummary {
    let ledger_name = company
        .ledgers
        .iter()
        .find(|l| l.id == ledger_id)
        .map(|l| l.name.clone())
        .unwrap_or_else(|| "Unknown Ledger".to_string());

    let bills = get_pending_bills_for_ledger(company, ledger_id, as_of_date);
    let mut b0_30 = Decimal::ZERO;
    let mut b31_60 = Decimal::ZERO;
    let mut b61_90 = Decimal::ZERO;
    let mut b90_plus = Decimal::ZERO;
    let mut total = Decimal::ZERO;

    for b in &bills {
        total += b.pending_amount;
        if b.days_overdue <= 30 {
            b0_30 += b.pending_amount;
        } else if b.days_overdue <= 60 {
            b31_60 += b.pending_amount;
        } else if b.days_overdue <= 90 {
            b61_90 += b.pending_amount;
        } else {
            b90_plus += b.pending_amount;
        }
    }

    LedgerAgeingSummary {
        ledger_id: ledger_id.to_string(),
        ledger_name,
        total_outstanding: round2(total),
        bucket_0_to_30: round2(b0_30),
        bucket_31_to_60: round2(b31_60),
        bucket_61_to_90: round2(b61_90),
        bucket_beyond_90: round2(b90_plus),
        bills,
    }
}

fn get_ageing_report_by_drcr(
    company: &Company,
    as_of_date: &str,
    target_drcr: DrCr,
) -> Vec<LedgerAgeingSummary> {
    let mut reports: Vec<LedgerAgeingSummary> = company
        .ledgers
        .iter()
        .filter(|l| {
            l.maintain_bill_by_bill
                || l.group == "Sundry Debtors"
                || l.group == "Sundry Creditors"
        })
        .map(|l| {
            let bills: Vec<PendingBill> = get_pending_bills_for_ledger(company, &l.id, as_of_date)
                .into_iter()
                .filter(|b| b.pending_type == target_drcr)
                .collect();
            let mut b0_30 = Decimal::ZERO;
            let mut b31_60 = Decimal::ZERO;
            let mut b61_90 = Decimal::ZERO;
            let mut b90_plus = Decimal::ZERO;
            let mut total = Decimal::ZERO;
            for b in &bills {
                total += b.pending_amount;
                if b.days_overdue <= 30 {
                    b0_30 += b.pending_amount;
                } else if b.days_overdue <= 60 {
                    b31_60 += b.pending_amount;
                } else if b.days_overdue <= 90 {
                    b61_90 += b.pending_amount;
                } else {
                    b90_plus += b.pending_amount;
                }
            }
            LedgerAgeingSummary {
                ledger_id: l.id.clone(),
                ledger_name: l.name.clone(),
                total_outstanding: round2(total),
                bucket_0_to_30: round2(b0_30),
                bucket_31_to_60: round2(b31_60),
                bucket_61_to_90: round2(b61_90),
                bucket_beyond_90: round2(b90_plus),
                bills,
            }
        })
        .filter(|r| r.total_outstanding > dec(0.01))
        .collect();
    reports.sort_by(|a, b| b.total_outstanding.cmp(&a.total_outstanding));
    reports
}

pub fn get_receivables_ageing_report(
    company: &Company,
    as_of_date: &str,
) -> Vec<LedgerAgeingSummary> {
    get_ageing_report_by_drcr(company, as_of_date, DrCr::Dr)
}

pub fn get_payables_ageing_report(
    company: &Company,
    as_of_date: &str,
) -> Vec<LedgerAgeingSummary> {
    get_ageing_report_by_drcr(company, as_of_date, DrCr::Cr)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{BillAllocation, Voucher, VoucherMode, VoucherType};
    use crate::sample_data::create_blank_company;

    #[test]
    fn test_bill_allocation_and_aging_buckets() {
        let mut comp = create_blank_company("c1", "Test Co", "Karnataka", "29", "29AABCT1234F1Z5");
        comp.ledgers.push(crate::models::Ledger {
            id: "debtor_1".into(),
            name: "Acme Corp".into(),
            group: "Sundry Debtors".into(),
            opening_balance: Decimal::ZERO,
            opening_drcr: DrCr::Dr,
            gstin: String::new(),
            state: "Karnataka".into(),
            state_code: "29".into(),
            pan: String::new(),
            address: String::new(),
            phone: String::new(),
            email: String::new(),
            credit_limit: Decimal::ZERO,
            gst_rate: Decimal::ZERO,
            is_bank_ledger: false,
            maintain_bill_by_bill: true,
            default_credit_days: 30,
        });

        let mut v1 = Voucher {
            id: "v1".into(),
            voucher_type: VoucherType::Sales,
            voucher_number: "INV-001".into(),
            date: "2026-01-01".into(),
            mode: VoucherMode::AccountingInvoice,
            party_ledger_id: "debtor_1".into(),
            sales_or_purchase_ledger_id: String::new(),
            place_of_supply: "Karnataka".into(),
            place_of_supply_code: "29".into(),
            reverse_charge: false,
            is_post_dated: false,
            is_optional: false,
            is_cancelled: false,
            entries: vec![],
            items: vec![],
            total_taxable: dec(10000.0),
            total_cgst: Decimal::ZERO,
            total_sgst: Decimal::ZERO,
            total_igst: Decimal::ZERO,
            total_cess: Decimal::ZERO,
            grand_total: dec(10000.0),
            narration: String::new(),
            irn: String::new(),
            ack_no: String::new(),
            ack_date: String::new(),
            eway_bill_no: String::new(),
            bank_account_id: String::new(),
            cheque_no: String::new(),
            reconciled_date: None,
            bank_ref: String::new(),
            bill_allocations: vec![BillAllocation {
                ledger_id: "debtor_1".into(),
                bill_name: "INV-001".into(),
                reference_type: BillReferenceType::NewRef,
                credit_period_days: 30,
                due_date: "2026-01-31".into(),
                amount: dec(10000.0),
                drcr: DrCr::Dr,
            }],
            bank_tx_type: crate::models::BankTransactionType::Cheque,
            round_off: Decimal::ZERO,
            ..Default::default()
        };

        let mut v2 = v1.clone();
        v2.id = "v2".into();
        v2.voucher_type = VoucherType::Receipt;
        v2.voucher_number = "RCT-001".into();
        v2.date = "2026-02-15".into();
        v2.bill_allocations = vec![BillAllocation {
            ledger_id: "debtor_1".into(),
            bill_name: "INV-001".into(),
            reference_type: BillReferenceType::AgstRef,
            credit_period_days: 0,
            due_date: String::new(),
            amount: dec(4000.0),
            drcr: DrCr::Cr,
        }];

        v1.is_cancelled = false;
        comp.vouchers.push(v1);
        comp.vouchers.push(v2);

        let report = get_receivables_ageing_report(&comp, "2026-03-15");
        assert_eq!(report.len(), 1);
        assert_eq!(report[0].total_outstanding, dec(6000.0));
        // 2026-01-31 to 2026-03-15 is 43 days -> 31-60 bucket
        assert_eq!(report[0].bucket_31_to_60, dec(6000.0));
        assert_eq!(report[0].bills[0].days_overdue, 43);
    }

    #[test]
    fn test_default_workspace_bill_wise_receivables_and_payables_aging() {
        let ws = crate::sample_data::create_default_workspace();
        let comp = &ws.companies[0];

        // As of 2026-12-09 (0-30 bucket)
        let recv_dec = get_receivables_ageing_report(comp, "2026-12-09");
        assert_eq!(recv_dec.len(), 2);
        let total_recv: Decimal = recv_dec.iter().map(|r| r.total_outstanding).sum();
        assert_eq!(round2(total_recv), dec(89_390.0)); // 60,480 + 28,910

        let pay_dec = get_payables_ageing_report(comp, "2026-12-09");
        assert_eq!(pay_dec.len(), 1);
        assert_eq!(pay_dec[0].total_outstanding, dec(122_720.0));

        // As of 2027-01-05 (31-60 bucket for 2026-11-15/22/25 due dates)
        let recv_jan = get_receivables_ageing_report(comp, "2027-01-05");
        let b31_60: Decimal = recv_jan.iter().map(|r| r.bucket_31_to_60).sum();
        assert_eq!(round2(b31_60), dec(89_390.0));
    }
}
