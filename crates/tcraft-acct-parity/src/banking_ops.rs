use crate::sanitize_csv_cell;
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentLimitDecision {
    Approved,
    ExceedsSingleLimit { amount: Decimal, limit: Decimal },
    ExceedsDailyLimit { projected_daily: Decimal, limit: Decimal },
}

/// Single & cumulative daily transaction limit guard for connected banking payments.
pub fn validate_bank_payment_limit(
    tx_amount: Decimal,
    today_disbursed: Decimal,
    single_limit: Decimal,
    daily_limit: Decimal,
) -> PaymentLimitDecision {
    if single_limit > Decimal::ZERO && tx_amount > single_limit {
        return PaymentLimitDecision::ExceedsSingleLimit {
            amount: tx_amount,
            limit: single_limit,
        };
    }
    let projected = today_disbursed + tx_amount;
    if daily_limit > Decimal::ZERO && projected > daily_limit {
        return PaymentLimitDecision::ExceedsDailyLimit {
            projected_daily: projected,
            limit: daily_limit,
        };
    }
    PaymentLimitDecision::Approved
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankBatchFormat {
    Hdfc,
    Icici,
    Sbi,
    Axis,
    GenericNeft,
}

impl BankBatchFormat {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Hdfc => "HDFC",
            Self::Icici => "ICICI",
            Self::Sbi => "SBI",
            Self::Axis => "AXIS",
            Self::GenericNeft => "GENERIC_NEFT",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BankPaymentRow {
    pub beneficiary_name: String,
    pub account_no: String,
    pub ifsc: String,
    pub amount: Decimal,
    pub narration: String,
}

pub fn format_bank_epayment_batch(fmt: BankBatchFormat, rows: &[BankPaymentRow]) -> String {
    let mut out = String::from("BankFormat,Beneficiary,AccountNo,IFSC,Amount,Narration\n");
    for r in rows {
        out.push_str(&format!(
            "{},{},{},{},{},{}\n",
            fmt.code(),
            sanitize_csv_cell(&r.beneficiary_name),
            sanitize_csv_cell(&r.account_no),
            sanitize_csv_cell(&r.ifsc),
            r.amount.round_dp(2),
            sanitize_csv_cell(&r.narration),
        ));
    }
    out
}

#[derive(Debug, Clone)]
pub struct PdcEntry {
    pub cheque_no: String,
    pub is_receipt: bool,
    pub amount: Decimal,
}

pub fn summarize_pdc(entries: &[PdcEntry]) -> (Decimal, Decimal) {
    let mut rx = Decimal::ZERO;
    let mut pay = Decimal::ZERO;
    for e in entries {
        if e.is_receipt {
            rx += e.amount;
        } else {
            pay += e.amount;
        }
    }
    (rx.round_dp(2), pay.round_dp(2))
}
