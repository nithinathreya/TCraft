use crate::gst::round2;
use crate::models::{dec, next_unique_id, Company, Decimal, DrCr, GroupNature, Ledger, Voucher, VoucherType};
use dashmap::DashMap;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct LedgerBalance {
    pub ledger_id: String,
    pub ledger_name: String,
    pub group: String,
    pub nature: GroupNature,
    pub opening_dr: Decimal,
    pub opening_cr: Decimal,
    pub period_dr: Decimal,
    pub period_cr: Decimal,
    pub closing_dr: Decimal,
    pub closing_cr: Decimal,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct StockSummaryRow {
    pub item_id: String,
    pub name: String,
    pub group: String,
    pub unit: String,
    pub hsn_sac: String,
    pub opening_qty: Decimal,
    pub inward_qty: Decimal,
    pub outward_qty: Decimal,
    pub closing_qty: Decimal,
    pub avg_rate: Decimal,
    pub closing_value: Decimal,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct FinancialSummary {
    pub trial_balance: Vec<LedgerBalance>,
    pub total_opening_dr: Decimal,
    pub total_opening_cr: Decimal,
    pub total_period_dr: Decimal,
    pub total_period_cr: Decimal,
    pub total_closing_dr: Decimal,
    pub total_closing_cr: Decimal,
    pub sales_total: Decimal,
    pub purchase_total: Decimal,
    pub direct_income: Decimal,
    pub direct_expense: Decimal,
    pub indirect_income: Decimal,
    pub indirect_expense: Decimal,
    pub opening_stock_value: Decimal,
    pub closing_stock_value: Decimal,
    pub gross_profit: Decimal,
    pub net_profit: Decimal,
    pub total_assets: Decimal,
    pub total_liabilities: Decimal,
    pub current_assets: Decimal,
    pub current_liabilities: Decimal,
    pub cash_and_bank: Decimal,
    pub debtors_total: Decimal,
    pub creditors_total: Decimal,
    pub total_debt: Decimal,
    pub capital_total: Decimal,
    pub stock_summary: Vec<StockSummaryRow>,
}

#[allow(dead_code)]
pub fn group_nature(company: &Company, group_name: &str) -> GroupNature {
    company
        .groups
        .iter()
        .find(|g| g.name.eq_ignore_ascii_case(group_name))
        .map(|g| g.nature)
        .unwrap_or(GroupNature::Assets)
}

pub fn compute_stock_summary(company: &Company, include_post_dated: bool) -> Vec<StockSummaryRow> {
    let mut item_totals: HashMap<&str, (Decimal, Decimal, Decimal)> =
        HashMap::with_capacity(company.stock_items.len());
    let opening_qty_map: HashMap<&str, Decimal> = company
        .stock_items
        .iter()
        .map(|it| (it.id.as_str(), it.opening_qty))
        .collect();

    for v in &company.vouchers {
        if v.is_optional
            || v.is_cancelled
            || v.is_proforma
            || (v.is_post_dated && !include_post_dated)
        {
            continue;
        }
        for line in &v.items {
            let entry = item_totals
                .entry(line.stock_item_id.as_str())
                .or_insert((Decimal::ZERO, Decimal::ZERO, Decimal::ZERO));
            match v.voucher_type {
                VoucherType::Purchase
                | VoucherType::ReceiptNote
                | VoucherType::CreditNote
                | VoucherType::RejectionIn => {
                    entry.0 += line.qty;
                    entry.1 += line.taxable_value;
                }
                VoucherType::Sales
                | VoucherType::DeliveryNote
                | VoucherType::DebitNote
                | VoucherType::RejectionOut => {
                    entry.2 += line.qty;
                }
                VoucherType::PhysicalStock => {
                    let op = opening_qty_map.get(line.stock_item_id.as_str()).copied().unwrap_or(Decimal::ZERO);
                    let current = op + entry.0 - entry.2;
                    if line.qty >= current {
                        entry.0 += line.qty - current;
                    } else {
                        entry.2 += current - line.qty;
                    }
                }
                _ => {}
            }
        }
    }

    let mut rows = Vec::with_capacity(company.stock_items.len());
    for item in &company.stock_items {
        let (inward_qty, extra_inward_val, outward_qty) = item_totals
            .get(item.id.as_str())
            .copied()
            .unwrap_or((Decimal::ZERO, Decimal::ZERO, Decimal::ZERO));
        let inward_val = item.opening_qty * item.opening_rate + extra_inward_val;
        let closing_qty = (item.opening_qty + inward_qty - outward_qty).max(Decimal::ZERO);
        let total_in_qty = item.opening_qty + inward_qty;
        let avg_rate = if total_in_qty > Decimal::ZERO {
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
    let group_nature_map: HashMap<String, GroupNature> = company
        .groups
        .iter()
        .map(|g| (g.name.to_ascii_lowercase(), g.nature))
        .collect();
    let mut map: BTreeMap<String, LedgerBalance> = BTreeMap::new();
    for l in &company.ledgers {
        let (odr, ocr) = match l.opening_drcr {
            DrCr::Dr => (l.opening_balance, Decimal::ZERO),
            DrCr::Cr => (Decimal::ZERO, l.opening_balance),
        };
        let nature = group_nature_map
            .get(&l.group.to_ascii_lowercase())
            .copied()
            .unwrap_or(GroupNature::Assets);
        map.insert(
            l.id.clone(),
            LedgerBalance {
                ledger_id: l.id.clone(),
                ledger_name: l.name.clone(),
                group: l.group.clone(),
                nature,
                opening_dr: odr,
                opening_cr: ocr,
                period_dr: Decimal::ZERO,
                period_cr: Decimal::ZERO,
                closing_dr: odr,
                closing_cr: ocr,
            },
        );
    }

    // Avoid Rayon synchronization overhead on small workspaces.
    const RAYON_VOUCHER_THRESHOLD: usize = 500;
    let period_totals: HashMap<String, (Decimal, Decimal)> = if company.vouchers.len() >= RAYON_VOUCHER_THRESHOLD {
        company
            .vouchers
            .par_iter()
            .filter(|v| {
                !v.is_optional
                    && !v.is_cancelled
                    && !v.is_proforma
                    && (!v.is_post_dated || include_post_dated)
                    && v.voucher_type.affects_accounts()
            })
            .fold(HashMap::<String, (Decimal, Decimal)>::new, |mut acc, v| {
                for e in &v.entries {
                    let entry = acc.entry(e.ledger_id.clone()).or_insert((Decimal::ZERO, Decimal::ZERO));
                    match e.drcr {
                        DrCr::Dr => entry.0 = round2(entry.0 + e.amount),
                        DrCr::Cr => entry.1 = round2(entry.1 + e.amount),
                    }
                }
                acc
            })
            .reduce(HashMap::new, |mut a, b| {
                for (k, (dr, cr)) in b {
                    let e = a.entry(k).or_insert((Decimal::ZERO, Decimal::ZERO));
                    e.0 = round2(e.0 + dr);
                    e.1 = round2(e.1 + cr);
                }
                a
            })
    } else {
        let mut acc: HashMap<String, (Decimal, Decimal)> = HashMap::with_capacity(company.ledgers.len());
        for v in &company.vouchers {
            if v.is_optional
                || v.is_cancelled
                || v.is_proforma
                || (v.is_post_dated && !include_post_dated)
                || !v.voucher_type.affects_accounts()
            {
                continue;
            }
            for e in &v.entries {
                let entry = acc.entry(e.ledger_id.clone()).or_insert((Decimal::ZERO, Decimal::ZERO));
                match e.drcr {
                    DrCr::Dr => entry.0 = round2(entry.0 + e.amount),
                    DrCr::Cr => entry.1 = round2(entry.1 + e.amount),
                }
            }
        }
        acc
    };

    for (lid, (dr, cr)) in period_totals {
        if let Some(lb) = map.get_mut(&lid) {
            lb.period_dr = round2(lb.period_dr + dr);
            lb.period_cr = round2(lb.period_cr + cr);
        }
    }

    let mut trial_balance = Vec::new();
    let mut total_opening_dr = Decimal::ZERO;
    let mut total_opening_cr = Decimal::ZERO;
    let mut total_period_dr = Decimal::ZERO;
    let mut total_period_cr = Decimal::ZERO;
    let mut total_closing_dr = Decimal::ZERO;
    let mut total_closing_cr = Decimal::ZERO;

    let mut sales_total = Decimal::ZERO;
    let mut purchase_total = Decimal::ZERO;
    let mut direct_income = Decimal::ZERO;
    let mut direct_expense = Decimal::ZERO;
    let mut indirect_income = Decimal::ZERO;
    let mut indirect_expense = Decimal::ZERO;
    let mut total_assets = Decimal::ZERO;
    let mut total_liabilities = Decimal::ZERO;
    let mut current_assets = Decimal::ZERO;
    let mut current_liabilities = Decimal::ZERO;
    let mut cash_and_bank = Decimal::ZERO;
    let mut debtors_total = Decimal::ZERO;
    let mut creditors_total = Decimal::ZERO;
    let mut total_debt = Decimal::ZERO;
    let mut capital_total = Decimal::ZERO;

    for mut lb in map.into_values() {
        let net_dr = (lb.opening_dr + lb.period_dr) - (lb.opening_cr + lb.period_cr);
        if net_dr >= Decimal::ZERO {
            lb.closing_dr = round2(net_dr);
            lb.closing_cr = Decimal::ZERO;
        } else {
            lb.closing_dr = Decimal::ZERO;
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
            .sum::<Decimal>(),
    );
    let closing_stock_value = round2(stock_summary.iter().map(|r| r.closing_value).sum::<Decimal>());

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

pub fn ledger_closing_balance(company: &Company, ledger: &Ledger) -> (Decimal, DrCr) {
    let mut bal = match ledger.opening_drcr {
        DrCr::Dr => ledger.opening_balance,
        DrCr::Cr => -ledger.opening_balance,
    };
    for v in &company.vouchers {
        if v.is_optional || v.is_cancelled || v.is_proforma || v.is_post_dated {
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
    if bal >= Decimal::ZERO {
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
    pub debit: Decimal,
    pub credit: Decimal,
    pub running_balance: Decimal,
    pub running_drcr: DrCr,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct LedgerStatement {
    pub ledger_id: String,
    pub ledger_name: String,
    pub opening_balance: Decimal,
    pub opening_drcr: DrCr,
    pub lines: Vec<LedgerStatementLine>,
    pub total_debit: Decimal,
    pub total_credit: Decimal,
    pub closing_balance: Decimal,
    pub closing_drcr: DrCr,
}

pub fn compute_ledger_statement(
    company: &Company,
    ledger_id: &str,
    from_date: &str,
    to_date: &str,
    include_post_dated: bool,
) -> Option<LedgerStatement> {
    let ledger_names: HashMap<&str, &str> = company
        .ledgers
        .iter()
        .map(|l| (l.id.as_str(), l.name.as_str()))
        .collect();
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
                && !v.is_proforma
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
    let opening_drcr = if running_net >= Decimal::ZERO { DrCr::Dr } else { DrCr::Cr };

    let mut lines = Vec::new();
    let mut total_debit = Decimal::ZERO;
    let mut total_credit = Decimal::ZERO;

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
                    DrCr::Dr => (e.amount, Decimal::ZERO),
                    DrCr::Cr => (Decimal::ZERO, e.amount),
                };
                total_debit = round2(total_debit + dr);
                total_credit = round2(total_credit + cr);
                running_net += dr - cr;

                let mut counter_names: Vec<&str> = v
                    .entries
                    .iter()
                    .filter(|ce| ce.ledger_id != ledger_id)
                    .filter_map(|ce| ledger_names.get(ce.ledger_id.as_str()).copied())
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
                    running_drcr: if running_net >= Decimal::ZERO { DrCr::Dr } else { DrCr::Cr },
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
        closing_drcr: if running_net >= Decimal::ZERO { DrCr::Dr } else { DrCr::Cr },
    })
}

/// Lock-free concurrent cache of ledger closing balances backed by `DashMap`
/// for multi-threaded API & UI reads/writes without global map locking.
pub struct LedgerBalanceCache {
    balances: DashMap<String, (Decimal, DrCr)>,
}

impl LedgerBalanceCache {
    pub fn new() -> Self {
        Self {
            balances: DashMap::new(),
        }
    }

    pub fn refresh(&self, company: &Company) {
        let mut net_deltas: HashMap<&str, Decimal> = HashMap::with_capacity(company.ledgers.len());
        for v in &company.vouchers {
            if v.is_optional || v.is_cancelled || v.is_proforma || v.is_post_dated {
                continue;
            }
            if !v.voucher_type.affects_accounts() {
                continue;
            }
            for e in &v.entries {
                let d = net_deltas.entry(e.ledger_id.as_str()).or_insert(Decimal::ZERO);
                match e.drcr {
                    DrCr::Dr => *d += e.amount,
                    DrCr::Cr => *d -= e.amount,
                }
            }
        }
        self.balances.clear();
        for l in &company.ledgers {
            let mut bal = match l.opening_drcr {
                DrCr::Dr => l.opening_balance,
                DrCr::Cr => -l.opening_balance,
            };
            if let Some(delta) = net_deltas.get(l.id.as_str()) {
                bal += *delta;
            }
            let pair = if bal >= Decimal::ZERO {
                (round2(bal), DrCr::Dr)
            } else {
                (round2(-bal), DrCr::Cr)
            };
            self.balances.insert(l.id.clone(), pair);
        }
    }

    #[allow(dead_code)]
    pub fn get(&self, ledger_id: &str) -> Option<(Decimal, DrCr)> {
        self.balances.get(ledger_id).map(|v| *v.value())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RatioAnalysisSummary {
    // Principal Groups
    pub working_capital: Decimal,
    pub cogs: Decimal,
    pub fixed_assets: Decimal,
    pub capital_employed: Decimal,
    // Liquidity Ratios
    pub current_ratio: Decimal,
    pub quick_ratio: Decimal,
    pub cash_ratio: Decimal,
    pub net_working_capital_pct: Decimal,
    // Solvency & Leverage Ratios
    pub debt_to_equity: Decimal,
    pub debt_to_assets: Decimal,
    pub proprietary_ratio_pct: Decimal,
    pub debtors_to_creditors: Decimal,
    // Profitability Ratios
    pub gross_profit_pct: Decimal,
    pub net_profit_pct: Decimal,
    pub operating_profit_pct: Decimal,
    pub operating_cost_pct: Decimal,
    pub roi_pct: Decimal,
    pub roa_pct: Decimal,
    pub roce_pct: Decimal,
    // Efficiency / Turnover Ratios
    pub working_capital_turnover: Decimal,
    pub inventory_turnover: Decimal,
    pub inventory_days: Decimal,
    pub debtors_turnover: Decimal,
    pub receivable_days: Decimal,
    pub creditors_turnover: Decimal,
    pub payable_days: Decimal,
    pub cash_conversion_cycle_days: Decimal,
    pub fixed_assets_turnover: Decimal,
    pub total_assets_turnover: Decimal,
}

fn safe_div(num: Decimal, den: Decimal) -> Decimal {
    if den.abs() > dec(1e-9) {
        round2(num / den)
    } else {
        Decimal::ZERO
    }
}

pub fn compute_ratio_analysis(fin: &FinancialSummary) -> RatioAnalysisSummary {
    let hundred = Decimal::from(100);
    let two = Decimal::from(2);
    let days_year = Decimal::from(365);
    let working_capital = round2(fin.current_assets - fin.current_liabilities);
    let quick_assets = (fin.current_assets - fin.closing_stock_value).max(Decimal::ZERO);
    let fixed_assets = round2((fin.total_assets - fin.current_assets).max(Decimal::ZERO));
    let cogs = round2((fin.opening_stock_value + fin.purchase_total + fin.direct_expense - fin.closing_stock_value).max(Decimal::ZERO));
    let capital_employed = round2(fin.capital_total + fin.total_debt);
    let avg_stock = if fin.opening_stock_value > Decimal::ZERO {
        (fin.opening_stock_value + fin.closing_stock_value) / two
    } else {
        fin.closing_stock_value
    };
    let operating_profit = fin.gross_profit + fin.indirect_income - fin.indirect_expense;
    let operating_cost = cogs + fin.indirect_expense;

    let current_ratio = safe_div(fin.current_assets, fin.current_liabilities);
    let quick_ratio = safe_div(quick_assets, fin.current_liabilities);
    let cash_ratio = safe_div(fin.cash_and_bank, fin.current_liabilities);
    let net_working_capital_pct = safe_div(working_capital * hundred, fin.total_assets);

    let debt_to_equity = safe_div(fin.total_debt, fin.capital_total);
    let debt_to_assets = safe_div(fin.total_debt, fin.total_assets);
    let proprietary_ratio_pct = safe_div(fin.capital_total * hundred, fin.total_assets);
    let debtors_to_creditors = safe_div(fin.debtors_total, fin.creditors_total);

    let gross_profit_pct = safe_div(fin.gross_profit * hundred, fin.sales_total);
    let net_profit_pct = safe_div(fin.net_profit * hundred, fin.sales_total);
    let operating_profit_pct = safe_div(operating_profit * hundred, fin.sales_total);
    let operating_cost_pct = safe_div(operating_cost * hundred, fin.sales_total);
    let roi_pct = safe_div(fin.net_profit * hundred, fin.capital_total);
    let roa_pct = safe_div(fin.net_profit * hundred, fin.total_assets);
    let roce_pct = safe_div(fin.net_profit * hundred, capital_employed);

    let working_capital_turnover = if working_capital > Decimal::ZERO {
        safe_div(fin.sales_total, working_capital)
    } else {
        Decimal::ZERO
    };
    let inventory_turnover = safe_div(cogs, avg_stock);
    let inventory_days = safe_div(days_year, inventory_turnover);
    let debtors_turnover = safe_div(fin.sales_total, fin.debtors_total);
    let receivable_days = safe_div(days_year, debtors_turnover);
    let creditors_turnover = safe_div(fin.purchase_total, fin.creditors_total);
    let payable_days = safe_div(days_year, creditors_turnover);
    let cash_conversion_cycle_days = round2(inventory_days + receivable_days - payable_days);
    let fixed_assets_turnover = safe_div(fin.sales_total, fixed_assets);
    let total_assets_turnover = safe_div(fin.sales_total, fin.total_assets);

    RatioAnalysisSummary {
        working_capital,
        cogs,
        fixed_assets,
        capital_employed,
        current_ratio,
        quick_ratio,
        cash_ratio,
        net_working_capital_pct,
        debt_to_equity,
        debt_to_assets,
        proprietary_ratio_pct,
        debtors_to_creditors,
        gross_profit_pct,
        net_profit_pct,
        operating_profit_pct,
        operating_cost_pct,
        roi_pct,
        roa_pct,
        roce_pct,
        working_capital_turnover,
        inventory_turnover,
        inventory_days,
        debtors_turnover,
        receivable_days,
        creditors_turnover,
        payable_days,
        cash_conversion_cycle_days,
        fixed_assets_turnover,
        total_assets_turnover,
    }
}

/// Create a linked immutable reversal voucher flipping Dr/Cr on all entries.
pub fn reverse_voucher_in_company(
    company: &mut Company,
    voucher_id: &str,
    reversal_date: &str,
    reason: &str,
    is_adviser: bool,
) -> Result<String, String> {
    let orig_idx = company
        .vouchers
        .iter()
        .position(|v| v.id == voucher_id)
        .ok_or_else(|| "Voucher not found".to_string())?;
    let orig = company.vouchers[orig_idx].clone();
    if orig.is_cancelled || orig.is_proforma {
        return Err("Cannot reverse a cancelled or Pro-Forma voucher.".into());
    }
    if orig.reversal_voucher_id.is_some() {
        return Err("This voucher has already been reversed.".into());
    }
    let has_tax = orig.total_cgst > Decimal::ZERO
        || orig.total_sgst > Decimal::ZERO
        || orig.total_igst > Decimal::ZERO;
    tcraft_accounting::check_lock_dates(
        company.lock_date_all.as_deref(),
        company.lock_date_tax.as_deref(),
        company.lock_date_adviser.as_deref(),
        reversal_date,
        has_tax,
        is_adviser,
    )?;

    let rev_id = next_unique_id("v_rev");
    let rev_num = format!("REV-{}", orig.voucher_number);
    let flipped_entries = orig
        .entries
        .iter()
        .map(|e| crate::models::VoucherLedgerEntry {
            ledger_id: e.ledger_id.clone(),
            drcr: match e.drcr {
                DrCr::Dr => DrCr::Cr,
                DrCr::Cr => DrCr::Dr,
            },
            amount: e.amount,
            cost_centre: e.cost_centre.clone(),
        })
        .collect();

    let mut rev = orig.clone();
    rev.id = rev_id.clone();
    rev.voucher_number = rev_num;
    rev.date = reversal_date.to_string();
    rev.entries = flipped_entries;
    rev.narration = if reason.trim().is_empty() {
        format!("Reversal of {}", orig.voucher_number)
    } else {
        format!("Reversal of {}: {}", orig.voucher_number, reason.trim())
    };
    rev.reversed_voucher_id = Some(orig.id.clone());
    rev.reversal_voucher_id = None;
    rev.irn.clear();
    rev.ack_no.clear();
    rev.ack_date.clear();
    rev.eway_bill_no.clear();

    company.vouchers[orig_idx].reversal_voucher_id = Some(rev_id.clone());
    company.vouchers.push(rev);
    Ok(rev_id)
}

/// Post all unposted Fixed Asset depreciation lines due on or before `up_to_date`.
pub fn post_due_depreciation_entries(company: &mut Company, up_to_date: &str) -> usize {
    let mut posted_count = 0usize;
    let mut new_vouchers = Vec::new();
    for asset in &mut company.fixed_assets {
        if asset.disposed {
            continue;
        }
        for line in &mut asset.depreciation_lines {
            if !line.posted && line.period_date.as_str() <= up_to_date && line.amount > Decimal::ZERO {
                let vid = next_unique_id("v_dep");
                let mut v = Voucher::new_empty(VoucherType::Journal, &line.period_date);
                v.id = vid.clone();
                v.voucher_number = format!(
                    "DEP/{}/{}",
                    asset.code,
                    &line.period_date[..7.min(line.period_date.len())]
                );
                v.narration = format!("Monthly depreciation for {} ({})", asset.name, asset.code);
                v.entries = vec![
                    crate::models::VoucherLedgerEntry {
                        ledger_id: asset.expense_ledger_id.clone(),
                        drcr: DrCr::Dr,
                        amount: line.amount,
                        cost_centre: String::new(),
                    },
                    crate::models::VoucherLedgerEntry {
                        ledger_id: asset.depreciation_ledger_id.clone(),
                        drcr: DrCr::Cr,
                        amount: line.amount,
                        cost_centre: String::new(),
                    },
                ];
                v.grand_total = line.amount;
                line.posted = true;
                line.voucher_id = Some(vid);
                new_vouchers.push(v);
                posted_count += 1;
            }
        }
    }
    company.vouchers.extend(new_vouchers);
    posted_count
}

/// Post all unposted Deferred Revenue/Expense recognition lines due on or before `up_to_date`.
pub fn post_due_deferred_entries(company: &mut Company, up_to_date: &str) -> usize {
    let mut posted_count = 0usize;
    let mut new_vouchers = Vec::new();
    for sched in &mut company.deferred_schedules {
        for line in &mut sched.lines {
            if !line.posted && line.period_date.as_str() <= up_to_date && line.amount > Decimal::ZERO {
                let vid = next_unique_id("v_def");
                let mut v = Voucher::new_empty(VoucherType::Journal, &line.period_date);
                v.id = vid.clone();
                v.voucher_number = format!(
                    "DEF/{}",
                    &line.period_date[..7.min(line.period_date.len())]
                );
                v.narration = format!("Deferred recognition: {}", sched.name);
                let (dr_l, cr_l) = match sched.kind {
                    tcraft_accounting::DeferredKind::Revenue => (
                        sched.deferred_ledger_id.clone(),
                        sched.recognition_ledger_id.clone(),
                    ),
                    tcraft_accounting::DeferredKind::Expense => (
                        sched.recognition_ledger_id.clone(),
                        sched.deferred_ledger_id.clone(),
                    ),
                };
                v.entries = vec![
                    crate::models::VoucherLedgerEntry {
                        ledger_id: dr_l,
                        drcr: DrCr::Dr,
                        amount: line.amount,
                        cost_centre: String::new(),
                    },
                    crate::models::VoucherLedgerEntry {
                        ledger_id: cr_l,
                        drcr: DrCr::Cr,
                        amount: line.amount,
                        cost_centre: String::new(),
                    },
                ];
                v.grand_total = line.amount;
                line.posted = true;
                line.voucher_id = Some(vid);
                new_vouchers.push(v);
                posted_count += 1;
            }
        }
    }
    company.vouchers.extend(new_vouchers);
    posted_count
}

/// Post all unposted Loan EMI installments due on or before `up_to_date`.
pub fn post_due_loan_entries(company: &mut Company, up_to_date: &str) -> usize {
    let mut posted_count = 0usize;
    let mut new_vouchers = Vec::new();
    for loan in &mut company.loan_records {
        for line in &mut loan.schedule {
            if !line.posted && line.due_date.as_str() <= up_to_date && line.emi > Decimal::ZERO {
                let vid = next_unique_id("v_emi");
                let mut v = Voucher::new_empty(VoucherType::Payment, &line.due_date);
                v.id = vid.clone();
                v.voucher_number = format!("EMI/{}/{}", loan.name, line.installment_no);
                v.narration = format!("Loan EMI #{} to {}", line.installment_no, loan.lender);
                v.entries = vec![
                    crate::models::VoucherLedgerEntry {
                        ledger_id: loan.loan_ledger_id.clone(),
                        drcr: DrCr::Dr,
                        amount: line.principal,
                        cost_centre: String::new(),
                    },
                    crate::models::VoucherLedgerEntry {
                        ledger_id: loan.interest_ledger_id.clone(),
                        drcr: DrCr::Dr,
                        amount: line.interest,
                        cost_centre: String::new(),
                    },
                    crate::models::VoucherLedgerEntry {
                        ledger_id: loan.bank_ledger_id.clone(),
                        drcr: DrCr::Cr,
                        amount: line.emi,
                        cost_centre: String::new(),
                    },
                ];
                v.grand_total = line.emi;
                line.posted = true;
                line.voucher_id = Some(vid);
                new_vouchers.push(v);
                posted_count += 1;
            }
        }
    }
    company.vouchers.extend(new_vouchers);
    posted_count
}

/// Compute Ind AS 7 Cash Flow Statement (Direct & Indirect methods) over [from_date, to_date].
pub fn compute_cash_flow_statement(
    company: &Company,
    from_date: &str,
    to_date: &str,
    method: tcraft_accounting::CashFlowMethod,
) -> tcraft_accounting::CashFlowStatement {
    use std::collections::HashMap;
    use tcraft_accounting::{CashFlowLine, CashFlowMethod, CashFlowStatement};

    let ledger_map: HashMap<&str, &crate::models::Ledger> =
        company.ledgers.iter().map(|l| (l.id.as_str(), l)).collect();

    let is_cash_group = |g: &str| g == "Cash-in-Hand" || g == "Bank Accounts";

    let mut opening_cash = Decimal::ZERO;
    for l in &company.ledgers {
        if is_cash_group(&l.group) {
            opening_cash += match l.opening_drcr {
                DrCr::Dr => l.opening_balance,
                DrCr::Cr => -l.opening_balance,
            };
        }
    }

    let mut op_lines: Vec<CashFlowLine> = Vec::new();
    let mut inv_lines: Vec<CashFlowLine> = Vec::new();
    let mut fin_lines: Vec<CashFlowLine> = Vec::new();

    let mut receipts_from_customers = Decimal::ZERO;
    let mut receipts_vouchers = Vec::new();
    let mut payments_to_suppliers = Decimal::ZERO;
    let mut payments_vouchers = Vec::new();
    let mut operating_expenses_paid = Decimal::ZERO;
    let mut opex_vouchers = Vec::new();
    let mut investing_net = Decimal::ZERO;
    let mut inv_vouchers = Vec::new();
    let mut financing_net = Decimal::ZERO;
    let mut fin_vouchers = Vec::new();

    for v in &company.vouchers {
        if v.is_optional || v.is_cancelled || v.is_proforma || v.is_post_dated {
            continue;
        }
        let mut cash_delta = Decimal::ZERO;
        let mut counter_groups: Vec<&str> = Vec::new();
        for e in &v.entries {
            if let Some(l) = ledger_map.get(e.ledger_id.as_str()) {
                if is_cash_group(&l.group) {
                    cash_delta += match e.drcr {
                        DrCr::Dr => e.amount,
                        DrCr::Cr => -e.amount,
                    };
                } else {
                    counter_groups.push(l.group.as_str());
                }
            }
        }
        if v.date.as_str() < from_date {
            opening_cash += cash_delta;
            continue;
        }
        if v.date.as_str() > to_date || cash_delta == Decimal::ZERO {
            continue;
        }

        if counter_groups
            .iter()
            .any(|g| *g == "Fixed Assets" || *g == "Investments")
        {
            investing_net += cash_delta;
            inv_vouchers.push(v.id.clone());
        } else if counter_groups.iter().any(|g| {
            *g == "Capital Account"
                || *g == "Loans (Liability)"
                || *g == "Secured Loans"
                || *g == "Unsecured Loans"
        }) {
            financing_net += cash_delta;
            fin_vouchers.push(v.id.clone());
        } else if cash_delta > Decimal::ZERO {
            receipts_from_customers += cash_delta;
            receipts_vouchers.push(v.id.clone());
        } else if counter_groups
            .iter()
            .any(|g| *g == "Sundry Creditors" || *g == "Purchase Accounts")
        {
            payments_to_suppliers += cash_delta;
            payments_vouchers.push(v.id.clone());
        } else {
            operating_expenses_paid += cash_delta;
            opex_vouchers.push(v.id.clone());
        }
    }

    match method {
        CashFlowMethod::Direct => {
            op_lines.push(CashFlowLine {
                label: "Cash receipts from customers & sales".into(),
                amount: round2(receipts_from_customers),
                voucher_ids: receipts_vouchers,
            });
            op_lines.push(CashFlowLine {
                label: "Cash paid to suppliers & purchases".into(),
                amount: round2(payments_to_suppliers),
                voucher_ids: payments_vouchers,
            });
            op_lines.push(CashFlowLine {
                label: "Cash paid for operating expenses & taxes".into(),
                amount: round2(operating_expenses_paid),
                voucher_ids: opex_vouchers,
            });
        }
        CashFlowMethod::Indirect => {
            let fin = compute_financials(company, false);
            let mut dep_total = Decimal::ZERO;
            let mut dep_vouchers = Vec::new();
            for asset in &company.fixed_assets {
                for l in &asset.depreciation_lines {
                    if l.posted
                        && l.period_date.as_str() >= from_date
                        && l.period_date.as_str() <= to_date
                    {
                        dep_total += l.amount;
                        if let Some(vid) = &l.voucher_id {
                            dep_vouchers.push(vid.clone());
                        }
                    }
                }
            }
            let op_cash_total = round2(
                receipts_from_customers + payments_to_suppliers + operating_expenses_paid,
            );
            let wc_adj = round2(op_cash_total - fin.net_profit - dep_total);
            op_lines.push(CashFlowLine {
                label: "Net Profit before tax (from P&L)".into(),
                amount: round2(fin.net_profit),
                voucher_ids: vec![],
            });
            op_lines.push(CashFlowLine {
                label: "Add: Non-cash Depreciation & Amortization".into(),
                amount: round2(dep_total),
                voucher_ids: dep_vouchers,
            });
            op_lines.push(CashFlowLine {
                label: "Working capital & operating cash adjustments".into(),
                amount: wc_adj,
                voucher_ids: [receipts_vouchers, payments_vouchers, opex_vouchers].concat(),
            });
        }
    }

    inv_lines.push(CashFlowLine {
        label: "Purchase / Sale of Fixed Assets & Investments".into(),
        amount: round2(investing_net),
        voucher_ids: inv_vouchers,
    });
    fin_lines.push(CashFlowLine {
        label: "Capital, Borrowings & Loan Repayments".into(),
        amount: round2(financing_net),
        voucher_ids: fin_vouchers,
    });

    let operating_total = round2(op_lines.iter().map(|l| l.amount).sum());
    let investing_total = round2(inv_lines.iter().map(|l| l.amount).sum());
    let financing_total = round2(fin_lines.iter().map(|l| l.amount).sum());
    let net_change = round2(operating_total + investing_total + financing_total);
    let opening_cash = round2(opening_cash);
    let closing_cash = round2(opening_cash + net_change);

    CashFlowStatement {
        from_date: from_date.to_string(),
        to_date: to_date.to_string(),
        method,
        operating_lines: op_lines,
        operating_total,
        investing_lines: inv_lines,
        investing_total,
        financing_lines: fin_lines,
        financing_total,
        net_change,
        opening_cash,
        closing_cash,
    }
}

/// Resolves an existing ledger in `company.ledgers` by ID, exact name, or group,
/// or creates a new ledger with `preferred_name` & `group` so all ERP postings
/// are immediately accounted for in Balance Sheet, P&L, Trial Balance & Ledger Statements.
pub fn ensure_ledger_id(
    company: &mut Company,
    preferred_name: &str,
    group: &str,
    opening_drcr: DrCr,
) -> String {
    if let Some(l) = company.ledgers.iter().find(|l| {
        l.id == preferred_name
            || l.name.eq_ignore_ascii_case(preferred_name)
            || l.group.eq_ignore_ascii_case(group)
    }) {
        return l.id.clone();
    }
    let id = next_unique_id("led");
    company.ledgers.push(Ledger {
        id: id.clone(),
        name: preferred_name.to_string(),
        group: group.to_string(),
        opening_balance: Decimal::ZERO,
        opening_drcr,
        gstin: String::new(),
        state: company.state.clone(),
        state_code: company.state_code.clone(),
        pan: String::new(),
        address: String::new(),
        phone: String::new(),
        email: String::new(),
        credit_limit: Decimal::ZERO,
        gst_rate: Decimal::ZERO,
        is_bank_ledger: false,
        maintain_bill_by_bill: matches!(group, "Sundry Debtors" | "Sundry Creditors"),
        default_credit_days: 0,
    });
    id
}

/// Validates a stock picking inside `Company`, updates double-entry quants, creates backorder
/// if requested, updates `stock_valuation_layers`, and posts perpetual GL journal entries.
pub fn validate_picking_in_company(
    company: &mut Company,
    picking_idx: usize,
    create_backorder: bool,
    today: &str,
) -> Result<tcraft_inventory::ValidatePickingResult, String> {
    if picking_idx >= company.stock_pickings.len() {
        return Err("Invalid picking index".to_string());
    }
    let next_bo_id = next_unique_id("pk");
    let next_bo_name = format!("WH/BO/{:04}", company.stock_pickings.len() + 1);
    let mut picking = company.stock_pickings[picking_idx].clone();

    let res = tcraft_inventory::validate_picking(
        &mut picking,
        &mut company.stock_quants,
        &company.stock_lots,
        create_backorder,
        today,
        &next_bo_id,
        &next_bo_name,
    )?;

    let mut gl_hooks = Vec::new();
    for mv in &picking.moves {
        if mv.done_qty > Decimal::ZERO {
            let lot_id = mv.move_lines.first().and_then(|l| l.lot_id.as_deref());
            let (_val, hook_opt) = tcraft_inventory::compute_valuation_and_gl_hook(
                company.default_costing_method,
                &mv.product_id,
                lot_id,
                mv.done_qty,
                mv.unit_cost,
                picking.picking_type,
                &mut company.stock_valuation_layers,
                today,
                &picking.id,
            );
            if let Some(h) = hook_opt {
                gl_hooks.push(h);
            }
        }
    }

    company.stock_pickings[picking_idx] = picking;
    if let Some(bo) = res.backorder_picking.clone() {
        company.stock_pickings.push(bo);
    }

    if !gl_hooks.is_empty() {
        let mut entries = Vec::new();
        let mut total_gl = Decimal::ZERO;
        for h in &gl_hooks {
            if h.amount > Decimal::ZERO {
                let dr_id = ensure_ledger_id(company, &h.debit_account, "Stock-in-Hand", DrCr::Dr);
                let cr_id = ensure_ledger_id(company, &h.credit_account, "Current Liabilities", DrCr::Cr);
                entries.push(crate::models::VoucherLedgerEntry {
                    ledger_id: dr_id,
                    drcr: DrCr::Dr,
                    amount: h.amount,
                    cost_centre: String::new(),
                });
                entries.push(crate::models::VoucherLedgerEntry {
                    ledger_id: cr_id,
                    drcr: DrCr::Cr,
                    amount: h.amount,
                    cost_centre: String::new(),
                });
                total_gl += h.amount;
            }
        }
        if !entries.is_empty() {
            let mut v = Voucher::new_empty(VoucherType::Journal, today);
            v.id = next_unique_id("vch");
            v.voucher_number = format!("INV-GL/{:04}", company.vouchers.len() + 1);
            v.narration = format!(
                "Perpetual Inventory Valuation for {}",
                company.stock_pickings[picking_idx].name
            );
            v.entries = entries;
            v.grand_total = total_gl;
            company.vouchers.push(v);
        }
    }

    Ok(res)
}

/// Computes and posts a `LandedCost` into valuation layers and GL (`Dr Inventory / Cr Landed Cost Clearing`).
pub fn post_landed_cost_in_company(
    company: &mut Company,
    landed_cost_idx: usize,
) -> Result<Vec<tcraft_inventory::LandedCostAllocation>, String> {
    if landed_cost_idx >= company.landed_costs.len() {
        return Err("Invalid landed cost index".to_string());
    }
    let lc_snapshot = company.landed_costs[landed_cost_idx].clone();
    let allocs = tcraft_inventory::compute_landed_cost_allocations(&lc_snapshot, &company.stock_pickings);
    if allocs.is_empty() {
        return Err("No matching stock moves found in selected pickings".to_string());
    }
    let total_added: Decimal = allocs.iter().map(|a| a.added_landed_cost).sum();
    for a in &allocs {
        if a.added_landed_cost > Decimal::ZERO {
            company.stock_valuation_layers.push(tcraft_inventory::StockValuationLayer {
                id: next_unique_id("svl"),
                product_id: a.product_id.clone(),
                lot_id: None,
                picking_id: a.picking_id.clone(),
                date: lc_snapshot.date.clone(),
                quantity: Decimal::ZERO,
                remaining_qty: Decimal::ZERO,
                unit_cost: a.new_unit_cost,
                value: a.added_landed_cost,
                description: format!("Landed Cost {} ({})", lc_snapshot.name, a.product_name),
            });
        }
    }
    if total_added > Decimal::ZERO {
        let inv_id = ensure_ledger_id(company, "Inventory", "Stock-in-Hand", DrCr::Dr);
        let lc_id = ensure_ledger_id(company, "Landed Cost Clearing", "Direct Expenses", DrCr::Cr);
        let mut v = Voucher::new_empty(VoucherType::Journal, &lc_snapshot.date);
        v.id = next_unique_id("vch");
        v.voucher_number = format!("LC-GL/{:04}", company.vouchers.len() + 1);
        v.narration = format!("Landed Cost Adjustment: {}", lc_snapshot.name);
        v.entries = vec![
            crate::models::VoucherLedgerEntry {
                ledger_id: inv_id,
                drcr: DrCr::Dr,
                amount: total_added,
                cost_centre: String::new(),
            },
            crate::models::VoucherLedgerEntry {
                ledger_id: lc_id,
                drcr: DrCr::Cr,
                amount: total_added,
                cost_centre: String::new(),
            },
        ];
        v.grand_total = total_added;
        company.vouchers.push(v);
    }
    company.landed_costs[landed_cost_idx].allocations = allocs.clone();
    company.landed_costs[landed_cost_idx].state = "Posted".to_string();
    Ok(allocs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_default_workspace;

    #[test]
    fn test_ratio_analysis_completeness_and_invariants() {
        let ws = create_default_workspace();
        let fin = compute_financials(&ws.companies[0], false);
        let r = compute_ratio_analysis(&fin);

        assert!((r.working_capital - round2(fin.current_assets - fin.current_liabilities)).abs() < dec(0.02));
        assert!(r.current_ratio >= r.quick_ratio);
        assert!(r.quick_ratio >= r.cash_ratio || fin.current_liabilities == Decimal::ZERO);
        if fin.sales_total > Decimal::ZERO {
            assert!((r.gross_profit_pct - round2((fin.gross_profit / fin.sales_total) * Decimal::from(100))).abs() < dec(0.02));
            assert!((r.net_profit_pct - round2((fin.net_profit / fin.sales_total) * Decimal::from(100))).abs() < dec(0.02));
        }
        assert!((r.cash_conversion_cycle_days - round2(r.inventory_days + r.receivable_days - r.payable_days)).abs() < dec(0.02));
    }

    #[test]
    fn test_cross_module_erp_flows_end_to_end() {
        let mut ws = create_default_workspace();
        let comp = &mut ws.companies[0];

        // 1. Order-to-Cash: CRM forecast -> Sales Order loyalty -> Inventory picking validation + GL
        assert!(tcraft_crm::weighted_revenue_forecast(&comp.crm_leads) > Decimal::ZERO);
        let disc = tcraft_sales::apply_loyalty_code(&mut comp.sales_orders[0], &comp.loyalty_programs, "TCRAFT10").unwrap();
        assert!(disc > Decimal::ZERO);
        let pk_res = validate_picking_in_company(comp, 0, false, "2026-12-12").unwrap();
        assert!(pk_res.quants_updated > 0);

        // 2. Procure-to-Pay: 3-way match detects mismatch and blocks payment until overridden
        assert!(tcraft_purchase::can_approve_vendor_bill_payment(&comp.purchase_orders[0]).is_err());

        // 3. Plan-to-Produce: Multi-level BoM explosion + MO production
        let exp = tcraft_mrp::explode_bom_multilevel("bom_seed_1", Decimal::from(5), &comp.boms, 3);
        assert!(!exp.is_empty());
        let _ = tcraft_mrp::produce_mo(&mut comp.manufacturing_orders[0], Decimal::from(5), false, "", "");
        assert!(comp.manufacturing_orders[0].wip_value > Decimal::ZERO);

        // 4. Hire-to-Retire & Services: Kiosk punch -> Payslip -> Project Profitability
        let msg = tcraft_hr::kiosk_punch_in_out(&mut comp.attendance_punches, &comp.hr_employees[0], "2026-12-12", "09:00", tcraft_hr::PunchMode::Badge);
        assert!(msg.contains("Welcome"));
        let slip = tcraft_hr::compute_payslip(&comp.hr_employees[0], "2026-12", Decimal::from(30), Decimal::from(30), &comp.salary_rules);
        assert!(slip.net_pay > Decimal::ZERO);
        let prof = tcraft_projects::compute_project_profitability(&comp.projects[0], &comp.timesheet_entries, Decimal::ZERO);
        assert!(prof.net_profit > Decimal::ZERO);

        // 5. Marketing Loop: Segment filter -> Unsubscribe suppression
        let matched_before = tcraft_marketing::filter_matching_contacts(&comp.mailing_contacts, &comp.mailing_lists[0]).len();
        assert_eq!(matched_before, 2);
        tcraft_marketing::handle_unsubscribe_or_bounce(&mut comp.mailing_contacts, "ops@deccan.example.in", false);
        let matched_after = tcraft_marketing::filter_matching_contacts(&comp.mailing_contacts, &comp.mailing_lists[0]).len();
        assert_eq!(matched_after, 1);

        // 6. SmartFind indexes new entities across all modules
        let idx = crate::smart_find::SmartFindIndex::build(comp);
        assert!(!idx.search("Annual Steel", 5).is_empty());
        assert!(!idx.search("WH/MO/0001", 5).is_empty());
        assert!(!idx.search("PO/26-27/001", 5).is_empty());

        // 7. Financial integration: ERP vouchers posted into real ledgers balance in Trial Balance
        let fin = compute_financials(comp, false);
        let dr_sum: Decimal = fin.trial_balance.iter().map(|r| r.closing_dr).sum();
        let cr_sum: Decimal = fin.trial_balance.iter().map(|r| r.closing_cr).sum();
        assert_eq!(dr_sum, cr_sum);
    }
}
