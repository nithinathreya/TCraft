use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostCategory {
    pub id: String,
    pub name: String,
    pub allocate_revenue_items: bool,
    pub allocate_non_revenue_items: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostCentreAllocationRule {
    pub cost_centre_id: String,
    pub percentage: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CostCentreClass {
    pub id: String,
    pub category_id: String,
    pub name: String,
    pub rules: Vec<CostCentreAllocationRule>,
}

/// Splits an amount across cost centres by percentage, absorbing rounding remainder on the last rule.
pub fn allocate_by_cost_class(
    class: &CostCentreClass,
    amount: Decimal,
) -> Result<Vec<(String, Decimal)>, String> {
    let pct_sum: Decimal = class.rules.iter().map(|r| r.percentage).sum();
    if pct_sum != Decimal::from(100) {
        return Err(format!(
            "Cost centre class '{}' percentages must sum to 100, got {}",
            class.name, pct_sum
        ));
    }
    let rounded_total = amount.round_dp(2);
    let mut allocated = Decimal::ZERO;
    let mut out = Vec::with_capacity(class.rules.len());
    for (idx, rule) in class.rules.iter().enumerate() {
        let share = if idx + 1 == class.rules.len() {
            rounded_total - allocated
        } else {
            (rounded_total * rule.percentage / Decimal::from(100)).round_dp(2)
        };
        allocated += share;
        out.push((rule.cost_centre_id.clone(), share));
    }
    Ok(out)
}
