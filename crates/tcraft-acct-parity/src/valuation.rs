use rust_decimal::Decimal;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockValuationMethod {
    Fifo,
    Lifo,
    WeightedAverage,
    LastPurchaseCost,
}

#[derive(Debug, Clone)]
pub struct StockLotMove {
    pub is_inward: bool,
    pub actual_qty: Decimal,
    pub billed_qty: Decimal,
    pub unit_rate: Decimal,
}

/// Computes closing stock quantity and valuation across FIFO, LIFO, Weighted Avg, and Last Purchase Cost.
pub fn compute_stock_valuation(
    method: StockValuationMethod,
    moves: &[StockLotMove],
) -> (Decimal, Decimal) {
    let mut lots: VecDeque<(Decimal, Decimal)> = VecDeque::new();
    let mut total_qty = Decimal::ZERO;
    let mut total_val = Decimal::ZERO;
    let mut last_purchase_rate = Decimal::ZERO;

    for m in moves {
        if m.is_inward {
            let line_value = (m.billed_qty * m.unit_rate).round_dp(2);
            let eff_rate = if m.actual_qty > Decimal::ZERO {
                (line_value / m.actual_qty).round_dp(4)
            } else {
                Decimal::ZERO
            };
            last_purchase_rate = eff_rate;
            lots.push_back((m.actual_qty, eff_rate));
            total_qty += m.actual_qty;
            total_val += line_value;
        } else {
            let mut rem = m.actual_qty;
            match method {
                StockValuationMethod::Fifo => {
                    while rem > Decimal::ZERO {
                        if let Some((q, r)) = lots.front_mut() {
                            let take = (*q).min(rem);
                            *q -= take;
                            rem -= take;
                            total_qty -= take;
                            total_val -= (take * *r).round_dp(2);
                            if *q == Decimal::ZERO {
                                lots.pop_front();
                            }
                        } else {
                            break;
                        }
                    }
                }
                StockValuationMethod::Lifo => {
                    while rem > Decimal::ZERO {
                        if let Some((q, r)) = lots.back_mut() {
                            let take = (*q).min(rem);
                            *q -= take;
                            rem -= take;
                            total_qty -= take;
                            total_val -= (take * *r).round_dp(2);
                            if *q == Decimal::ZERO {
                                lots.pop_back();
                            }
                        } else {
                            break;
                        }
                    }
                }
                StockValuationMethod::WeightedAverage => {
                    let avg = if total_qty > Decimal::ZERO {
                        total_val / total_qty
                    } else {
                        Decimal::ZERO
                    };
                    total_qty -= rem;
                    total_val -= (rem * avg).round_dp(2);
                }
                StockValuationMethod::LastPurchaseCost => {
                    total_qty -= rem;
                    total_val = (total_qty * last_purchase_rate).round_dp(2);
                }
            }
        }
    }
    (total_qty, total_val.round_dp(2))
}
