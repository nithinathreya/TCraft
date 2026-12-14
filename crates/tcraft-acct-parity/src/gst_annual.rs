use rust_decimal::Decimal;

/// Extracts taxable value and GST component from a tax-inclusive MRP.
pub fn extract_taxable_from_mrp(inclusive_total: Decimal, gst_rate_pct: Decimal) -> (Decimal, Decimal) {
    let divisor = Decimal::ONE + (gst_rate_pct / Decimal::from(100));
    let taxable = (inclusive_total / divisor).round_dp(2);
    let tax = (inclusive_total - taxable).round_dp(2);
    (taxable, tax)
}

/// Computes Composition scheme tax (CMP-08 / GSTR-4).
pub fn compute_composition_tax(turnover: Decimal, rate_pct: Decimal) -> Decimal {
    (turnover.max(Decimal::ZERO) * rate_pct / Decimal::from(100)).round_dp(2)
}

/// Computes balanced RCM auto-journal lines (Dr Input Tax / Cr Output RCM Liability).
pub fn compute_rcm_journal(
    taxable: Decimal,
    gst_rate_pct: Decimal,
) -> (Decimal, Decimal, Decimal) {
    let total_tax = (taxable * gst_rate_pct / Decimal::from(100)).round_dp(2);
    (total_tax, total_tax, Decimal::ZERO)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gstr9Summary {
    pub outward_taxable: Decimal,
    pub outward_tax: Decimal,
    pub itc_claimed: Decimal,
    pub net_cash_payable: Decimal,
}

pub fn build_gstr9_summary(
    outward_taxable: Decimal,
    outward_tax: Decimal,
    itc_claimed: Decimal,
) -> Gstr9Summary {
    let net = (outward_tax - itc_claimed).max(Decimal::ZERO).round_dp(2);
    Gstr9Summary {
        outward_taxable: outward_taxable.round_dp(2),
        outward_tax: outward_tax.round_dp(2),
        itc_claimed: itc_claimed.round_dp(2),
        net_cash_payable: net,
    }
}
