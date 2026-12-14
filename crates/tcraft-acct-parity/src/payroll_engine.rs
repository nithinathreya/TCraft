use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PayHeadType {
    Earning,
    Deduction,
    EmployerStatutory,
    Gratuity,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PayHeadCalcType {
    FlatRate,
    OnAttendance,
    OnProduction,
    PercentOfBase,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayHead {
    pub id: String,
    pub name: String,
    pub head_type: PayHeadType,
    pub calc_type: PayHeadCalcType,
    pub rate: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayrollSummary {
    pub gross_earnings: Decimal,
    pub total_deductions: Decimal,
    pub net_pay: Decimal,
    pub employer_statutory: Decimal,
}

/// Auto-fills balanced payroll components using exact Decimal math.
pub fn compute_payroll_summary(
    heads: &[PayHead],
    basic_amount: Decimal,
    days_present: Decimal,
    total_days: Decimal,
) -> PayrollSummary {
    let mut gross = Decimal::ZERO;
    let mut ded = Decimal::ZERO;
    let mut er = Decimal::ZERO;
    for h in heads {
        let amt = match h.calc_type {
            PayHeadCalcType::FlatRate => h.rate,
            PayHeadCalcType::OnAttendance => {
                if total_days > Decimal::ZERO {
                    h.rate * days_present / total_days
                } else {
                    Decimal::ZERO
                }
            }
            PayHeadCalcType::OnProduction => h.rate * days_present,
            PayHeadCalcType::PercentOfBase => basic_amount * h.rate / Decimal::from(100),
        }
        .round_dp(2);
        match h.head_type {
            PayHeadType::Earning => gross += amt,
            PayHeadType::Deduction => ded += amt,
            PayHeadType::EmployerStatutory | PayHeadType::Gratuity => er += amt,
        }
    }
    gross = gross.round_dp(2);
    ded = ded.round_dp(2);
    er = er.round_dp(2);
    PayrollSummary {
        gross_earnings: gross,
        total_deductions: ded,
        net_pay: (gross - ded).round_dp(2),
        employer_statutory: er,
    }
}
