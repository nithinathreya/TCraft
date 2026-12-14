use rust_decimal::Decimal;

/// Computes state-wise monthly Professional Tax (Karnataka & Maharashtra slabs).
pub fn compute_professional_tax(state_code: &str, monthly_gross: Decimal, month: u32) -> Decimal {
    match state_code.trim().to_uppercase().as_str() {
        "KA" | "29" => {
            if monthly_gross >= Decimal::from(25_000) {
                Decimal::from(200)
            } else {
                Decimal::ZERO
            }
        }
        "MH" | "27" => {
            if monthly_gross > Decimal::from(10_000) {
                if month == 2 {
                    Decimal::from(300)
                } else {
                    Decimal::from(200)
                }
            } else if monthly_gross > Decimal::from(7_500) {
                Decimal::from(175)
            } else {
                Decimal::ZERO
            }
        }
        _ => Decimal::ZERO,
    }
}

/// Builds NSDL FVU caret-delimited (`^`) `BH`/`CD`/`DD` records for e-TDS 26Q / e-TCS 27EQ.
pub fn build_nsdl_fvu_records(
    form_code: &str,
    tan: &str,
    quarter: &str,
    fy: &str,
    deductees: &[(&str, &str, Decimal, Decimal)], // (pan, section, gross, tds)
) -> Vec<String> {
    let total_tds: Decimal = deductees.iter().map(|(_, _, _, t)| *t).sum::<Decimal>().round_dp(2);
    let mut lines = Vec::with_capacity(deductees.len() + 2);
    lines.push(format!("1^BH^1^{form_code}^{tan}^{fy}^{quarter}^{}", deductees.len()));
    lines.push(format!("2^CD^1^1^{total_tds}^CHALLAN_001"));
    for (i, (pan, sec, gross, tds)) in deductees.iter().enumerate() {
        lines.push(format!(
            "{}^DD^1^1^{}^{pan}^{sec}^{}^{}",
            i + 3,
            i + 1,
            gross.round_dp(2),
            tds.round_dp(2)
        ));
    }
    lines
}
