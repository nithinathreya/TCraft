use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutoLedgerCalcMode {
    PercentOnSubtotal,
    RoundOff,
    Fixed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoucherClassLine {
    pub ledger_id: String,
    pub calc_mode: AutoLedgerCalcMode,
    pub rate: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoucherClass {
    pub id: String,
    pub voucher_type: String,
    pub name: String,
    pub default_party_group: Option<String>,
    pub auto_ledgers: Vec<VoucherClassLine>,
}

/// Computes auto-filled ledger amounts (GST, freight, discount, round-off) from a voucher class.
pub fn compute_voucher_class_entries(
    class: &VoucherClass,
    subtotal: Decimal,
) -> Vec<(String, Decimal)> {
    let mut running_total = subtotal.round_dp(2);
    let mut out = Vec::with_capacity(class.auto_ledgers.len());
    for line in &class.auto_ledgers {
        let amt = match line.calc_mode {
            AutoLedgerCalcMode::PercentOnSubtotal => {
                (subtotal * line.rate / Decimal::from(100)).round_dp(2)
            }
            AutoLedgerCalcMode::Fixed => line.rate.round_dp(2),
            AutoLedgerCalcMode::RoundOff => {
                let rounded = running_total.round_dp(0);
                (rounded - running_total).round_dp(2)
            }
        };
        running_total += amt;
        out.push((line.ledger_id.clone(), amt));
    }
    out
}
