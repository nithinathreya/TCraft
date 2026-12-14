use rust_decimal::Decimal;

pub struct EpfEcrRow {
    pub uan: String,
    pub member_name: String,
    pub gross_wages: Decimal,
    pub epf_wages: Decimal,
    pub ncp_days: u8,
}

/// Generates Indian EPFO ECR `#~#`-delimited upload line (12% EE, 8.33% EPS capped at ₹15,000, 3.67% ER EPF).
pub fn format_epf_ecr_line(row: &EpfEcrRow) -> String {
    let cap = Decimal::from(15_000);
    let eps_wages = row.epf_wages.min(cap).round_dp(0);
    let epf_wages = row.epf_wages.round_dp(0);
    let ee_share = (epf_wages * Decimal::new(12, 2)).round_dp(0);
    let eps_share = (eps_wages * Decimal::new(833, 4)).round_dp(0);
    let er_diff = (ee_share - eps_share).max(Decimal::ZERO);
    format!(
        "{}#~#{}#~#{}#~#{}#~#{}#~#{}#~#{}#~#{}#~#{}#~#{}#~#0",
        row.uan,
        row.member_name,
        row.gross_wages.round_dp(0),
        epf_wages,
        eps_wages,
        eps_wages,
        ee_share,
        eps_share,
        er_diff,
        row.ncp_days
    )
}

/// Computes ESIC employee (0.75%) and employer (3.25%) contributions when gross <= ₹21,000.
pub fn compute_esi_contribution(gross_monthly: Decimal) -> (Decimal, Decimal) {
    if gross_monthly > Decimal::from(21_000) || gross_monthly <= Decimal::ZERO {
        return (Decimal::ZERO, Decimal::ZERO);
    }
    let ee = (gross_monthly * Decimal::new(75, 4)).round_dp(0);
    let er = (gross_monthly * Decimal::new(325, 4)).round_dp(0);
    (ee, er)
}

/// Compares simplified annual tax under Old vs. New regime (exact Decimal slabs).
pub fn compute_annual_tax_new_regime(taxable_income: Decimal) -> Decimal {
    let inc = taxable_income.max(Decimal::ZERO);
    let mut tax = Decimal::ZERO;
    let slabs = [
        (Decimal::from(300_000), Decimal::from(700_000), Decimal::new(5, 2)),
        (Decimal::from(700_000), Decimal::from(1_000_000), Decimal::new(10, 2)),
        (Decimal::from(1_000_000), Decimal::from(1_200_000), Decimal::new(15, 2)),
        (Decimal::from(1_200_000), Decimal::from(1_500_000), Decimal::new(20, 2)),
    ];
    for (lo, hi, rate) in slabs {
        if inc > lo {
            let chunk = (inc.min(hi) - lo).max(Decimal::ZERO);
            tax += chunk * rate;
        }
    }
    if inc > Decimal::from(1_500_000) {
        tax += (inc - Decimal::from(1_500_000)) * Decimal::new(30, 2);
    }
    tax.round_dp(2)
}
