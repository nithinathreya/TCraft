use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JobWorkDirection {
    JobWorkOut,
    JobWorkIn,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobWorkOrder {
    pub id: String,
    pub direction: JobWorkDirection,
    pub order_no: String,
    pub target_qty: Decimal,
    pub issued_raw_qty: Decimal,
    pub consumed_raw_qty: Decimal,
    pub scrap_qty: Decimal,
    pub received_finished_qty: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Itc04PendingSummary {
    pub pending_raw_qty: Decimal,
    pub pending_finished_qty: Decimal,
}

pub fn compute_itc04_pending_summary(order: &JobWorkOrder) -> Itc04PendingSummary {
    let pending_raw = (order.issued_raw_qty - order.consumed_raw_qty - order.scrap_qty)
        .max(Decimal::ZERO)
        .round_dp(4);
    let pending_fg = (order.target_qty - order.received_finished_qty)
        .max(Decimal::ZERO)
        .round_dp(4);
    Itc04PendingSummary {
        pending_raw_qty: pending_raw,
        pending_finished_qty: pending_fg,
    }
}
