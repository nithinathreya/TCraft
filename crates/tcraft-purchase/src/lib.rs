//! Procurement, Vendor Pricelists, RFQs, Purchase Agreements, 3-Way Matching & Vendor Analytics.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
pub use tcraft_core::*;

// ---------------------------------------------------------------------------
// 1. Vendor Pricelists
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorPricelist {
    pub id: String,
    pub vendor_partner_id: String,
    pub vendor_name: String,
    pub product_id: String,
    pub vendor_sku: String,
    pub min_qty: Decimal,
    pub price: Decimal,
    pub currency: String,
    pub valid_from: Option<String>,
    pub valid_to: Option<String>,
    pub lead_time_days: i32,
}

pub fn lookup_vendor_price<'a>(
    pricelists: &'a [VendorPricelist],
    vendor_id: &str,
    product_id: &str,
    qty: Decimal,
    date: &str,
) -> Option<&'a VendorPricelist> {
    pricelists
        .iter()
        .filter(|p| {
            p.vendor_partner_id == vendor_id
                && p.product_id == product_id
                && qty >= p.min_qty
                && p.valid_from.as_deref().map(|d| date >= d).unwrap_or(true)
                && p.valid_to.as_deref().map(|d| date <= d).unwrap_or(true)
        })
        .min_by_key(|p| p.price)
}

// ---------------------------------------------------------------------------
// 2. RFQ -> Purchase Order Lifecycle
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PoState {
    Rfq,
    Sent,
    ToApprove,
    PurchaseOrder,
    Done,
    Cancelled,
}

impl PoState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Rfq => "RFQ",
            Self::Sent => "RFQ Sent",
            Self::ToApprove => "To Approve",
            Self::PurchaseOrder => "Purchase Order",
            Self::Done => "Done",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrderLine {
    pub id: String,
    pub product_id: String,
    pub product_name: String,
    pub qty_ordered: Decimal,
    pub qty_received: Decimal,
    pub qty_billed: Decimal,
    pub unit_price: Decimal,
    pub tax_rate_pct: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrder {
    pub id: String,
    pub number: String,
    pub state: PoState,
    pub vendor_id: String,
    pub vendor_name: String,
    pub date_order: String,
    pub expected_date: String,
    pub lines: Vec<PurchaseOrderLine>,
    pub delivery_picking_ids: Vec<String>,
    pub vendor_bill_ids: Vec<String>,
    pub dropship_customer_addr: Option<String>,
    pub agreement_id: Option<String>,
    pub match_override_by: Option<String>,
}

pub fn po_subtotal(po: &PurchaseOrder) -> Decimal {
    po.lines
        .iter()
        .map(|l| (l.qty_ordered * l.unit_price).round_dp(2))
        .sum()
}

pub fn po_total_with_tax(po: &PurchaseOrder) -> Decimal {
    let hundred = Decimal::from(100);
    po.lines
        .iter()
        .map(|l| {
            let sub = l.qty_ordered * l.unit_price;
            (sub * (hundred + l.tax_rate_pct) / hundred).round_dp(2)
        })
        .sum()
}

// ---------------------------------------------------------------------------
// 3. Purchase Agreements (Blanket Orders & Call for Tenders)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgreementKind {
    BlanketOrder,
    CallForTender,
}

