//! Supplier Pricing, Purchase Orders (Partial Receive), Sales Orders (Multi-Shipment),
//! Return Orders (RMA), and Transfer Orders.

use crate::stock::{move_stock, take_stock, StockHistoryCode, StockHistoryEntry, StockInstance, StockStatus};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// 1. Supplier Parts & Tiered Price Breaks
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SupplierPriceBreak {
    pub quantity_min: Decimal,
    pub unit_price: Decimal,
    pub currency: String,
}

impl Default for SupplierPriceBreak {
    fn default() -> Self {
        Self {
            quantity_min: Decimal::ONE,
            unit_price: Decimal::ZERO,
            currency: "INR".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SupplierPart {
    pub id: String,
    pub part_id: String,
    pub supplier_ledger_id: String,
    pub supplier_name: String,
    pub sku: String,
    pub mpn: String,
    pub pack_quantity: Decimal,
    pub price_breaks: Vec<SupplierPriceBreak>,
}

impl Default for SupplierPart {
    fn default() -> Self {
        Self {
            id: String::new(),
            part_id: String::new(),
            supplier_ledger_id: String::new(),
            supplier_name: String::new(),
            sku: String::new(),
            mpn: String::new(),
            pack_quantity: Decimal::ONE,
            price_breaks: Vec::new(),
        }
    }
}

/// Selects highest `quantity_min <= order_qty` tier and divides by `pack_quantity`.
pub fn resolve_supplier_unit_price(sp: &SupplierPart, order_qty: Decimal) -> Option<Decimal> {
    let tier = sp
        .price_breaks
        .iter()
        .filter(|pb| pb.quantity_min <= order_qty)
        .max_by(|a, b| a.quantity_min.cmp(&b.quantity_min))?;
    let pack = if sp.pack_quantity <= Decimal::ZERO {
        Decimal::ONE
    } else {
        sp.pack_quantity
    };
    Some((tier.unit_price / pack).round_dp(4))
}

// ---------------------------------------------------------------------------
// 2. Purchase Orders
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum PoStatus {
    Pending = 10,
    Placed = 20,
    OnHold = 25,
    Complete = 30,
    Cancelled = 40,
    Lost = 50,
    Returned = 60,
}

impl Default for PoStatus {
    fn default() -> Self {
        Self::Pending
    }
}

impl PoStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Placed => "Placed",
            Self::OnHold => "On Hold",
            Self::Complete => "Complete",
            Self::Cancelled => "Cancelled",
            Self::Lost => "Lost",
            Self::Returned => "Returned",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PurchaseOrderLine {
    pub id: String,
    pub part_id: String,
    pub supplier_part_id: Option<String>,
    pub quantity: Decimal,
    pub received_qty: Decimal,
    pub unit_price: Decimal,
    pub destination_location_id: String,
}

impl Default for PurchaseOrderLine {
    fn default() -> Self {
        Self {
            id: String::new(),
            part_id: String::new(),
            supplier_part_id: None,
            quantity: Decimal::ONE,
            received_qty: Decimal::ZERO,
            unit_price: Decimal::ZERO,
            destination_location_id: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PurchaseOrder {
    pub id: String,
    pub reference: String,
    pub supplier_ledger_id: String,
    pub supplier_name: String,
    pub status: PoStatus,
    pub order_date: String,
    pub target_date: String,
    pub lines: Vec<PurchaseOrderLine>,
}

impl Default for PurchaseOrder {
    fn default() -> Self {
        Self {
            id: String::new(),
            reference: String::new(),
            supplier_ledger_id: String::new(),
            supplier_name: String::new(),
            status: PoStatus::Pending,
            order_date: String::new(),
            target_date: String::new(),
            lines: Vec::new(),
        }
    }
}

/// Partially or fully receives a PO line, minting a new `StockInstance` and logging history.
pub fn receive_po_line(
    po: &mut PurchaseOrder,
    line_id: &str,
    qty: Decimal,
    destination_location_id: &str,
    batch: String,
    expiry_date: Option<String>,
    new_instance_id: String,
    instances: &mut Vec<StockInstance>,
    history: &mut Vec<StockHistoryEntry>,
    user: &str,
    ts: &str,
) -> Result<String, String> {
    if qty <= Decimal::ZERO {
        return Err("Receive quantity must be greater than zero.".to_string());
    }
    let line = po
        .lines
        .iter_mut()
        .find(|l| l.id == line_id)
        .ok_or_else(|| format!("PO line '{}' not found.", line_id))?;
    let remaining = line.quantity - line.received_qty;
    if qty > remaining {
        return Err(format!(
            "Cannot receive {} units; only {} remaining on PO line.",
            qty, remaining
        ));
    }

    line.received_qty += qty;
    let inst = StockInstance {
        id: new_instance_id.clone(),
        part_id: line.part_id.clone(),
        location_id: destination_location_id.to_string(),
        serial: None,
        batch,
        quantity: qty,
        status: StockStatus::Ok,
        unit_purchase_price: line.unit_price,
        expiry_date,
        stocktake_date: None,
        created_at: ts.to_string(),
        belongs_to_instance_id: None,
        sales_order_id: None,
        purchase_order_id: Some(po.id.clone()),
        notes: format!("Received from PO {}", po.reference),
        test_results: Vec::new(),
    };
    instances.push(inst);
    history.push(StockHistoryEntry {
        id: format!("sh_po_{}_{}", history.len() + 1, chrono::Utc::now().timestamp_millis()),
        instance_id: new_instance_id.clone(),
        code: StockHistoryCode::StockAdd,
        delta_qty: qty,
        new_qty: qty,
        notes: format!("Received from PO {} into {}", po.reference, destination_location_id),
        user: user.to_string(),
        timestamp_utc: ts.to_string(),
    });

    if po.lines.iter().all(|l| l.received_qty >= l.quantity) {
        po.status = PoStatus::Complete;
    } else if po.status == PoStatus::Pending {
        po.status = PoStatus::Placed;
    }
    Ok(new_instance_id)
}

// ---------------------------------------------------------------------------
// 3. Sales Orders, Allocations & Multi-Shipments
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum SoStatus {
    Pending = 10,
    InProgress = 15,
    Shipped = 20,
    Complete = 30,
    OnHold = 35,
    Cancelled = 40,
    Lost = 50,
    Returned = 60,
}

impl Default for SoStatus {
    fn default() -> Self {
        Self::Pending
    }
}

impl SoStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::InProgress => "In Progress",
            Self::Shipped => "Shipped",
            Self::Complete => "Complete",
            Self::OnHold => "On Hold",
            Self::Cancelled => "Cancelled",
            Self::Lost => "Lost",
            Self::Returned => "Returned",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SalesOrderLine {
    pub id: String,
    pub part_id: String,
    pub quantity: Decimal,
    pub shipped_qty: Decimal,
    pub unit_price: Decimal,
}

impl Default for SalesOrderLine {
    fn default() -> Self {
        Self {
            id: String::new(),
            part_id: String::new(),
            quantity: Decimal::ONE,
            shipped_qty: Decimal::ZERO,
            unit_price: Decimal::ZERO,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SalesOrderAllocation {
    pub id: String,
    pub line_id: String,
    pub shipment_id: String,
    pub stock_instance_id: String,
    pub quantity: Decimal,
}

impl Default for SalesOrderAllocation {
    fn default() -> Self {
        Self {
            id: String::new(),
            line_id: String::new(),
            shipment_id: String::new(),
            stock_instance_id: String::new(),
            quantity: Decimal::ZERO,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SalesOrderShipment {
    pub id: String,
    pub reference: String,
    pub tracking_number: String,
    pub invoice_voucher_id: Option<String>,
    pub shipment_date: Option<String>,
    pub delivery_date: Option<String>,
}

impl Default for SalesOrderShipment {
    fn default() -> Self {
        Self {
            id: String::new(),
            reference: String::new(),
            tracking_number: String::new(),
            invoice_voucher_id: None,
            shipment_date: None,
            delivery_date: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SalesOrder {
    pub id: String,
    pub reference: String,
    pub customer_name: String,
    pub status: SoStatus,
    pub order_date: String,
    pub lines: Vec<SalesOrderLine>,
    pub allocations: Vec<SalesOrderAllocation>,
    pub shipments: Vec<SalesOrderShipment>,
}

impl Default for SalesOrder {
    fn default() -> Self {
        Self {
            id: String::new(),
            reference: String::new(),
            customer_name: String::new(),
            status: SoStatus::Pending,
            order_date: String::new(),
            lines: Vec::new(),
            allocations: Vec::new(),
            shipments: Vec::new(),
        }
    }
}

pub fn complete_sales_shipment(
    so: &mut SalesOrder,
    shipment_id: &str,
    shipment_date: &str,
    instances: &mut [StockInstance],
    history: &mut Vec<StockHistoryEntry>,
    user: &str,
    ts: &str,
) -> Result<Vec<(String, Decimal, Decimal)>, String> {
    let sh_idx = so
        .shipments
        .iter()
        .position(|s| s.id == shipment_id)
        .ok_or_else(|| format!("Shipment '{}' not found.", shipment_id))?;
    if so.shipments[sh_idx].shipment_date.is_some() {
        return Err("Shipment is already dispatched.".to_string());
    }

    let allocs: Vec<SalesOrderAllocation> = so
        .allocations
        .iter()
        .filter(|a| a.shipment_id == shipment_id)
        .cloned()
        .collect();
    if allocs.is_empty() {
        return Err("No stock allocations attached to this shipment.".to_string());
    }

    let mut invoice_lines = Vec::new();
    for a in &allocs {
        take_stock(
            instances,
            history,
            &a.stock_instance_id,
            a.quantity,
            &format!("Shipped on SO {} ({})", so.reference, so.shipments[sh_idx].reference),
            user,
            ts,
        )?;
        if let Some(line) = so.lines.iter_mut().find(|l| l.id == a.line_id) {
            line.shipped_qty += a.quantity;
            invoice_lines.push((line.part_id.clone(), a.quantity, line.unit_price));
        }
    }
    so.allocations.retain(|a| a.shipment_id != shipment_id);
    so.shipments[sh_idx].shipment_date = Some(shipment_date.to_string());

    if so.lines.iter().all(|l| l.shipped_qty >= l.quantity) {
        so.status = SoStatus::Shipped;
    } else {
        so.status = SoStatus::InProgress;
    }
    Ok(invoice_lines)
}

// ---------------------------------------------------------------------------
// 4. Return Orders (RMA)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReturnOutcome {
    ReturnToStock,
    Repair,
    Replace,
    Quarantine,
    Destroy,
}

impl Default for ReturnOutcome {
    fn default() -> Self {
        Self::ReturnToStock
    }
}

impl ReturnOutcome {
    pub fn all() -> &'static [Self] {
        &[
            Self::ReturnToStock,
            Self::Repair,
            Self::Replace,
            Self::Quarantine,
            Self::Destroy,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::ReturnToStock => "Return to Stock",
            Self::Repair => "Repair",
            Self::Replace => "Replace",
            Self::Quarantine => "Quarantine",
            Self::Destroy => "Destroy",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ReturnOrderLine {
    pub id: String,
    pub stock_instance_id: String,
    pub outcome: ReturnOutcome,
    pub refund_amount: Decimal,
}

impl Default for ReturnOrderLine {
    fn default() -> Self {
        Self {
            id: String::new(),
            stock_instance_id: String::new(),
            outcome: ReturnOutcome::ReturnToStock,
            refund_amount: Decimal::ZERO,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ReturnOrder {
    pub id: String,
    pub reference: String,
    pub customer_name: String,
    pub complete: bool,
    pub lines: Vec<ReturnOrderLine>,
}

impl Default for ReturnOrder {
    fn default() -> Self {
        Self {
            id: String::new(),
            reference: String::new(),
            customer_name: String::new(),
            complete: false,
            lines: Vec::new(),
        }
    }
}

pub fn complete_return_order(
    rma: &mut ReturnOrder,
    instances: &mut [StockInstance],
    history: &mut Vec<StockHistoryEntry>,
    user: &str,
    ts: &str,
) -> Result<Decimal, String> {
    if rma.complete {
        return Err("Return Order is already complete.".to_string());
    }
    let mut total_refund = Decimal::ZERO;
    for line in &rma.lines {
        if let Some(inst) = instances.iter_mut().find(|i| i.id == line.stock_instance_id) {
            let new_status = match line.outcome {
                ReturnOutcome::ReturnToStock => StockStatus::Ok,
                ReturnOutcome::Repair => StockStatus::Attention,
                ReturnOutcome::Replace => StockStatus::Returned,
                ReturnOutcome::Quarantine => StockStatus::Quarantined,
                ReturnOutcome::Destroy => StockStatus::Destroyed,
            };
            inst.status = new_status;
            if line.outcome == ReturnOutcome::ReturnToStock && inst.quantity == Decimal::ZERO {
                inst.quantity = Decimal::ONE;
            }
            history.push(StockHistoryEntry {
                id: format!("sh_rma_{}_{}", history.len() + 1, chrono::Utc::now().timestamp_millis()),
                instance_id: inst.id.clone(),
                code: StockHistoryCode::StatusChange,
                delta_qty: Decimal::ZERO,
                new_qty: inst.quantity,
                notes: format!("RMA {} outcome: {}", rma.reference, line.outcome.label()),
                user: user.to_string(),
                timestamp_utc: ts.to_string(),
            });
        }
        total_refund += line.refund_amount;
    }
    rma.complete = true;
    Ok(total_refund)
}

// ---------------------------------------------------------------------------
// 5. Transfer Orders
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TransferOrder {
    pub id: String,
    pub reference: String,
    pub stock_instance_id: String,
    pub quantity: Decimal,
    pub source_location_id: String,
    pub destination_location_id: String,
    pub complete: bool,
}

impl Default for TransferOrder {
    fn default() -> Self {
        Self {
            id: String::new(),
            reference: String::new(),
            stock_instance_id: String::new(),
            quantity: Decimal::ONE,
            source_location_id: String::new(),
            destination_location_id: String::new(),
            complete: false,
        }
    }
}

pub fn complete_transfer_order(
    tr: &mut TransferOrder,
    instances: &mut Vec<StockInstance>,
    history: &mut Vec<StockHistoryEntry>,
    user: &str,
    ts: &str,
) -> Result<String, String> {
    if tr.complete {
        return Err("Transfer Order is already complete.".to_string());
    }
    let moved_id = move_stock(
        instances,
        history,
        &tr.stock_instance_id,
        tr.quantity,
        &tr.destination_location_id,
        None,
        user,
        ts,
    )?;
    tr.complete = true;
    Ok(moved_id)
}
