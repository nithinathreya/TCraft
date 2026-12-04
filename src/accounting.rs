use crate::gst::round2;
use crate::models::{Company, DrCr, GroupNature, Ledger, VoucherType};
use dashmap::DashMap;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct LedgerBalance {
    pub ledger_id: String,
    pub ledger_name: String,
    pub group: String,
    pub nature: GroupNature,
    pub opening_dr: f64,
    pub opening_cr: f64,
    pub period_dr: f64,
    pub period_cr: f64,
    pub closing_dr: f64,
    pub closing_cr: f64,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct StockSummaryRow {
    pub item_id: String,
    pub name: String,
    pub group: String,
    pub unit: String,
    pub hsn_sac: String,
    pub opening_qty: f64,
    pub inward_qty: f64,
    pub outward_qty: f64,
    pub closing_qty: f64,
    pub avg_rate: f64,
    pub closing_value: f64,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct FinancialSummary {
    pub trial_balance: Vec<LedgerBalance>,
    pub total_opening_dr: f64,
    pub total_opening_cr: f64,
    pub total_period_dr: f64,
    pub total_period_cr: f64,
    pub total_closing_dr: f64,
    pub total_closing_cr: f64,
    pub sales_total: f64,
    pub purchase_total: f64,
    pub direct_income: f64,
    pub direct_expense: f64,
    pub indirect_income: f64,
    pub indirect_expense: f64,
    pub opening_stock_value: f64,
    pub closing_stock_value: f64,
    pub gross_profit: f64,
    pub net_profit: f64,
    pub total_assets: f64,
    pub total_liabilities: f64,
    pub current_assets: f64,
    pub current_liabilities: f64,
    pub cash_and_bank: f64,
    pub debtors_total: f64,
    pub creditors_total: f64,
    pub total_debt: f64,
    pub capital_total: f64,
    pub stock_summary: Vec<StockSummaryRow>,
}

pub fn group_nature(company: &Company, group_name: &str) -> GroupNature {
    company
        .groups
        .iter()
        .find(|g| g.name.eq_ignore_ascii_case(group_name))
        .map(|g| g.nature)
        .unwrap_or(GroupNature::Assets)
}

pub fn compute_stock_summary(company: &Company, include_post_dated: bool) -> Vec<StockSummaryRow> {
    let mut rows = Vec::new();
    for item in &company.stock_items {
        let mut inward_qty = 0.0;
        let mut inward_val = item.opening_qty * item.opening_rate;
        let mut outward_qty = 0.0;

        for v in &company.vouchers {
            if v.is_optional || v.is_cancelled || (v.is_post_dated && !include_post_dated) {
                continue;
            }
            for line in &v.items {
                if line.stock_item_id != item.id {
                    continue;
                }
                match v.voucher_type {
                    VoucherType::Purchase
                    | VoucherType::ReceiptNote
                    | VoucherType::CreditNote
                    | VoucherType::RejectionIn => {
                        inward_qty += line.qty;
                        inward_val += line.taxable_value;
                    }
                    VoucherType::Sales
                    | VoucherType::DeliveryNote
                    | VoucherType::DebitNote
                    | VoucherType::RejectionOut => {
                        outward_qty += line.qty;
                    }
                    VoucherType::PhysicalStock => {
                        // Physical stock sets closing directly if needed; treat delta as inward/outward
                        let current = item.opening_qty + inward_qty - outward_qty;
                        if line.qty >= current {
                            inward_qty += line.qty - current;
                        } else {
                            outward_qty += current - line.qty;
                        }
                    }
                    _ => {}
                }
            }
        }

        let closing_qty = (item.opening_qty + inward_qty - outward_qty).max(0.0);
        let total_in_qty = item.opening_qty + inward_qty;
        let avg_rate = if total_in_qty > 0.0 {
            round2(inward_val / total_in_qty)
        } else {
            item.opening_rate
        };
        let closing_value = round2(closing_qty * avg_rate);

        rows.push(StockSummaryRow {
            item_id: item.id.clone(),
            name: item.name.clone(),
            group: item.group.clone(),
            unit: item.unit.clone(),
            hsn_sac: item.hsn_sac.clone(),
            opening_qty: item.opening_qty,
            inward_qty,
            outward_qty,
            closing_qty,
            avg_rate,
            closing_value,
        });
    }
    rows
}

pub fn compute_financials(company: &Company, include_post_dated: bool) -> FinancialSummary {
    let mut map: BTreeMap<String, LedgerBalance> = BTreeMap::new();
    for l in &company.ledgers {
        let (odr, ocr) = match l.opening_drcr {
            DrCr::Dr => (l.opening_balance, 0.0),
            DrCr::Cr => (0.0, l.opening_balance),
        };
        map.insert(
            l.id.clone(),
            LedgerBalance {
                ledger_id: l.id.clone(),
                ledger_name: l.name.clone(),
                group: l.group.clone(),
                nature: group_nature(company, &l.group),
                opening_dr: odr,
                opening_cr: ocr,
                period_dr: 0.0,
                period_cr: 0.0,
                closing_dr: odr,
                closing_cr: ocr,
            },
        );
    }

    // Parallel aggregation of voucher entries across CPU cores via Rayon
    let period_totals: HashMap<String, (f64, f64)> = company
        .vouchers
        .par_iter()
        .filter(|v| {
            !v.is_optional
                && !v.is_cancelled
                && (!v.is_post_dated || include_post_dated)
                && v.voucher_type.affects_accounts()
        })
        .fold(HashMap::<String, (f64, f64)>::new, |mut acc, v| {
            for e in &v.entries {
                let entry = acc.entry(e.ledger_id.clone()).or_insert((0.0, 0.0));
                match e.drcr {
                    DrCr::Dr => entry.0 = round2(entry.0 + e.amount),
                    DrCr::Cr => entry.1 = round2(entry.1 + e.amount),
                }
            }
            acc
        })
        .reduce(HashMap::new, |mut a, b| {
            for (k, (dr, cr)) in b {
                let e = a.entry(k).or_insert((0.0, 0.0));
                e.0 = round2(e.0 + dr);
                e.1 = round2(e.1 + cr);
            }
            a
        });

    for (lid, (dr, cr)) in period_totals {
        if let Some(lb) = map.get_mut(&lid) {
            lb.period_dr = round2(lb.period_dr + dr);
            lb.period_cr = round2(lb.period_cr + cr);
        }
    }

    let mut trial_balance = Vec::new();
    let mut total_opening_dr = 0.0;
    let mut total_opening_cr = 0.0;
    let mut total_period_dr = 0.0;
    let mut total_period_cr = 0.0;
    let mut total_closing_dr = 0.0;
    let mut total_closing_cr = 0.0;

    let mut sales_total = 0.0;
    let mut purchase_total = 0.0;
    let mut direct_income = 0.0;
    let mut direct_expense = 0.0;
    let mut indirect_income = 0.0;
    let mut indirect_expense = 0.0;
    let mut total_assets = 0.0;
    let mut total_liabilities = 0.0;
    let mut current_assets = 0.0;
    let mut current_liabilities = 0.0;
    let mut cash_and_bank = 0.0;
    let mut debtors_total = 0.0;
    let mut creditors_total = 0.0;
    let mut total_debt = 0.0;
    let mut capital_total = 0.0;

    for mut lb in map.into_values() {
        let net_dr = (lb.opening_dr + lb.period_dr) - (lb.opening_cr + lb.period_cr);
        if net_dr >= 0.0 {
            lb.closing_dr = round2(net_dr);
            lb.closing_cr = 0.0;
        } else {
            lb.closing_dr = 0.0;
            lb.closing_cr = round2(-net_dr);
        }

        total_opening_dr = round2(total_opening_dr + lb.opening_dr);
        total_opening_cr = round2(total_opening_cr + lb.opening_cr);
        total_period_dr = round2(total_period_dr + lb.period_dr);
        total_period_cr = round2(total_period_cr + lb.period_cr);
        total_closing_dr = round2(total_closing_dr + lb.closing_dr);
        total_closing_cr = round2(total_closing_cr + lb.closing_cr);

        let signed_cr = lb.closing_cr - lb.closing_dr;
        let signed_dr = lb.closing_dr - lb.closing_cr;

        match lb.group.as_str() {
            "Sales Accounts" => sales_total = round2(sales_total + signed_cr),
            "Purchase Accounts" => purchase_total = round2(purchase_total + signed_dr),
            "Direct Incomes" => direct_income = round2(direct_income + signed_cr),
            "Direct Expenses" => direct_expense = round2(direct_expense + signed_dr),
            "Indirect Incomes" => indirect_income = round2(indirect_income + signed_cr),
            "Indirect Expenses" => indirect_expense = round2(indirect_expense + signed_dr),
            _ => match lb.nature {
                GroupNature::Income => indirect_income = round2(indirect_income + signed_cr),
                GroupNature::Expenses => indirect_expense = round2(indirect_expense + signed_dr),
                GroupNature::Assets => {
                    total_assets = round2(total_assets + signed_dr);
                    if matches!(
                        lb.group.as_str(),
                        "Current Assets"
                            | "Sundry Debtors"
                            | "Cash-in-Hand"
                            | "Bank Accounts"
                            | "Stock-in-Hand"
                            | "Deposits (Asset)"
                            | "Loans & Advances (Asset)"
                    ) {
                        current_assets = round2(current_assets + signed_dr);
                    }
                    if matches!(lb.group.as_str(), "Cash-in-Hand" | "Bank Accounts") {
                        cash_and_bank = round2(cash_and_bank + signed_dr);
                    }
                    if lb.group == "Sundry Debtors" {
                        debtors_total = round2(debtors_total + signed_dr);
                    }
                }
                GroupNature::Liabilities => {
                    total_liabilities = round2(total_liabilities + signed_cr);
                    if matches!(
                        lb.group.as_str(),
                        "Current Liabilities" | "Sundry Creditors" | "Duties & Taxes" | "Provisions"
                    ) {
                        current_liabilities = round2(current_liabilities + signed_cr);
                    }
                    if lb.group == "Sundry Creditors" {
                        creditors_total = round2(creditors_total + signed_cr);
                    }
                    if matches!(
                        lb.group.as_str(),
                        "Loans (Liability)" | "Bank OD A/c" | "Secured Loans" | "Unsecured Loans"
                    ) {
                        total_debt = round2(total_debt + signed_cr);
                    }
                    if matches!(lb.group.as_str(), "Capital Account" | "Reserves & Surplus") {
                        capital_total = round2(capital_total + signed_cr);
                    }
                }
            },
        }
        trial_balance.push(lb);
    }

    let stock_summary = compute_stock_summary(company, include_post_dated);
    let opening_stock_value = round2(
        stock_summary
            .iter()
            .map(|r| r.opening_qty * r.avg_rate)
            .sum::<f64>(),
    );
    let closing_stock_value = round2(stock_summary.iter().map(|r| r.closing_value).sum::<f64>());

    let gross_profit = round2(
        (sales_total + direct_income + closing_stock_value)
            - (opening_stock_value + purchase_total + direct_expense),
    );
    let net_profit = round2(gross_profit + indirect_income - indirect_expense);

    if company.features.integrate_accounts_inventory {
        total_assets = round2(total_assets + closing_stock_value);
        current_assets = round2(current_assets + closing_stock_value);
    }

    FinancialSummary {
        trial_balance,
        total_opening_dr,
        total_opening_cr,
        total_period_dr,
        total_period_cr,
        total_closing_dr,
        total_closing_cr,
        sales_total,
        purchase_total,
        direct_income,
        direct_expense,
        indirect_income,
        indirect_expense,
        opening_stock_value,
        closing_stock_value,
        gross_profit,
        net_profit,
        total_assets,
        total_liabilities: round2(total_liabilities + net_profit),
        current_assets,
        current_liabilities,
        cash_and_bank,
        debtors_total,
        creditors_total,
        total_debt,
        capital_total,
        stock_summary,
    }
}

pub fn ledger_closing_balance(company: &Company, ledger: &Ledger) -> (f64, DrCr) {
    let mut bal = match ledger.opening_drcr {
        DrCr::Dr => ledger.opening_balance,
        DrCr::Cr => -ledger.opening_balance,
    };
    for v in &company.vouchers {
        if v.is_optional || v.is_cancelled || v.is_post_dated {
            continue;
        }
        if !v.voucher_type.affects_accounts() {
            continue;
        }
        for e in &v.entries {
            if e.ledger_id == ledger.id {
                match e.drcr {
                    DrCr::Dr => bal += e.amount,
                    DrCr::Cr => bal -= e.amount,
                }
            }
        }
    }
    if bal >= 0.0 {
        (round2(bal), DrCr::Dr)
    } else {
        (round2(-bal), DrCr::Cr)
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct LedgerStatementLine {
    pub voucher_id: String,
    pub date: String,
    pub voucher_number: String,
    pub voucher_type: String,
    pub particulars: String,
    pub debit: f64,
    pub credit: f64,
    pub running_balance: f64,
    pub running_drcr: DrCr,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct LedgerStatement {
    pub ledger_id: String,
    pub ledger_name: String,
    pub opening_balance: f64,
    pub opening_drcr: DrCr,
    pub lines: Vec<LedgerStatementLine>,
    pub total_debit: f64,
    pub total_credit: f64,
    pub closing_balance: f64,
    pub closing_drcr: DrCr,
}

pub fn compute_ledger_statement(
    company: &Company,
    ledger_id: &str,
    from_date: &str,
    to_date: &str,
    include_post_dated: bool,
) -> Option<LedgerStatement> {
    let ledger = company.ledgers.iter().find(|l| l.id == ledger_id)?;
    let mut running_net = match ledger.opening_drcr {
        DrCr::Dr => ledger.opening_balance,
        DrCr::Cr => -ledger.opening_balance,
    };

    let mut active_vouchers: Vec<&crate::models::Voucher> = company
        .vouchers
        .iter()
        .filter(|v| {
            !v.is_optional
                && !v.is_cancelled
                && (!v.is_post_dated || include_post_dated)
                && v.voucher_type.affects_accounts()
        })
        .collect();
    active_vouchers.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.voucher_number.cmp(&b.voucher_number)));

    // Pre-period movements
    for v in &active_vouchers {
        if !from_date.trim().is_empty() && v.date.as_str() < from_date.trim() {
            for e in &v.entries {
                if e.ledger_id == ledger_id {
                    match e.drcr {
                        DrCr::Dr => running_net += e.amount,
                        DrCr::Cr => running_net -= e.amount,
                    }
                }
            }
        }
    }

    let opening_balance = round2(running_net.abs());
    let opening_drcr = if running_net >= 0.0 { DrCr::Dr } else { DrCr::Cr };

    let mut lines = Vec::new();
    let mut total_debit = 0.0;
    let mut total_credit = 0.0;

    for v in active_vouchers {
        if !from_date.trim().is_empty() && v.date.as_str() < from_date.trim() {
            continue;
        }
        if !to_date.trim().is_empty() && v.date.as_str() > to_date.trim() {
            continue;
        }
        for e in &v.entries {
            if e.ledger_id == ledger_id {
                let (dr, cr) = match e.drcr {
                    DrCr::Dr => (e.amount, 0.0),
                    DrCr::Cr => (0.0, e.amount),
                };
                total_debit = round2(total_debit + dr);
                total_credit = round2(total_credit + cr);
                running_net += dr - cr;

                let mut counter_names: Vec<String> = v
                    .entries
                    .iter()
                    .filter(|ce| ce.ledger_id != ledger_id)
                    .filter_map(|ce| {
                        company
                            .ledgers
                            .iter()
                            .find(|l| l.id == ce.ledger_id)
                            .map(|l| l.name.clone())
                    })
                    .collect();
                counter_names.dedup();
                let particulars = if counter_names.is_empty() {
                    v.voucher_type.label().to_string()
                } else {
                    counter_names.join(", ")
                };

                lines.push(LedgerStatementLine {
                    voucher_id: v.id.clone(),
                    date: v.date.clone(),
                    voucher_number: v.voucher_number.clone(),
                    voucher_type: v.voucher_type.label().to_string(),
                    particulars,
                    debit: round2(dr),
                    credit: round2(cr),
                    running_balance: round2(running_net.abs()),
                    running_drcr: if running_net >= 0.0 { DrCr::Dr } else { DrCr::Cr },
                });
            }
        }
    }

    Some(LedgerStatement {
        ledger_id: ledger.id.clone(),
        ledger_name: ledger.name.clone(),
        opening_balance,
        opening_drcr,
        lines,
        total_debit,
        total_credit,
        closing_balance: round2(running_net.abs()),
        closing_drcr: if running_net >= 0.0 { DrCr::Dr } else { DrCr::Cr },
    })
}

/// Lock-free concurrent cache of ledger closing balances backed by `DashMap`
/// for multi-threaded API & UI reads/writes without global map locking.
pub struct LedgerBalanceCache {
    balances: DashMap<String, (f64, DrCr)>,
}

impl LedgerBalanceCache {
    pub fn new() -> Self {
        Self {
            balances: DashMap::new(),
        }
    }

    pub fn refresh(&self, company: &Company) {
        let computed: Vec<(String, (f64, DrCr))> = company
            .ledgers
            .par_iter()
            .map(|l| (l.id.clone(), ledger_closing_balance(company, l)))
            .collect();
        self.balances.clear();
        for (id, bal) in computed {
            self.balances.insert(id, bal);
        }
    }

    #[allow(dead_code)]
    pub fn get(&self, ledger_id: &str) -> Option<(f64, DrCr)> {
        self.balances.get(ledger_id).map(|v| *v.value())
    }
}
