use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashFlowStatement {
    pub operating: Decimal,
    pub investing: Decimal,
    pub financing: Decimal,
    pub net_change: Decimal,
    pub closing_cash: Decimal,
}

/// Indirect Cash Flow Statement using exact Decimal arithmetic.
pub fn compute_cash_flow_indirect(
    opening_cash: Decimal,
    net_profit: Decimal,
    depreciation_addback: Decimal,
    working_capital_change: Decimal,
    investing_net: Decimal,
    financing_net: Decimal,
) -> CashFlowStatement {
    let operating = (net_profit + depreciation_addback + working_capital_change).round_dp(2);
    let investing = investing_net.round_dp(2);
    let financing = financing_net.round_dp(2);
    let net_change = (operating + investing + financing).round_dp(2);
    CashFlowStatement {
        operating,
        investing,
        financing,
        net_change,
        closing_cash: (opening_cash + net_change).round_dp(2),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FundsFlowSummary {
    pub sources_total: Decimal,
    pub applications_total: Decimal,
    pub net_working_capital_change: Decimal,
}

pub fn compute_funds_flow(sources: &[Decimal], applications: &[Decimal]) -> FundsFlowSummary {
    let s: Decimal = sources.iter().copied().sum::<Decimal>().round_dp(2);
    let a: Decimal = applications.iter().copied().sum::<Decimal>().round_dp(2);
    FundsFlowSummary {
        sources_total: s,
        applications_total: a,
        net_working_capital_change: (s - a).round_dp(2),
    }
}

/// Projects future cash balance across scheduled inflow/outflow buckets.
pub fn project_cash_flow(opening_cash: Decimal, periods: &[(Decimal, Decimal)]) -> Vec<Decimal> {
    let mut bal = opening_cash.round_dp(2);
    let mut out = Vec::with_capacity(periods.len());
    for (inflow, outflow) in periods {
        bal = (bal + *inflow - *outflow).round_dp(2);
        out.push(bal);
    }
    out
}
