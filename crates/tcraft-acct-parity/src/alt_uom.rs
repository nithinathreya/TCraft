use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlternateUom {
    pub primary_unit: String,
    pub alt_unit: String,
    pub primary_per_alt: Decimal, // e.g., 1 Box = 12 Nos -> primary_per_alt = 12
}

pub fn convert_to_alternate(primary_qty: Decimal, uom: &AlternateUom) -> Decimal {
    if uom.primary_per_alt <= Decimal::ZERO {
        return Decimal::ZERO;
    }
    (primary_qty / uom.primary_per_alt).round_dp(4)
}

pub fn format_dual_qty(primary_qty: Decimal, uom: &AlternateUom) -> String {
    let alt = convert_to_alternate(primary_qty, uom).round_dp(2);
    format!("{primary_qty} {} ({alt} {})", uom.primary_unit, uom.alt_unit)
}
