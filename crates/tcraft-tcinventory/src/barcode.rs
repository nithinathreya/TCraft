//! Internal JSON QR Barcode protocol parser.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TcBarcodePayload {
    Part(String),
    StockItem(String),
    StockLocation(String),
    Build(String),
    SalesOrder(String),
    PurchaseOrder(String),
    External(String),
}

/// Parses internal JSON QR payloads (`{"part": "..."}`, `{"stockitem": "..."}`, etc.)
/// or falls back to `TcBarcodePayload::External(raw)`.
pub fn parse_tcinventory_qr(raw: &str) -> TcBarcodePayload {
    let trimmed = raw.trim();
    if trimmed.starts_with('{') && trimmed.ends_with('}') {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
            if let Some(id) = val.get("part").and_then(|v| v.as_str()) {
                return TcBarcodePayload::Part(id.to_string());
            }
            if let Some(id) = val.get("stockitem").and_then(|v| v.as_str()) {
                return TcBarcodePayload::StockItem(id.to_string());
            }
            if let Some(id) = val.get("stocklocation").and_then(|v| v.as_str()) {
                return TcBarcodePayload::StockLocation(id.to_string());
            }
            if let Some(id) = val.get("build").and_then(|v| v.as_str()) {
                return TcBarcodePayload::Build(id.to_string());
            }
            if let Some(id) = val.get("salesorder").and_then(|v| v.as_str()) {
                return TcBarcodePayload::SalesOrder(id.to_string());
            }
            if let Some(id) = val.get("purchaseorder").and_then(|v| v.as_str()) {
                return TcBarcodePayload::PurchaseOrder(id.to_string());
            }
        }
    }
    TcBarcodePayload::External(trimmed.to_string())
}
