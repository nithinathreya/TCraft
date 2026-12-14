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

/// Finance Bill 2025-26 New Tax Regime (Sec 115BAC) with ₹75,000 Std Deduction,
/// ₹12,00,000 Sec 87A rebate, marginal relief, and 4% Health & Education Cess.
pub fn compute_annual_tax_new_regime_fy2526(annual_gross_salary: Decimal) -> Decimal {
    let taxable = (annual_gross_salary - Decimal::from(75_000)).max(Decimal::ZERO);
    let slab = |lo: i64, hi: i64, pct: i64| -> Decimal {
        let lo_d = Decimal::from(lo);
        let hi_d = Decimal::from(hi);
        if taxable <= lo_d {
            Decimal::ZERO
        } else {
            ((taxable.min(hi_d) - lo_d) * Decimal::from(pct) / Decimal::from(100)).round_dp(2)
        }
    };
    let mut base_tax = slab(400_000, 800_000, 5)
        + slab(800_000, 1_200_000, 10)
        + slab(1_200_000, 1_600_000, 15)
        + slab(1_600_000, 2_000_000, 20)
        + slab(2_000_000, 2_400_000, 25);
    if taxable > Decimal::from(2_400_000) {
        base_tax += ((taxable - Decimal::from(2_400_000)) * Decimal::from(30) / Decimal::from(100)).round_dp(2);
    }
    let limit = Decimal::from(1_200_000);
    if taxable <= limit {
        base_tax = Decimal::ZERO;
    } else {
        let excess_income = taxable - limit;
        if base_tax > excess_income {
            base_tax = excess_income;
        }
    }
    let cess = (base_tax * Decimal::from(4) / Decimal::from(100)).round_dp(2);
    (base_tax + cess).round_dp(2)
}

/// Payment of Gratuity Act formula: (15 / 26) * last_drawn_basic_da * completed_years (5+ yrs).
pub fn compute_gratuity(last_drawn_basic_da: Decimal, completed_years: u32) -> Decimal {
    if completed_years < 5 {
        return Decimal::ZERO;
    }
    (last_drawn_basic_da * Decimal::from(15) * Decimal::from(completed_years) / Decimal::from(26))
        .round_dp(2)
}

#[cfg(test)]
mod fy2526_tests {
    use super::*;

    #[test]
    fn test_fy2526_rebate_and_gratuity() {
        assert_eq!(compute_annual_tax_new_regime_fy2526(Decimal::from(1_275_000)), Decimal::ZERO);
        assert_eq!(compute_annual_tax_new_regime_fy2526(Decimal::from(1_285_000)), Decimal::from(10_400));
        assert_eq!(compute_gratuity(Decimal::from(26_000), 4), Decimal::ZERO);
        assert_eq!(compute_gratuity(Decimal::from(26_000), 5), Decimal::from(75_000));
    }
}
