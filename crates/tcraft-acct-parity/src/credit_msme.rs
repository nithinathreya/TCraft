use chrono::NaiveDate;
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreditCheckResult {
    Allowed,
    Warning {
        projected_balance: Decimal,
        limit: Decimal,
    },
    Blocked {
        projected_balance: Decimal,
        limit: Decimal,
    },
}

pub fn check_party_credit_limit(
    current_receivable: Decimal,
    new_invoice_amount: Decimal,
    credit_limit: Decimal,
    hard_block: bool,
) -> CreditCheckResult {
    if credit_limit <= Decimal::ZERO {
        return CreditCheckResult::Allowed;
    }
    let projected = current_receivable + new_invoice_amount;
    if projected > credit_limit {
        if hard_block {
            CreditCheckResult::Blocked {
                projected_balance: projected,
                limit: credit_limit,
            }
        } else {
            CreditCheckResult::Warning {
                projected_balance: projected,
                limit: credit_limit,
            }
        }
    } else {
        CreditCheckResult::Allowed
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msme43bhStatus {
    NotApplicable,
    WithinDueDate {
        due_date: NaiveDate,
        days_left: i64,
    },
    DisallowedOverdue {
        due_date: NaiveDate,
        overdue_days: i64,
    },
}

/// Evaluates Income Tax Act Sec 43B(h) for Micro/Small enterprises (15 days default, 45 days with agreement).
pub fn evaluate_msme_43bh(
    msme_type: &str,
    has_written_agreement: bool,
    bill_acceptance_date: NaiveDate,
    as_of_date: NaiveDate,
    unpaid_amount: Decimal,
) -> Msme43bhStatus {
    if unpaid_amount <= Decimal::ZERO || !matches!(msme_type, "Micro" | "Small") {
        return Msme43bhStatus::NotApplicable;
    }
    let max_days = if has_written_agreement { 45 } else { 15 };
    let due_date = bill_acceptance_date + chrono::Duration::days(max_days);
    let diff = (due_date - as_of_date).num_days();
    if diff >= 0 {
        Msme43bhStatus::WithinDueDate {
            due_date,
            days_left: diff,
        }
    } else {
        Msme43bhStatus::DisallowedOverdue {
            due_date,
            overdue_days: -diff,
        }
    }
}
