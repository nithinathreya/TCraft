use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForexAdjustmentLine {
    pub ledger_id: String,
    pub debit: Decimal,
    pub credit: Decimal,
}

/// Computes closing-rate unrealized forex gain/loss adjustment journal lines (sum(Dr) == sum(Cr)).
pub fn compute_forex_adjustment_journal(
    party_ledger_id: &str,
    forex_gain_loss_ledger_id: &str,
    foreign_amount: Decimal,
    booked_rate: Decimal,
    closing_rate: Decimal,
    is_receivable: bool,
) -> Option<[ForexAdjustmentLine; 2]> {
    let diff_inr = (foreign_amount * (closing_rate - booked_rate)).round_dp(2);
    if diff_inr == Decimal::ZERO {
        return None;
    }
    let abs = diff_inr.abs();
    let gain = if is_receivable {
        diff_inr > Decimal::ZERO
    } else {
        diff_inr < Decimal::ZERO
    };
    if gain {
        Some([
            ForexAdjustmentLine {
                ledger_id: party_ledger_id.to_string(),
                debit: abs,
                credit: Decimal::ZERO,
            },
            ForexAdjustmentLine {
                ledger_id: forex_gain_loss_ledger_id.to_string(),
                debit: Decimal::ZERO,
                credit: abs,
            },
        ])
    } else {
        Some([
            ForexAdjustmentLine {
                ledger_id: forex_gain_loss_ledger_id.to_string(),
                debit: abs,
                credit: Decimal::ZERO,
            },
            ForexAdjustmentLine {
                ledger_id: party_ledger_id.to_string(),
                debit: Decimal::ZERO,
                credit: abs,
            },
        ])
    }
}
