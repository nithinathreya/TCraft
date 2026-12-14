//! Sales Quotations, Pricelists, Promotions, Loyalty, Subscriptions & Rentals.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
pub use tcraft_core::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SalesOrderState {
    Draft,
    Sent,
    Confirmed,
    Done,
    Cancelled,
}

impl SalesOrderState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Draft => "Quotation",
            Self::Sent => "Quotation Sent",
            Self::Confirmed => "Sales Order",
            Self::Done => "Locked",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvoicingPolicy {
    Ordered,
    Delivered,
    Milestone,
    Timesheet,
}

impl InvoicingPolicy {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Ordered => "Ordered Quantities",
            Self::Delivered => "Delivered Quantities",
            Self::Milestone => "Milestones",
            Self::Timesheet => "Timesheets",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PricelistComputeMode {
    FixedPrice,
    PercentDiscount,
    CostPlusMargin,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricelistRule {
    pub id: String,
    pub pricelist_id: String,
    pub name: String,
    pub product_id: Option<String>,
    pub category: Option<String>,
    pub min_qty: Decimal,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub mode: PricelistComputeMode,
    pub value: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pricelist {
    pub id: String,
    pub name: String,
    pub currency: String,
    pub active: bool,
    pub rules: Vec<PricelistRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceCalculationResult {
    pub unit_price: Decimal,
    pub matched_rule_name: Option<String>,
}

pub fn resolve_pricelist_price(
    pricelist: &Pricelist,
    product_id: &str,
    category: &str,
    base_price: Decimal,
    cost: Decimal,
    qty: Decimal,
    date: &str,
) -> PriceCalculationResult {
    let hundred = Decimal::from(100);
    let mut best_rule: Option<&PricelistRule> = None;

    for rule in &pricelist.rules {
        if qty < rule.min_qty {
            continue;
        }
        if let Some(vf) = &rule.valid_from {
            if date < vf.as_str() {
                continue;
            }
        }
        if let Some(vt) = &rule.valid_to {
            if date > vt.as_str() {
                continue;
            }
        }
        let prod_ok = rule.product_id.as_deref().map(|p| p == product_id).unwrap_or(true);
        let cat_ok = rule.category.as_deref().map(|c| c == category).unwrap_or(true);
        if !prod_ok || !cat_ok {
            continue;
        }
        // Prefer product-specific rule over category/global rule
        if best_rule.is_none() || rule.product_id.is_some() {
            best_rule = Some(rule);
            if rule.product_id.is_some() {
                break;
            }
        }
    }

    if let Some(r) = best_rule {
        let price = match r.mode {
            PricelistComputeMode::FixedPrice => r.value,
            PricelistComputeMode::PercentDiscount => {
                (base_price * (hundred - r.value) / hundred).round_dp(2)
            }
            PricelistComputeMode::CostPlusMargin => {
                (cost * (hundred + r.value) / hundred).round_dp(2)
            }
        };
        PriceCalculationResult {
            unit_price: price.max(Decimal::ZERO),
            matched_rule_name: Some(r.name.clone()),
        }
    } else {
        PriceCalculationResult {
            unit_price: base_price,
            matched_rule_name: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrderLine {
    pub id: String,
    pub product_id: String,
    pub product_name: String,
    pub qty_ordered: Decimal,
    pub qty_delivered: Decimal,
    pub qty_invoiced: Decimal,
    pub unit_price: Decimal,
    pub cost_price: Decimal,
    pub discount_pct: Decimal,
    pub tax_rate_pct: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotationTemplate {
    pub id: String,
    pub name: String,
    pub validity_days: i32,
    pub default_lines: Vec<SalesOrderLine>,
    pub optional_lines: Vec<SalesOrderLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesOrder {
    pub id: String,
    pub number: String,
    pub state: SalesOrderState,
    pub partner_id: Option<String>,
    pub partner_name: String,
    pub pricelist_id: String,
    pub invoicing_policy: InvoicingPolicy,
    pub validity_date: String,
    pub date_order: String,
    pub lines: Vec<SalesOrderLine>,
    pub optional_lines: Vec<SalesOrderLine>,
    pub margin_amount: Decimal,
    pub margin_pct: Decimal,
    pub down_payment_pct: Decimal,
    pub down_payment_amount: Decimal,
    pub portal_token: String,
    pub portal_signed_by: Option<String>,
    pub portal_signed_at: Option<String>,
    pub delivery_picking_ids: Vec<String>,
    pub invoice_voucher_ids: Vec<String>,
    pub applied_coupon: Option<String>,
}

pub fn sales_order_subtotal(order: &SalesOrder) -> Decimal {
    let hundred = Decimal::from(100);
    order
        .lines
        .iter()
        .map(|l| (l.qty_ordered * l.unit_price * (hundred - l.discount_pct) / hundred).round_dp(2))
        .sum()
}

pub fn recompute_sales_order_margins(order: &mut SalesOrder) {
    let rev = sales_order_subtotal(order);
    let cost: Decimal = order.lines.iter().map(|l| l.qty_ordered * l.cost_price).sum();
    order.margin_amount = (rev - cost).round_dp(2);
    order.margin_pct = if rev > Decimal::ZERO {
        ((order.margin_amount / rev) * Decimal::from(100)).round_dp(2)
    } else {
        Decimal::ZERO
    };
}

pub fn compute_down_payment(order: &SalesOrder, pct: Decimal, fixed: Option<Decimal>) -> Decimal {
    if let Some(f) = fixed {
        return f.max(Decimal::ZERO).round_dp(2);
    }
    let rev = sales_order_subtotal(order);
    (rev * pct / Decimal::from(100)).round_dp(2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LoyaltyKind {
    Coupon,
    Discount,
    GiftCard,
    EWallet,
    Points,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoyaltyRule {
    pub id: String,
    pub min_qty: Decimal,
    pub min_amount: Decimal,
    pub promo_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoyaltyReward {
    pub id: String,
    pub description: String,
    pub discount_pct: Decimal,
    pub discount_fixed: Decimal,
    pub points_cost: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoyaltyProgram {
    pub id: String,
    pub name: String,
    pub kind: LoyaltyKind,
    pub active: bool,
    pub rules: Vec<LoyaltyRule>,
    pub rewards: Vec<LoyaltyReward>,
    pub points_balance: Decimal,
}

pub fn apply_loyalty_code(
    order: &mut SalesOrder,
    programs: &[LoyaltyProgram],
    code: &str,
) -> Result<Decimal, String> {
    let trimmed = code.trim();
    let subtotal = sales_order_subtotal(order);
    let total_qty: Decimal = order.lines.iter().map(|l| l.qty_ordered).sum();

    for prog in programs.iter().filter(|p| p.active) {
        let rule_matches = prog.rules.iter().any(|r| {
            total_qty >= r.min_qty
                && subtotal >= r.min_amount
                && r.promo_code
                    .as_deref()
                    .map(|c| c.eq_ignore_ascii_case(trimmed))
                    .unwrap_or(false)
        });
        if rule_matches {
            if let Some(reward) = prog.rewards.first() {
                let disc = if reward.discount_pct > Decimal::ZERO {
                    (subtotal * reward.discount_pct / Decimal::from(100)).round_dp(2)
                } else {
                    reward.discount_fixed.min(subtotal)
                };
                if let Some(first_line) = order.lines.first_mut() {
                    if reward.discount_pct > Decimal::ZERO {
                        first_line.discount_pct = reward.discount_pct;
                    }
                }
                order.applied_coupon = Some(trimmed.to_uppercase());
                recompute_sales_order_margins(order);
                return Ok(disc);
            }
        }
    }
    Err(format!("Promo code '{}' is invalid or order does not meet minimum", trimmed))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionPlan {
    pub id: String,
    pub name: String,
    pub partner_name: String,
    pub interval_months: u32,
    pub mrr: Decimal,
    pub arr: Decimal,
    pub next_invoice_date: String,
    pub state: String,
    pub proration_enabled: bool,
}

pub fn compute_prorated_amount(mrr: Decimal, active_days: u32, total_days_in_month: u32) -> Decimal {
    if total_days_in_month == 0 {
        return Decimal::ZERO;
    }
    (mrr * Decimal::from(active_days) / Decimal::from(total_days_in_month)).round_dp(2)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RentalOrder {
    pub id: String,
    pub number: String,
    pub partner_name: String,
    pub product_name: String,
    pub pickup_date: String,
    pub return_date: String,
    pub daily_rate: Decimal,
    pub late_fee_per_day: Decimal,
    pub state: String,
}

pub fn compute_rental_total(order: &RentalOrder, rental_days: u32, late_days: u32) -> Decimal {
    (order.daily_rate * Decimal::from(rental_days) + order.late_fee_per_day * Decimal::from(late_days))
        .round_dp(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pricelist_margin_and_loyalty() {
        let pl = Pricelist {
            id: "pl_1".into(),
            name: "Wholesale INR".into(),
            currency: "INR".into(),
            active: true,
            rules: vec![PricelistRule {
                id: "r1".into(),
                pricelist_id: "pl_1".into(),
                name: "Bulk 10+ 15% Off".into(),
                product_id: Some("p1".into()),
                category: None,
                min_qty: Decimal::from(10),
                valid_from: Some("2026-01-01".into()),
                valid_to: Some("2027-12-31".into()),
                mode: PricelistComputeMode::PercentDiscount,
                value: Decimal::from(15),
            }],
        };
        let res = resolve_pricelist_price(
            &pl,
            "p1",
            "Goods",
            Decimal::from(1000),
            Decimal::from(700),
            Decimal::from(12),
            "2026-12-12",
        );
        assert_eq!(res.unit_price, Decimal::from(850));

        let mut so = SalesOrder {
            id: "so1".into(),
            number: "SO/001".into(),
            state: SalesOrderState::Draft,
            partner_id: None,
            partner_name: "Customer A".into(),
            pricelist_id: "pl_1".into(),
            invoicing_policy: InvoicingPolicy::Ordered,
            validity_date: "2026-12-31".into(),
            date_order: "2026-12-12".into(),
            lines: vec![SalesOrderLine {
                id: "sol1".into(),
                product_id: "p1".into(),
                product_name: "Widget".into(),
                qty_ordered: Decimal::from(10),
                qty_delivered: Decimal::ZERO,
                qty_invoiced: Decimal::ZERO,
                unit_price: Decimal::from(850),
                cost_price: Decimal::from(700),
                discount_pct: Decimal::ZERO,
                tax_rate_pct: Decimal::from(18),
            }],
            optional_lines: Vec::new(),
            margin_amount: Decimal::ZERO,
            margin_pct: Decimal::ZERO,
            down_payment_pct: Decimal::ZERO,
            down_payment_amount: Decimal::ZERO,
            portal_token: "tok_1".into(),
            portal_signed_by: None,
            portal_signed_at: None,
            delivery_picking_ids: Vec::new(),
            invoice_voucher_ids: Vec::new(),
            applied_coupon: None,
        };
        recompute_sales_order_margins(&mut so);
        assert_eq!(so.margin_amount, Decimal::from(1500));

        let progs = vec![LoyaltyProgram {
            id: "lp1".into(),
            name: "Festival 10%".into(),
            kind: LoyaltyKind::Coupon,
            active: true,
            rules: vec![LoyaltyRule {
                id: "lr1".into(),
                min_qty: Decimal::ONE,
                min_amount: Decimal::from(1000),
                promo_code: Some("FEST10".into()),
            }],
            rewards: vec![LoyaltyReward {
                id: "rw1".into(),
                description: "10% off".into(),
                discount_pct: Decimal::from(10),
                discount_fixed: Decimal::ZERO,
                points_cost: Decimal::ZERO,
            }],
            points_balance: Decimal::ZERO,
        }];
        let disc = apply_loyalty_code(&mut so, &progs, "FEST10").unwrap();
        assert_eq!(disc, Decimal::from(850));
        assert_eq!(compute_prorated_amount(Decimal::from(3000), 15, 30), Decimal::from(1500));
    }
}
