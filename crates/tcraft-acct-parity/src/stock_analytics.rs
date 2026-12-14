use chrono::NaiveDate;
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockAgeingBuckets {
    pub days_0_30: Decimal,
    pub days_31_60: Decimal,
    pub days_61_90: Decimal,
    pub days_over_90: Decimal,
}

impl StockAgeingBuckets {
    pub fn total(&self) -> Decimal {
        (self.days_0_30 + self.days_31_60 + self.days_61_90 + self.days_over_90).round_dp(2)
    }
}

/// Computes ageing buckets reconciling to closing stock value.
pub fn compute_stock_ageing_buckets(
    lots: &[(NaiveDate, Decimal)],
    as_of: NaiveDate,
) -> StockAgeingBuckets {
    let mut b = StockAgeingBuckets {
        days_0_30: Decimal::ZERO,
        days_31_60: Decimal::ZERO,
        days_61_90: Decimal::ZERO,
        days_over_90: Decimal::ZERO,
    };
    for (dt, val) in lots {
        let age = (as_of - *dt).num_days();
        if age <= 30 {
            b.days_0_30 += *val;
        } else if age <= 60 {
            b.days_31_60 += *val;
        } else if age <= 90 {
            b.days_61_90 += *val;
        } else {
            b.days_over_90 += *val;
        }
    }
    b.days_0_30 = b.days_0_30.round_dp(2);
    b.days_31_60 = b.days_31_60.round_dp(2);
    b.days_61_90 = b.days_61_90.round_dp(2);
    b.days_over_90 = b.days_over_90.round_dp(2);
    b
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementClass {
    Fast,
    Slow,
    NonMoving,
}

pub fn classify_movement(outward_qty_90d: Decimal, fast_threshold: Decimal) -> MovementClass {
    if outward_qty_90d <= Decimal::ZERO {
        MovementClass::NonMoving
    } else if outward_qty_90d >= fast_threshold {
        MovementClass::Fast
    } else {
        MovementClass::Slow
    }
}
