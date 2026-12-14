use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceSlab {
    pub price_level: String,
    pub stock_item_id: String,
    pub effective_from: NaiveDate,
    pub from_qty: Decimal,
    pub to_qty: Option<Decimal>,
    pub rate: Decimal,
    pub discount_pct: Decimal,
}

/// Looks up the effective rate & discount for a price level, item, date, and quantity.
pub fn lookup_slab_rate(
    slabs: &[PriceSlab],
    price_level: &str,
    stock_item_id: &str,
    as_of: NaiveDate,
    qty: Decimal,
) -> Option<(Decimal, Decimal)> {
    slabs
        .iter()
        .filter(|s| {
            s.price_level.eq_ignore_ascii_case(price_level)
                && s.stock_item_id == stock_item_id
                && s.effective_from <= as_of
                && qty >= s.from_qty
                && s.to_qty.map(|hi| qty <= hi).unwrap_or(true)
        })
        .max_by_key(|s| (s.effective_from, s.from_qty))
        .map(|s| (s.rate, s.discount_pct))
}