impl AgreementKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::BlanketOrder => "Blanket Order",
            Self::CallForTender => "Call for Tender",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenderQuoteLine {
    pub vendor_id: String,
    pub vendor_name: String,
    pub product_id: String,
    pub product_name: String,
    pub unit_price: Decimal,
    pub lead_time_days: i32,
    pub chosen: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseAgreement {
    pub id: String,
    pub number: String,
    pub kind: AgreementKind,
    pub title: String,
    pub valid_until: String,
    pub state: String,
    pub lines: Vec<TenderQuoteLine>,
}

/// Marks the lowest-priced vendor quote per product in a `CallForTender`.
pub fn choose_lowest_tender_lines(agreement: &mut PurchaseAgreement) {
    let mut best_by_prod: HashMap<String, Decimal> = HashMap::new();
    for l in &agreement.lines {
        best_by_prod
            .entry(l.product_id.clone())
            .and_modify(|p| {
                if l.unit_price < *p {
                    *p = l.unit_price;
                }
            })
            .or_insert(l.unit_price);
    }
    let mut picked_prod = HashMap::new();
    for l in &mut agreement.lines {
        let is_best = best_by_prod.get(&l.product_id) == Some(&l.unit_price)
            && !picked_prod.contains_key(&l.product_id);
        l.chosen = is_best;
        if is_best {
            picked_prod.insert(l.product_id.clone(), true);
        }
    }
}

// ---------------------------------------------------------------------------
// 4. 3-Way Matching & Vendor Analytics
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchStatus {
    Matched,
    OverBilled,
    OverReceived,
    PendingReceipt,
}

impl MatchStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Matched => "Matched",
            Self::OverBilled => "Over-Billed",
            Self::OverReceived => "Over-Received",
            Self::PendingReceipt => "Pending Receipt",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreeWayMatchRow {
    pub po_id: String,
    pub po_number: String,
    pub vendor_name: String,
    pub product_name: String,
    pub ordered_qty: Decimal,
    pub received_qty: Decimal,
    pub billed_qty: Decimal,
    pub status: MatchStatus,
    pub override_approved_by: Option<String>,
}

pub fn line_match_status(line: &PurchaseOrderLine) -> MatchStatus {
    if line.qty_billed > line.qty_received {
        MatchStatus::OverBilled
    } else if line.qty_received > line.qty_ordered {
        MatchStatus::OverReceived
    } else if line.qty_received < line.qty_ordered {
        MatchStatus::PendingReceipt
    } else {
        MatchStatus::Matched
    }
}

pub fn compute_three_way_match(pos: &[PurchaseOrder]) -> Vec<ThreeWayMatchRow> {
    let mut rows = Vec::new();
    for po in pos {
        if matches!(po.state, PoState::Cancelled | PoState::Rfq) {
            continue;
        }
        for line in &po.lines {
            rows.push(ThreeWayMatchRow {
                po_id: po.id.clone(),
                po_number: po.number.clone(),
                vendor_name: po.vendor_name.clone(),
                product_name: line.product_name.clone(),
                ordered_qty: line.qty_ordered,
                received_qty: line.qty_received,
                billed_qty: line.qty_billed,
                status: line_match_status(line),
                override_approved_by: po.match_override_by.clone(),
            });
        }
    }
    rows
}

pub fn can_approve_vendor_bill_payment(po: &PurchaseOrder) -> Result<(), String> {
    if po.match_override_by.is_some() {
        return Ok(());
    }
    for l in &po.lines {
        let st = line_match_status(l);
        if st != MatchStatus::Matched {
            return Err(format!(
                "3-Way Match blocked on {} ({}): {:?}",
                po.number, l.product_name, st
            ));
        }
    }
    Ok(())
}

/// Approve a 3-Way Match override with role guard (`Admin` or `Accountant`) and mandatory audit reason.
pub fn approve_three_way_match_override(
    po: &mut PurchaseOrder,
    role: &str,
    actor: &str,
    reason: &str,
) -> Result<String, String> {
    if !role.eq_ignore_ascii_case("Admin") && !role.eq_ignore_ascii_case("Accountant") {
        return Err(format!("Role '{}' cannot override 3-Way Match", role));
    }
    if reason.trim().is_empty() {
        return Err("Audit reason is required for 3-Way Match override".into());
    }
    po.match_override_by = Some(format!("{} ({})", actor, reason.trim()));
    Ok(format!(
        "3-Way Match override approved on {} by {}: {}",
        po.number,
        actor,
        reason.trim()
    ))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorPerformanceMetric {
    pub vendor_name: String,
    pub total_orders: usize,
    pub on_time_pct: Decimal,
    pub avg_price_variance_pct: Decimal,
}

pub fn compute_vendor_analytics(
    pos: &[PurchaseOrder],
    pricelists: &[VendorPricelist],
) -> Vec<VendorPerformanceMetric> {
    let mut by_vendor: HashMap<String, Vec<&PurchaseOrder>> = HashMap::new();
    for po in pos {
        by_vendor.entry(po.vendor_name.clone()).or_default().push(po);
    }
    let mut out = Vec::new();
    for (vname, list) in by_vendor {
        let total = list.len();
        let on_time = list
            .iter()
            .filter(|po| matches!(po.state, PoState::Done | PoState::PurchaseOrder))
            .count();
        let on_time_pct = if total > 0 {
            (Decimal::from(on_time as i64) * Decimal::from(100) / Decimal::from(total as i64)).round_dp(1)
        } else {
            Decimal::ZERO
        };

        let mut var_sum = Decimal::ZERO;
        let mut var_cnt = 0i64;
        for po in &list {
            for l in &po.lines {
                if let Some(pl) = pricelists
                    .iter()
                    .find(|p| p.vendor_partner_id == po.vendor_id && p.product_id == l.product_id)
                {
                    if pl.price > Decimal::ZERO {
                        var_sum += ((l.unit_price - pl.price) / pl.price) * Decimal::from(100);
                        var_cnt += 1;
                    }
                }
            }
        }
        let avg_var = if var_cnt > 0 {
            (var_sum / Decimal::from(var_cnt)).round_dp(2)
        } else {
            Decimal::ZERO
        };
        out.push(VendorPerformanceMetric {
            vendor_name: vname,
            total_orders: total,
            on_time_pct,
            avg_price_variance_pct: avg_var,
        });
    }
    out.sort_by(|a, b| a.vendor_name.cmp(&b.vendor_name));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_three_way_match_and_tender_selection() {
        let mut po = PurchaseOrder {
            id: "po1".into(),
            number: "PO/001".into(),
            state: PoState::PurchaseOrder,
            vendor_id: "v1".into(),
            vendor_name: "Tata Steel".into(),
            date_order: "2026-12-10".into(),
            expected_date: "2026-12-15".into(),
            lines: vec![PurchaseOrderLine {
                id: "pol1".into(),
                product_id: "p1".into(),
                product_name: "Steel Sheet".into(),
                qty_ordered: Decimal::from(10),
                qty_received: Decimal::from(8),
                qty_billed: Decimal::from(10),
                unit_price: Decimal::from(4500),
                tax_rate_pct: Decimal::from(18),
            }],
            delivery_picking_ids: Vec::new(),
            vendor_bill_ids: Vec::new(),
            dropship_customer_addr: None,
            agreement_id: None,
            match_override_by: None,
        };
        let rows = compute_three_way_match(&[po.clone()]);
        assert_eq!(rows[0].status, MatchStatus::OverBilled);
        assert!(can_approve_vendor_bill_payment(&po).is_err());

        po.match_override_by = Some("Admin".into());
        assert!(can_approve_vendor_bill_payment(&po).is_ok());

        let mut ag = PurchaseAgreement {
            id: "ag1".into(),
            number: "PA/001".into(),
            kind: AgreementKind::CallForTender,
            title: "Q1 Steel Tender".into(),
            valid_until: "2027-01-31".into(),
            state: "Open".into(),
            lines: vec![
                TenderQuoteLine {
                    vendor_id: "v1".into(),
                    vendor_name: "Vendor A".into(),
                    product_id: "p1".into(),
                    product_name: "Steel Sheet".into(),
                    unit_price: Decimal::from(4600),
                    lead_time_days: 5,
                    chosen: false,
                },
                TenderQuoteLine {
                    vendor_id: "v2".into(),
                    vendor_name: "Vendor B".into(),
                    product_id: "p1".into(),
                    product_name: "Steel Sheet".into(),
                    unit_price: Decimal::from(4400),
                    lead_time_days: 4,
                    chosen: false,
                },
            ],
        };
        choose_lowest_tender_lines(&mut ag);
        assert!(!ag.lines[0].chosen);
        assert!(ag.lines[1].chosen);

        let mut blocked_po = PurchaseOrder {
            id: "po_blk".into(),
            number: "PO/009".into(),
            state: PoState::PurchaseOrder,
            vendor_id: "v1".into(),
            vendor_name: "Vendor A".into(),
            date_order: "2026-12-01".into(),
            expected_date: "2026-12-05".into(),
            delivery_picking_ids: vec![],
            vendor_bill_ids: vec![],
            dropship_customer_addr: None,
            agreement_id: None,
            match_override_by: None,
            lines: vec![PurchaseOrderLine {
                id: "l1".into(),
                product_id: "p1".into(),
                product_name: "Steel".into(),
                qty_ordered: Decimal::from(10),
                qty_received: Decimal::from(8),
                qty_billed: Decimal::from(10),
                unit_price: Decimal::from(100),
                tax_rate_pct: Decimal::from(18),
            }],
        };
        assert!(can_approve_vendor_bill_payment(&blocked_po).is_err());
        assert!(approve_three_way_match_override(&mut blocked_po, "Viewer", "bob", "ok").is_err());
        let audit = approve_three_way_match_override(
            &mut blocked_po,
            "Accountant",
            "alice",
            "Shortage credit note pending",
        )
        .unwrap();
        assert!(audit.contains("Shortage credit note pending"));
        assert!(can_approve_vendor_bill_payment(&blocked_po).is_ok());
    }
}
