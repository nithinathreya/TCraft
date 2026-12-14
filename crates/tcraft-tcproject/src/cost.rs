//! Project Budgets, Effective-Dated Rates, Time/Cost Entries & GST Invoice Bridge.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HourlyRate {
    pub id: String,
    pub employee_id: String,
    pub project_id: Option<String>, // None = global default rate
    pub valid_from: String,         // YYYY-MM-DD
    pub rate_per_hour: Decimal,
}

impl Default for HourlyRate {
    fn default() -> Self {
        Self {
            id: String::new(),
            employee_id: String::new(),
            project_id: None,
            valid_from: "2026-01-01".into(),
            rate_per_hour: Decimal::from(1000),
        }
    }
}

pub fn resolve_hourly_rate(
    rates: &[HourlyRate],
    employee_id: &str,
    project_id: &str,
    spent_on: &str,
) -> Decimal {
    // 1. Prefer project-specific rate with latest valid_from <= spent_on
    let proj_rate = rates
        .iter()
        .filter(|r| {
            r.employee_id == employee_id
                && r.project_id.as_deref() == Some(project_id)
                && r.valid_from.as_str() <= spent_on
        })
        .max_by(|a, b| a.valid_from.cmp(&b.valid_from));
    if let Some(r) = proj_rate {
        return r.rate_per_hour;
    }
    // 2. Fallback to global default rate
    rates
        .iter()
        .filter(|r| {
            r.employee_id == employee_id
                && r.project_id.is_none()
                && r.valid_from.as_str() <= spent_on
        })
        .max_by(|a, b| a.valid_from.cmp(&b.valid_from))
        .map(|r| r.rate_per_hour)
        .unwrap_or(Decimal::ZERO)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CostType {
    pub id: String,
    pub name: String,
    pub unit_name: String,
    pub sac_code: String,
}

impl Default for CostType {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            unit_name: "unit".into(),
            sac_code: "998314".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CostRate {
    pub id: String,
    pub cost_type_id: String,
    pub valid_from: String,
    pub unit_cost: Decimal,
}

impl Default for CostRate {
    fn default() -> Self {
        Self {
            id: String::new(),
            cost_type_id: String::new(),
            valid_from: "2026-01-01".into(),
            unit_cost: Decimal::ZERO,
        }
    }
}

pub fn resolve_cost_rate(rates: &[CostRate], cost_type_id: &str, spent_on: &str) -> Decimal {
    rates
        .iter()
        .filter(|r| r.cost_type_id == cost_type_id && r.valid_from.as_str() <= spent_on)
        .max_by(|a, b| a.valid_from.cmp(&b.valid_from))
        .map(|r| r.unit_cost)
        .unwrap_or(Decimal::ZERO)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LaborBudgetItem {
    pub employee_id: String,
    pub planned_hours: Decimal,
    pub planned_rate: Decimal,
}

impl Default for LaborBudgetItem {
    fn default() -> Self {
        Self {
            employee_id: String::new(),
            planned_hours: Decimal::ZERO,
            planned_rate: Decimal::ZERO,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MaterialBudgetItem {
    pub cost_type_id: String,
    pub planned_units: Decimal,
    pub planned_unit_cost: Decimal,
}

impl Default for MaterialBudgetItem {
    fn default() -> Self {
        Self {
            cost_type_id: String::new(),
            planned_units: Decimal::ZERO,
            planned_unit_cost: Decimal::ZERO,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectBudget {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub base_amount: Decimal,
    pub labor_items: Vec<LaborBudgetItem>,
    pub material_items: Vec<MaterialBudgetItem>,
}

impl Default for ProjectBudget {
    fn default() -> Self {
        Self {
            id: String::new(),
            project_id: String::new(),
            name: String::new(),
            base_amount: Decimal::ZERO,
            labor_items: Vec::new(),
            material_items: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TimeEntry {
    pub id: String,
    pub project_id: String,
    pub wp_id: String,
    pub employee_id: String,
    pub activity_name: String,
    pub spent_on: String,
    pub hours: Decimal,
    pub rate: Decimal,
    pub overridden_costs: Option<Decimal>,
    pub billable: bool,
    pub ongoing: bool,
    pub started_at_utc: Option<String>,
    pub billed_voucher_id: Option<String>,
    pub notes: String,
}

impl Default for TimeEntry {
    fn default() -> Self {
        Self {
            id: String::new(),
            project_id: String::new(),
            wp_id: String::new(),
            employee_id: String::new(),
            activity_name: "Development".into(),
            spent_on: String::new(),
            hours: Decimal::ZERO,
            rate: Decimal::ZERO,
            overridden_costs: None,
            billable: true,
            ongoing: false,
            started_at_utc: None,
            billed_voucher_id: None,
            notes: String::new(),
        }
    }
}

impl TimeEntry {
    pub fn effective_cost(&self) -> Decimal {
        self.overridden_costs
            .unwrap_or_else(|| (self.hours * self.rate).round_dp(2))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CostEntry {
    pub id: String,
    pub project_id: String,
    pub wp_id: String,
    pub cost_type_id: String,
    pub spent_on: String,
    pub units: Decimal,
    pub unit_cost: Decimal,
    pub overridden_costs: Option<Decimal>,
    pub billable: bool,
    pub billed_voucher_id: Option<String>,
    pub notes: String,
}

impl Default for CostEntry {
    fn default() -> Self {
        Self {
            id: String::new(),
            project_id: String::new(),
            wp_id: String::new(),
            cost_type_id: String::new(),
            spent_on: String::new(),
            units: Decimal::ZERO,
            unit_cost: Decimal::ZERO,
            overridden_costs: None,
            billable: true,
            billed_voucher_id: None,
            notes: String::new(),
        }
    }
}

impl CostEntry {
    pub fn effective_cost(&self) -> Decimal {
        self.overridden_costs
            .unwrap_or_else(|| (self.units * self.unit_cost).round_dp(2))
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProjectFinancials {
    pub planned_labor: Decimal,
    pub planned_material: Decimal,
    pub actual_labor: Decimal,
    pub actual_material: Decimal,
    pub total_planned: Decimal,
    pub total_spent: Decimal,
    pub available_budget: Decimal,
    pub spent_ratio_pct: Decimal,
    pub unbilled_amount: Decimal,
    pub billed_amount: Decimal,
}

pub fn compute_project_financials(
    project_id: &str,
    budgets: &[ProjectBudget],
    time_entries: &[TimeEntry],
    cost_entries: &[CostEntry],
) -> ProjectFinancials {
    let mut fin = ProjectFinancials::default();
    let mut base = Decimal::ZERO;
    for b in budgets.iter().filter(|b| b.project_id == project_id) {
        base += b.base_amount;
        for l in &b.labor_items {
            fin.planned_labor += (l.planned_hours * l.planned_rate).round_dp(2);
        }
        for m in &b.material_items {
            fin.planned_material += (m.planned_units * m.planned_unit_cost).round_dp(2);
        }
    }
    fin.total_planned = base + fin.planned_labor + fin.planned_material;

    for t in time_entries.iter().filter(|t| t.project_id == project_id) {
        let c = t.effective_cost();
        fin.actual_labor += c;
        if t.billable {
            if t.billed_voucher_id.is_some() {
                fin.billed_amount += c;
            } else {
                fin.unbilled_amount += c;
            }
        }
    }
    for ce in cost_entries.iter().filter(|ce| ce.project_id == project_id) {
        let c = ce.effective_cost();
        fin.actual_material += c;
        if ce.billable {
            if ce.billed_voucher_id.is_some() {
                fin.billed_amount += c;
            } else {
                fin.unbilled_amount += c;
            }
        }
    }

    fin.total_spent = fin.actual_labor + fin.actual_material;
    fin.available_budget = fin.total_planned - fin.total_spent;
    if fin.total_planned > Decimal::ZERO {
        fin.spent_ratio_pct = ((fin.total_spent / fin.total_planned) * Decimal::from(100)).round_dp(1);
    }
    fin
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceLineDraft {
    pub description: String,
    pub sac_code: String,
    pub qty: Decimal,
    pub rate: Decimal,
    pub taxable_amount: Decimal,
}

/// Collects unbilled billable TimeEntry and CostEntry items for a project as GST invoice lines.
pub fn build_billable_invoice_lines(
    project_id: &str,
    time_entries: &[TimeEntry],
    cost_entries: &[CostEntry],
    cost_types: &[CostType],
) -> Vec<InvoiceLineDraft> {
    let mut lines = Vec::new();
    for t in time_entries
        .iter()
        .filter(|t| t.project_id == project_id && t.billable && t.billed_voucher_id.is_none() && t.hours > Decimal::ZERO)
    {
        lines.push(InvoiceLineDraft {
            description: format!("{} ({})", t.activity_name, t.spent_on),
            sac_code: "998314".into(),
            qty: t.hours,
            rate: t.rate,
            taxable_amount: t.effective_cost(),
        });
    }
    for ce in cost_entries
        .iter()
        .filter(|c| c.project_id == project_id && c.billable && c.billed_voucher_id.is_none() && c.units > Decimal::ZERO)
    {
        let (ct_name, sac) = cost_types
            .iter()
            .find(|ct| ct.id == ce.cost_type_id)
            .map(|ct| (ct.name.as_str(), ct.sac_code.as_str()))
            .unwrap_or(("Project Expense", "998399"));
        lines.push(InvoiceLineDraft {
            description: format!("{} ({})", ct_name, ce.spent_on),
            sac_code: sac.into(),
            qty: ce.units,
            rate: ce.unit_cost,
            taxable_amount: ce.effective_cost(),
        });
    }
    lines
}
