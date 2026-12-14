use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScenarioVoucherKind {
    Actual,
    ReversingJournal,
    Memorandum,
    Optional,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioVoucher {
    pub id: String,
    pub kind: ScenarioVoucherKind,
    pub revenue_delta: Decimal,
    pub expense_delta: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErpScenario {
    pub id: String,
    pub name: String,
    pub include_actuals: bool,
    pub include_kinds: Vec<ScenarioVoucherKind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioPnlResult {
    pub total_revenue: Decimal,
    pub total_expense: Decimal,
    pub net_profit: Decimal,
}

/// Computes provisional Scenario P&L without mutating actual ledger/voucher balances.
pub fn compute_scenario_pnl(
    scenario: &ErpScenario,
    actual_revenue: Decimal,
    actual_expense: Decimal,
    vouchers: &[ScenarioVoucher],
) -> ScenarioPnlResult {
    let mut rev = if scenario.include_actuals {
        actual_revenue
    } else {
        Decimal::ZERO
    };
    let mut exp = if scenario.include_actuals {
        actual_expense
    } else {
        Decimal::ZERO
    };
    for v in vouchers {
        if scenario.include_kinds.contains(&v.kind) {
            rev += v.revenue_delta;
            exp += v.expense_delta;
        }
    }
    rev = rev.round_dp(2);
    exp = exp.round_dp(2);
    ScenarioPnlResult {
        total_revenue: rev,
        total_expense: exp,
        net_profit: (rev - exp).round_dp(2),
    }
}
