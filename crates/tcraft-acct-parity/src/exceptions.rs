use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExceptionKind {
    NegativeLedger,
    NegativeStock,
    OverdueBill,
    PostDatedVoucher,
    OptionalVoucher,
    CancelledVoucher,
    InvalidGstin,
    MissingHsn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExceptionReportRow {
    pub kind: ExceptionKind,
    pub entity_id: String,
    pub label: String,
    pub amount: Decimal,
}

pub fn detect_negative_stock(items: &[(String, String, Decimal, Decimal)]) -> Vec<ExceptionReportRow> {
    items
        .iter()
        .filter(|(_, _, qty, _)| *qty < Decimal::ZERO)
        .map(|(id, name, qty, val)| ExceptionReportRow {
            kind: ExceptionKind::NegativeStock,
            entity_id: id.clone(),
            label: format!("{name} (Qty {qty})"),
            amount: *val,
        })
        .collect()
}

pub fn detect_negative_ledgers(ledgers: &[(String, String, Decimal)]) -> Vec<ExceptionReportRow> {
    ledgers
        .iter()
        .filter(|(_, _, bal)| *bal < Decimal::ZERO)
        .map(|(id, name, bal)| ExceptionReportRow {
            kind: ExceptionKind::NegativeLedger,
            entity_id: id.clone(),
            label: format!("{name} (Bal {bal})"),
            amount: *bal,
        })
        .collect()
}

pub fn detect_invalid_gstin(parties: &[(String, String, String)]) -> Vec<ExceptionReportRow> {
    parties
        .iter()
        .filter(|(_, _, gstin)| {
            let g = gstin.trim();
            !g.is_empty() && (g.len() != 15 || !g.chars().all(|c| c.is_ascii_alphanumeric()))
        })
        .map(|(id, name, gstin)| ExceptionReportRow {
            kind: ExceptionKind::InvalidGstin,
            entity_id: id.clone(),
            label: format!("{name} ({gstin})"),
            amount: Decimal::ZERO,
        })
        .collect()
}
