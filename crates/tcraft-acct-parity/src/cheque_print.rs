use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChequePrintConfig {
    pub preset_name: String,
    pub width_mm: u16,
    pub height_mm: u16,
    pub date_xy_mm: (u16, u16),
    pub payee_xy_mm: (u16, u16),
    pub words_xy_mm: (u16, u16),
    pub amount_xy_mm: (u16, u16),
    pub ac_payee_crossing: bool,
}

pub fn cts2010_preset(bank: &str) -> ChequePrintConfig {
    let name = match bank.trim().to_uppercase().as_str() {
        "HDFC" => "HDFC CTS-2010",
        "ICICI" => "ICICI CTS-2010",
        "SBI" => "SBI CTS-2010",
        "AXIS" => "Axis CTS-2010",
        "KOTAK" => "Kotak CTS-2010",
        _ => "Standard CTS-2010",
    };
    ChequePrintConfig {
        preset_name: name.to_string(),
        width_mm: 203,
        height_mm: 92,
        date_xy_mm: (155, 10),
        payee_xy_mm: (22, 24),
        words_xy_mm: (22, 34),
        amount_xy_mm: (152, 36),
        ac_payee_crossing: true,
    }
}

pub fn project_pdc_bank_balance(
    current_balance: Decimal,
    pdc_received: Decimal,
    pdc_issued: Decimal,
) -> Decimal {
    (current_balance + pdc_received - pdc_issued).round_dp(2)
}
