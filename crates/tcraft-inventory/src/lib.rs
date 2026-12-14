//! Inventory, Warehouse Locations, Pickings, Lots/Serials, Valuation & Landed Costs.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
pub use tcraft_core::*;

// ---------------------------------------------------------------------------
// 1. Double-Entry Stock Locations
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LocationUsage {
    Internal,
    View,
    Vendor,
    Customer,
    Production,
    InventoryLoss,
    Scrap,
    Transit,
}

impl Default for LocationUsage {
    fn default() -> Self {
        Self::Internal
    }
}

impl LocationUsage {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Internal => "Internal",
            Self::View => "View",
            Self::Vendor => "Vendor",
            Self::Customer => "Customer",
            Self::Production => "Production",
            Self::InventoryLoss => "Inventory Loss",
            Self::Scrap => "Scrap",
            Self::Transit => "Transit",
        }
    }

    pub fn is_physical_internal(&self) -> bool {
        matches!(self, Self::Internal)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemovalStrategy {
    Fifo,
    Lifo,
    Fefo,
    Closest,
    LeastPackages,
}

impl Default for RemovalStrategy {
    fn default() -> Self {
        Self::Fifo
    }
}

impl RemovalStrategy {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Fifo => "FIFO (First In, First Out)",
            Self::Lifo => "LIFO (Last In, First Out)",
            Self::Fefo => "FEFO (First Expiry, First Out)",
            Self::Closest => "Closest Location",
            Self::LeastPackages => "Least Packages",
        }
    }
}

/// Sort available quants according to `RemovalStrategy` (`Fifo`, `Lifo`, `Fefo`, `Closest`, `LeastPackages`).
pub fn sort_quants_for_removal(
    quants: &mut [StockQuant],
    lots: &[StockLotSerial],
    strategy: RemovalStrategy,
) {
    let lot_removal_date = |lot_id: &Option<String>| -> String {
        lot_id
            .as_ref()
            .and_then(|lid| lots.iter().find(|l| &l.id == lid))
            .and_then(|l| l.removal_date.clone().or_else(|| l.expiry_date.clone()))
            .unwrap_or_else(|| "9999-12-31".to_string())
    };
    match strategy {
        RemovalStrategy::Fifo => quants.sort_by(|a, b| a.id.cmp(&b.id)),
        RemovalStrategy::Lifo => quants.sort_by(|a, b| b.id.cmp(&a.id)),
        RemovalStrategy::Fefo => quants.sort_by(|a, b| {
            lot_removal_date(&a.lot_id)
                .cmp(&lot_removal_date(&b.lot_id))
                .then_with(|| a.id.cmp(&b.id))
        }),
        RemovalStrategy::Closest => quants.sort_by(|a, b| a.location_id.cmp(&b.location_id)),
        RemovalStrategy::LeastPackages => quants.sort_by(|a, b| {
            a.package_id
                .is_some()
                .cmp(&b.package_id.is_some())
                .then_with(|| a.quantity.cmp(&b.quantity))
        }),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockLocation {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub complete_name: String,
    pub usage: LocationUsage,
    pub barcode: String,
    pub removal_strategy: RemovalStrategy,
}

impl Default for StockLocation {
    fn default() -> Self {
        Self {
            id: String::new(),
            parent_id: None,
            name: String::new(),
            complete_name: String::new(),
            usage: LocationUsage::Internal,
            barcode: String::new(),
            removal_strategy: RemovalStrategy::Fifo,
        }
    }
}

/// Migrates legacy `godowns` strings into a standard double-entry `StockLocation` hierarchy.
pub fn migrate_godowns_to_locations(godowns: &[String]) -> Vec<StockLocation> {
    let mut locs = vec![
        StockLocation {
            id: "loc_wh_view".to_string(),
            parent_id: None,
            name: "WH".to_string(),
            complete_name: "WH".to_string(),
            usage: LocationUsage::View,
            barcode: "LOC-WH".to_string(),
            removal_strategy: RemovalStrategy::Fifo,
        },
        StockLocation {
            id: "loc_wh_stock".to_string(),
            parent_id: Some("loc_wh_view".to_string()),
            name: "Stock".to_string(),
            complete_name: "WH/Stock".to_string(),
            usage: LocationUsage::Internal,
            barcode: "LOC-WH-STOCK".to_string(),
            removal_strategy: RemovalStrategy::Fifo,
        },
        StockLocation {
            id: "loc_vendors".to_string(),
            parent_id: None,
            name: "Vendors".to_string(),
            complete_name: "Partners/Vendors".to_string(),
            usage: LocationUsage::Vendor,
            barcode: "LOC-VENDORS".to_string(),
            removal_strategy: RemovalStrategy::Fifo,
        },
        StockLocation {
            id: "loc_customers".to_string(),
            parent_id: None,
            name: "Customers".to_string(),
            complete_name: "Partners/Customers".to_string(),
            usage: LocationUsage::Customer,
            barcode: "LOC-CUSTOMERS".to_string(),
            removal_strategy: RemovalStrategy::Fifo,
        },
        StockLocation {
            id: "loc_inv_loss".to_string(),
            parent_id: None,
            name: "Inventory Adjustment".to_string(),
            complete_name: "Virtual/Inventory Adjustment".to_string(),
            usage: LocationUsage::InventoryLoss,
            barcode: "LOC-INV-LOSS".to_string(),
            removal_strategy: RemovalStrategy::Fifo,
        },
        StockLocation {
            id: "loc_scrap".to_string(),
            parent_id: None,
            name: "Scrap".to_string(),
            complete_name: "Virtual/Scrap".to_string(),
            usage: LocationUsage::Scrap,
            barcode: "LOC-SCRAP".to_string(),
            removal_strategy: RemovalStrategy::Fifo,
        },
        StockLocation {
            id: "loc_transit".to_string(),
            parent_id: None,
            name: "Inter-Warehouse Transit".to_string(),
            complete_name: "Virtual/Transit".to_string(),
            usage: LocationUsage::Transit,
            barcode: "LOC-TRANSIT".to_string(),
            removal_strategy: RemovalStrategy::Fifo,
        },
    ];

    for (idx, godown) in godowns.iter().enumerate() {
        let trimmed = godown.trim();
        if trimmed.is_empty() {
            continue;
        }
        let slug: String = trimmed
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        locs.push(StockLocation {
            id: format!("loc_gd_{}_{}", idx + 1, slug),
            parent_id: Some("loc_wh_stock".to_string()),
            name: trimmed.to_string(),
            complete_name: format!("WH/Stock/{}", trimmed),
            usage: LocationUsage::Internal,
            barcode: format!("LOC-GD-{}", idx + 1),
            removal_strategy: RemovalStrategy::Fifo,
        });
    }
    locs
}

// ---------------------------------------------------------------------------
// 2. Warehouses, Routes, Rules & Putaway
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Warehouse {
    pub id: String,
    pub name: String,
    pub code: String,
    /// 1 = direct to stock, 2 = Input -> Stock, 3 = Input -> QC -> Stock
    pub reception_steps: u8,
    /// 1 = direct ship, 2 = Pick -> Ship, 3 = Pick -> Pack -> Ship
    pub delivery_steps: u8,
    pub lot_stock_location_id: String,
    pub input_location_id: Option<String>,
    pub qc_location_id: Option<String>,
    pub pack_location_id: Option<String>,
    pub output_location_id: Option<String>,
}

impl Default for Warehouse {
    fn default() -> Self {
        Self {
            id: "wh_main".to_string(),
            name: "Main Warehouse".to_string(),
            code: "WH".to_string(),
            reception_steps: 1,
            delivery_steps: 1,
            lot_stock_location_id: "loc_wh_stock".to_string(),
            input_location_id: None,
            qc_location_id: None,
            pack_location_id: None,
            output_location_id: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleAction {
    Pull,
    Push,
    PullPush,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RouteKind {
    Mto,
    Dropship,
    CrossDock,
    InterWarehouse,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockRoute {
    pub id: String,
    pub name: String,
    pub kind: RouteKind,
    pub active: bool,
    pub warehouse_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockRule {
    pub id: String,
    pub route_id: String,
    pub name: String,
    pub action: RuleAction,
    pub source_location_id: String,
    pub dest_location_id: String,
    pub picking_type: PickingType,
    pub lead_days: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PutawayRule {
    pub id: String,
    pub product_id: Option<String>,
    pub category: Option<String>,
    pub in_location_id: String,
    pub out_location_id: String,
}

pub fn resolve_putaway_location<'a>(
    rules: &'a [PutawayRule],
    in_location_id: &'a str,
    product_id: &str,
    category: &str,
) -> &'a str {
    // Product-specific rule first
    if let Some(rule) = rules.iter().find(|r| {
        r.in_location_id == in_location_id
            && r.product_id.as_deref() == Some(product_id)
    }) {
        return &rule.out_location_id;
    }
    // Category-specific fallback
    if let Some(rule) = rules.iter().find(|r| {
        r.in_location_id == in_location_id
            && r.product_id.is_none()
            && r.category.as_deref() == Some(category)
    }) {
        return &rule.out_location_id;
    }
    in_location_id
}

// ---------------------------------------------------------------------------
// 3. Pickings, Moves, Quants & Backorders
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PickingType {
    Receipt,
    Internal,
    Delivery,
    Dropship,
}

impl PickingType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Receipt => "Receipt",
            Self::Internal => "Internal Transfer",
            Self::Delivery => "Delivery Order",
            Self::Dropship => "Dropship",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PickingState {
    Draft,
    Waiting,
    Ready,
    Done,
    Cancelled,
}

impl PickingState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Waiting => "Waiting",
            Self::Ready => "Ready",
            Self::Done => "Done",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockQuant {
    pub id: String,
    pub product_id: String,
    pub location_id: String,
    pub lot_id: Option<String>,
    pub package_id: Option<String>,
    pub quantity: Decimal,
    pub reserved_quantity: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockMoveLine {
    pub id: String,
    pub move_id: String,
    pub product_id: String,
    pub product_name: String,
    pub source_location_id: String,
    pub dest_location_id: String,
    pub qty_demand: Decimal,
    pub qty_done: Decimal,
    pub lot_id: Option<String>,
    pub lot_code: String,
    pub package_id: Option<String>,
    pub result_package_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockMove {
    pub id: String,
    pub picking_id: String,
    pub product_id: String,
    pub product_name: String,
    pub source_location_id: String,
    pub dest_location_id: String,
    pub demand_qty: Decimal,
    pub done_qty: Decimal,
    pub unit_cost: Decimal,
    pub state: PickingState,
    #[serde(default)]
    pub move_lines: Vec<StockMoveLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockPicking {
    pub id: String,
    pub name: String,
    pub picking_type: PickingType,
    pub state: PickingState,
    pub partner_id: Option<String>,
    pub partner_name: String,
    pub scheduled_date: String,
    pub date_done: Option<String>,
    pub origin: String,
    pub backorder_of_id: Option<String>,
    pub batch_id: Option<String>,
    pub carrier_name: Option<String>,
    pub carrier_tracking: Option<String>,
    #[serde(default)]
    pub moves: Vec<StockMove>,
}

#[derive(Debug, Clone)]
pub struct ValidatePickingResult {
    pub completed_picking_id: String,
    pub backorder_picking: Option<StockPicking>,
    pub quants_updated: usize,
    pub total_valuation_delta: Decimal,
}

pub fn picking_has_partial_quantities(picking: &StockPicking) -> bool {
    picking.moves.iter().any(|m| {
        let done = if m.move_lines.is_empty() {
            m.done_qty
        } else {
            m.move_lines.iter().map(|l| l.qty_done).sum()
        };
        done > Decimal::ZERO && done < m.demand_qty
    })
}

fn upsert_quant(
    quants: &mut Vec<StockQuant>,
    product_id: &str,
    location_id: &str,
    lot_id: Option<&str>,
    package_id: Option<&str>,
    delta: Decimal,
) {
    if delta == Decimal::ZERO {
        return;
    }
    if let Some(q) = quants.iter_mut().find(|q| {
        q.product_id == product_id
            && q.location_id == location_id
            && q.lot_id.as_deref() == lot_id
            && q.package_id.as_deref() == package_id
    }) {
        q.quantity += delta;
    } else {
        quants.push(StockQuant {
            id: format!("qnt_{}_{}", product_id, quants.len() + 1),
            product_id: product_id.to_string(),
            location_id: location_id.to_string(),
            lot_id: lot_id.map(|s| s.to_string()),
            package_id: package_id.map(|s| s.to_string()),
            quantity: delta,
            reserved_quantity: Decimal::ZERO,
        });
    }
}

/// Validates a `StockPicking`, enforcing serial qty == 1, updating double-entry `StockQuant`s,
/// and optionally creating a backorder picking for remaining quantities.
pub fn validate_picking(
    picking: &mut StockPicking,
    quants: &mut Vec<StockQuant>,
    lots: &[StockLotSerial],
    create_backorder: bool,
    today: &str,
    next_backorder_id: &str,
    next_backorder_name: &str,
) -> Result<ValidatePickingResult, String> {
    if matches!(picking.state, PickingState::Done | PickingState::Cancelled) {
        return Err(format!("Picking {} is already {:?}", picking.name, picking.state));
    }

    let lot_map: HashMap<&str, &StockLotSerial> =
        lots.iter().map(|l| (l.id.as_str(), l)).collect();

    let mut backorder_moves = Vec::new();
    let mut quants_updated = 0usize;
    let mut total_val = Decimal::ZERO;

    for mv in &mut picking.moves {
        if mv.move_lines.is_empty() {
            let done = if mv.done_qty > Decimal::ZERO {
                mv.done_qty
            } else {
                mv.demand_qty
            };
            mv.done_qty = done;
            upsert_quant(quants, &mv.product_id, &mv.source_location_id, None, None, -done);
            upsert_quant(quants, &mv.product_id, &mv.dest_location_id, None, None, done);
            quants_updated += 2;
            total_val += done * mv.unit_cost;
        } else {
            let mut sum_done = Decimal::ZERO;
            for line in &mv.move_lines {
                if let Some(lid) = &line.lot_id {
                    if let Some(lot) = lot_map.get(lid.as_str()) {
                        if lot.tracking_type == TrackingType::Serial && line.qty_done != Decimal::ONE {
                            return Err(format!(
                                "Serial number '{}' for {} must have qty_done == 1 (got {})",
                                lot.code, mv.product_name, line.qty_done
                            ));
                        }
                    }
                }
                sum_done += line.qty_done;
                upsert_quant(
                    quants,
                    &line.product_id,
                    &line.source_location_id,
                    line.lot_id.as_deref(),
                    line.package_id.as_deref(),
                    -line.qty_done,
                );
                upsert_quant(
                    quants,
                    &line.product_id,
                    &line.dest_location_id,
                    line.lot_id.as_deref(),
                    line.result_package_id.as_deref().or(line.package_id.as_deref()),
                    line.qty_done,
                );
                quants_updated += 2;
            }
            mv.done_qty = sum_done;
            total_val += sum_done * mv.unit_cost;
        }

        if create_backorder && mv.done_qty < mv.demand_qty {
            let remaining = mv.demand_qty - mv.done_qty;
            backorder_moves.push(StockMove {
                id: format!("{}_bo", mv.id),
                picking_id: next_backorder_id.to_string(),
                product_id: mv.product_id.clone(),
                product_name: mv.product_name.clone(),
                source_location_id: mv.source_location_id.clone(),
                dest_location_id: mv.dest_location_id.clone(),
                demand_qty: remaining,
                done_qty: Decimal::ZERO,
                unit_cost: mv.unit_cost,
                state: PickingState::Ready,
                move_lines: Vec::new(),
            });
            mv.demand_qty = mv.done_qty;
        }
        mv.state = PickingState::Done;
    }

    picking.state = PickingState::Done;
    picking.date_done = Some(today.to_string());

    let backorder_picking = if !backorder_moves.is_empty() {
        Some(StockPicking {
            id: next_backorder_id.to_string(),
            name: next_backorder_name.to_string(),
            picking_type: picking.picking_type,
            state: PickingState::Ready,
            partner_id: picking.partner_id.clone(),
            partner_name: picking.partner_name.clone(),
            scheduled_date: picking.scheduled_date.clone(),
            date_done: None,
            origin: format!("Backorder of {}", picking.name),
            backorder_of_id: Some(picking.id.clone()),
            batch_id: None,
            carrier_name: None,
            carrier_tracking: None,
            moves: backorder_moves,
        })
    } else {
        None
    };

    Ok(ValidatePickingResult {
        completed_picking_id: picking.id.clone(),
        backorder_picking,
        quants_updated,
        total_valuation_delta: total_val,
    })
}

// ---------------------------------------------------------------------------
// 4. Serial Numbers, Expiry Alerts & Packages
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackingType {
    None,
    Lot,
    Serial,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockLotSerial {
    pub id: String,
    pub tracking_type: TrackingType,
    pub code: String,
    pub product_id: String,
    pub product_name: String,
    pub mfg_date: Option<String>,
    pub best_before: Option<String>,
    pub removal_date: Option<String>,
    pub alert_date: Option<String>,
    pub expiry_date: Option<String>,
    pub unit_cost: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpiryStatus {
    Valid,
    AlertSoon,
    Expired,
}

pub fn check_lot_expiry(lot: &StockLotSerial, today: &str) -> ExpiryStatus {
    if let Some(exp) = &lot.expiry_date {
        if today >= exp.as_str() {
            return ExpiryStatus::Expired;
        }
    }
    if let Some(alert) = &lot.alert_date {
        if today >= alert.as_str() {
            return ExpiryStatus::AlertSoon;
        }
    }
    ExpiryStatus::Valid
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockPackage {
    pub id: String,
    pub code: String,
    pub parent_package_id: Option<String>,
    pub location_id: String,
    pub package_type: String,
}

/// Moves a package and all nested child packages + contained quants to `dest_location_id`.
pub fn move_package_with_children(
    package_id: &str,
    dest_location_id: &str,
    packages: &mut [StockPackage],
    quants: &mut [StockQuant],
) -> usize {
    let mut to_move = vec![package_id.to_string()];
    let mut i = 0;
    while i < to_move.len() {
        let cur = to_move[i].clone();
        for p in packages.iter() {
            if p.parent_package_id.as_deref() == Some(cur.as_str())
                && !to_move.contains(&p.id)
            {
                to_move.push(p.id.clone());
            }
        }
        i += 1;
    }

    let mut moved = 0usize;
    for pkg in packages.iter_mut() {
        if to_move.contains(&pkg.id) {
            pkg.location_id = dest_location_id.to_string();
            moved += 1;
        }
    }
    for q in quants.iter_mut() {
        if let Some(pid) = &q.package_id {
            if to_move.contains(pid) {
                q.location_id = dest_location_id.to_string();
            }
        }
    }
    moved
}

// ---------------------------------------------------------------------------
// 5. Valuation, Perpetual GL & Landed Costs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CostingMethod {
    Standard,
    Fifo,
    Avco,
}

impl Default for CostingMethod {
    fn default() -> Self {
        Self::Avco
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockValuationLayer {
    pub id: String,
    pub product_id: String,
    pub lot_id: Option<String>,
    pub picking_id: String,
    pub date: String,
    pub quantity: Decimal,
    pub remaining_qty: Decimal,
    pub unit_cost: Decimal,
    pub value: Decimal,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerpetualJournalHook {
    pub debit_account: String,
    pub credit_account: String,
    pub amount: Decimal,
    pub narration: String,
}

pub fn compute_valuation_and_gl_hook(
    method: CostingMethod,
    product_id: &str,
    lot_id: Option<&str>,
    qty: Decimal,
    incoming_unit_cost: Decimal,
    picking_type: PickingType,
    layers: &mut Vec<StockValuationLayer>,
    date: &str,
    picking_id: &str,
) -> (Decimal, Option<PerpetualJournalHook>) {
    if qty <= Decimal::ZERO {
        return (Decimal::ZERO, None);
    }
    match picking_type {
        PickingType::Receipt => {
            let val = (qty * incoming_unit_cost).round_dp(2);
            layers.push(StockValuationLayer {
                id: format!("svl_{}_{}", product_id, layers.len() + 1),
                product_id: product_id.to_string(),
                lot_id: lot_id.map(|s| s.to_string()),
                picking_id: picking_id.to_string(),
                date: date.to_string(),
                quantity: qty,
                remaining_qty: qty,
                unit_cost: incoming_unit_cost,
                value: val,
                description: format!("Receipt {}", picking_id),
            });
            let hook = PerpetualJournalHook {
                debit_account: "Inventory".to_string(),
                credit_account: "Stock Interim (Received)".to_string(),
                amount: val,
                narration: format!("Perpetual valuation receipt {} ({})", picking_id, product_id),
            };
            (val, Some(hook))
        }
        PickingType::Delivery => {
            let cogs_val = match method {
                CostingMethod::Standard => (qty * incoming_unit_cost).round_dp(2),
                CostingMethod::Avco => {
                    let (tot_qty, tot_val) = layers
                        .iter()
                        .filter(|l| l.product_id == product_id && l.remaining_qty > Decimal::ZERO)
                        .fold((Decimal::ZERO, Decimal::ZERO), |(q, v), l| {
                            (q + l.remaining_qty, v + (l.remaining_qty * l.unit_cost))
                        });
                    let avg = if tot_qty > Decimal::ZERO {
                        tot_val / tot_qty
                    } else {
                        incoming_unit_cost
                    };
                    (qty * avg).round_dp(2)
                }
                CostingMethod::Fifo => {
                    let mut rem_to_consume = qty;
                    let mut total_cogs = Decimal::ZERO;
                    for layer in layers.iter_mut() {
                        if rem_to_consume <= Decimal::ZERO {
                            break;
                        }
                        if layer.product_id != product_id || layer.remaining_qty <= Decimal::ZERO {
                            continue;
                        }
                        if let Some(lid) = lot_id {
                            if layer.lot_id.as_deref() != Some(lid) {
                                continue;
                            }
                        }
                        let take = rem_to_consume.min(layer.remaining_qty);
                        layer.remaining_qty -= take;
                        total_cogs += take * layer.unit_cost;
                        rem_to_consume -= take;
                    }
                    if rem_to_consume > Decimal::ZERO {
                        total_cogs += rem_to_consume * incoming_unit_cost;
                    }
                    total_cogs.round_dp(2)
                }
            };
            let out_unit = if qty > Decimal::ZERO {
                (cogs_val / qty).round_dp(4)
            } else {
                Decimal::ZERO
            };
            layers.push(StockValuationLayer {
                id: format!("svl_{}_{}", product_id, layers.len() + 1),
                product_id: product_id.to_string(),
                lot_id: lot_id.map(|s| s.to_string()),
                picking_id: picking_id.to_string(),
                date: date.to_string(),
                quantity: -qty,
                remaining_qty: Decimal::ZERO,
                unit_cost: out_unit,
                value: -cogs_val,
                description: format!("Delivery {}", picking_id),
            });
            let hook = PerpetualJournalHook {
                debit_account: "Cost of Goods Sold".to_string(),
                credit_account: "Inventory".to_string(),
                amount: cogs_val,
                narration: format!("Perpetual COGS delivery {} ({})", picking_id, product_id),
            };
            (cogs_val, Some(hook))
        }
        PickingType::Internal | PickingType::Dropship => (Decimal::ZERO, None),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LandedCostSplitMethod {
    Equal,
    Quantity,
    CurrentCost,
    Weight,
    Volume,
}

impl LandedCostSplitMethod {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Equal => "Equal",
            Self::Quantity => "By Quantity",
            Self::CurrentCost => "By Current Cost",
            Self::Weight => "By Weight",
            Self::Volume => "By Volume",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LandedCostLine {
    pub id: String,
    pub name: String,
    pub account_name: String,
    pub split_method: LandedCostSplitMethod,
    pub amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LandedCostAllocation {
    pub product_id: String,
    pub product_name: String,
    pub picking_id: String,
    pub original_qty: Decimal,
    pub original_value: Decimal,
    pub added_landed_cost: Decimal,
    pub new_total_value: Decimal,
    pub new_unit_cost: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LandedCost {
    pub id: String,
    pub name: String,
    pub date: String,
    pub picking_ids: Vec<String>,
    pub cost_lines: Vec<LandedCostLine>,
    pub state: String,
    #[serde(default)]
    pub allocations: Vec<LandedCostAllocation>,
}

pub fn compute_landed_cost_allocations(
    lc: &LandedCost,
    pickings: &[StockPicking],
) -> Vec<LandedCostAllocation> {
    let mut target_moves: Vec<(&StockPicking, &StockMove)> = Vec::new();
    for p in pickings {
        if lc.picking_ids.contains(&p.id) {
            for m in &p.moves {
                let qty = if m.done_qty > Decimal::ZERO {
                    m.done_qty
                } else {
                    m.demand_qty
                };
                if qty > Decimal::ZERO {
                    target_moves.push((p, m));
                }
            }
        }
    }
    if target_moves.is_empty() {
        return Vec::new();
    }

    let mut allocs: Vec<LandedCostAllocation> = target_moves
        .iter()
        .map(|(p, m)| {
            let qty = if m.done_qty > Decimal::ZERO {
                m.done_qty
            } else {
                m.demand_qty
            };
            let orig_val = (qty * m.unit_cost).round_dp(2);
            LandedCostAllocation {
                product_id: m.product_id.clone(),
                product_name: m.product_name.clone(),
                picking_id: p.id.clone(),
                original_qty: qty,
                original_value: orig_val,
                added_landed_cost: Decimal::ZERO,
                new_total_value: orig_val,
                new_unit_cost: m.unit_cost,
            }
        })
        .collect();

    let n = Decimal::from(allocs.len() as i64);
    let total_qty: Decimal = allocs.iter().map(|a| a.original_qty).sum();
    let total_val: Decimal = allocs.iter().map(|a| a.original_value).sum();

    for line in &lc.cost_lines {
        if line.amount <= Decimal::ZERO {
            continue;
        }
        for a in &mut allocs {
            let share = match line.split_method {
                LandedCostSplitMethod::Equal | LandedCostSplitMethod::Weight | LandedCostSplitMethod::Volume => {
                    if n > Decimal::ZERO {
                        (line.amount / n).round_dp(2)
                    } else {
                        Decimal::ZERO
                    }
                }
                LandedCostSplitMethod::Quantity => {
                    if total_qty > Decimal::ZERO {
                        (line.amount * a.original_qty / total_qty).round_dp(2)
                    } else {
                        Decimal::ZERO
                    }
                }
                LandedCostSplitMethod::CurrentCost => {
                    if total_val > Decimal::ZERO {
                        (line.amount * a.original_value / total_val).round_dp(2)
                    } else {
                        Decimal::ZERO
                    }
                }
            };
            a.added_landed_cost += share;
        }
    }

    for a in &mut allocs {
        a.new_total_value = a.original_value + a.added_landed_cost;
        if a.original_qty > Decimal::ZERO {
            a.new_unit_cost = (a.new_total_value / a.original_qty).round_dp(2);
        }
    }
    allocs
}

// ---------------------------------------------------------------------------
// 6. Reordering Rules, Scrap Orders & Forecasting
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReorderingRule {
    pub id: String,
    pub product_id: String,
    pub product_name: String,
    pub location_id: String,
    pub min_qty: Decimal,
    pub max_qty: Decimal,
    pub qty_multiple: Decimal,
    pub lead_days: i32,
    pub temporary: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrapOrder {
    pub id: String,
    pub name: String,
    pub date: String,
    pub product_id: String,
    pub product_name: String,
    pub qty: Decimal,
    pub lot_id: Option<String>,
    pub source_location_id: String,
    pub scrap_location_id: String,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplenishmentSuggestion {
    pub rule_id: String,
    pub product_id: String,
    pub product_name: String,
    pub on_hand: Decimal,
    pub incoming: Decimal,
    pub outgoing: Decimal,
    pub forecasted: Decimal,
    pub min_qty: Decimal,
    pub max_qty: Decimal,
    pub qty_to_order: Decimal,
}

pub fn evaluate_reordering_rules(
    rules: &[ReorderingRule],
    quants: &[StockQuant],
    pickings: &[StockPicking],
) -> Vec<ReplenishmentSuggestion> {
    let mut out = Vec::new();
    for rule in rules.iter().filter(|r| r.active) {
        let on_hand: Decimal = quants
            .iter()
            .filter(|q| q.product_id == rule.product_id && q.location_id == rule.location_id)
            .map(|q| q.quantity)
            .sum();
        let mut incoming = Decimal::ZERO;
        let mut outgoing = Decimal::ZERO;
        for p in pickings.iter().filter(|p| !matches!(p.state, PickingState::Done | PickingState::Cancelled)) {
            for m in p.moves.iter().filter(|m| m.product_id == rule.product_id) {
                if m.dest_location_id == rule.location_id {
                    incoming += m.demand_qty;
                }
                if m.source_location_id == rule.location_id {
                    outgoing += m.demand_qty;
                }
            }
        }
        let forecasted = on_hand + incoming - outgoing;
        let mut qty_to_order = if forecasted < rule.min_qty {
            (rule.max_qty - forecasted).max(Decimal::ZERO)
        } else {
            Decimal::ZERO
        };
        if qty_to_order > Decimal::ZERO && rule.qty_multiple > Decimal::ONE {
            let rem = qty_to_order % rule.qty_multiple;
            if rem > Decimal::ZERO {
                qty_to_order += rule.qty_multiple - rem;
            }
        }
        out.push(ReplenishmentSuggestion {
            rule_id: rule.id.clone(),
            product_id: rule.product_id.clone(),
            product_name: rule.product_name.clone(),
            on_hand,
            incoming,
            outgoing,
            forecasted,
            min_qty: rule.min_qty,
            max_qty: rule.max_qty,
            qty_to_order,
        });
    }
    out
}

// ---------------------------------------------------------------------------
// 7. GS1-128 Barcode Parser, Batch Pickings & Shipping Carriers
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Gs1ParsedBarcode {
    pub raw: String,
    pub gtin: Option<String>,
    pub lot: Option<String>,
    pub expiry_date: Option<String>,
    pub qty: Option<Decimal>,
}

/// Parses parenthesized or GS-delimited GS1-128 barcodes such as `(01)08901234567890(17)270630(10)LOT42(30)12`.
pub fn parse_gs1_128(raw: &str) -> Gs1ParsedBarcode {
    let mut res = Gs1ParsedBarcode {
        raw: raw.trim().to_string(),
        ..Default::default()
    };
    let s = raw.trim();
    if s.contains('(') {
        let mut rest = s;
        while let Some(open) = rest.find('(') {
            if let Some(close) = rest[open + 1..].find(')') {
                let ai = &rest[open + 1..open + 1 + close];
                let after = &rest[open + 1 + close + 1..];
                let next_open = after.find('(').unwrap_or(after.len());
                let val = after[..next_open].trim_matches('\x1d').trim();
                match ai {
                    "01" => res.gtin = Some(val.to_string()),
                    "10" => res.lot = Some(val.to_string()),
                    "17" if val.len() == 6 => {
                        let yy = &val[0..2];
                        let mm = &val[2..4];
                        let dd = &val[4..6];
                        if let Ok(parsed) = NaiveDate::parse_from_str(&format!("20{}-{}-{}", yy, mm, dd), "%Y-%m-%d") {
                            res.expiry_date = Some(parsed.format("%Y-%m-%d").to_string());
                        }
                    }
                    "30" | "37" => {
                        if let Ok(q) = val.parse::<Decimal>() {
                            res.qty = Some(q);
                        }
                    }
                    _ => {}
                }
                rest = &after[next_open..];
            } else {
                break;
            }
        }
    } else {
        // Support raw unparenthesized GS1-128 streams: 01(14)+17(6)+10(var)
        let mut idx = 0usize;
        while idx < s.len() {
            let rem = &s[idx..];
            if rem.starts_with('\x1d') {
                idx += 1;
            } else if rem.starts_with("01") && rem.len() >= 16 {
                res.gtin = Some(rem[2..16].to_string());
                idx += 16;
            } else if rem.starts_with("17") && rem.len() >= 8 {
                let val = &rem[2..8];
                if let Ok(parsed) = NaiveDate::parse_from_str(
                    &format!("20{}-{}-{}", &val[0..2], &val[2..4], &val[4..6]),
                    "%Y-%m-%d",
                ) {
                    res.expiry_date = Some(parsed.format("%Y-%m-%d").to_string());
                }
                idx += 8;
            } else if rem.starts_with("10") {
                let after = &rem[2..];
                let end = after.find('\x1d').unwrap_or(after.len());
                res.lot = Some(after[..end].to_string());
                idx += 2 + end;
            } else {
                break;
            }
        }
    }
    res
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchPicking {
    pub id: String,
    pub name: String,
    pub state: String,
    pub picking_ids: Vec<String>,
    pub wave_location_id: Option<String>,
    pub picker_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CarrierKind {
    Dhl,
    FedEx,
    Ups,
    Delhivery,
    Shiprocket,
}

impl CarrierKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Dhl => "DHL Express",
            Self::FedEx => "FedEx",
            Self::Ups => "UPS",
            Self::Delhivery => "Delhivery",
            Self::Shiprocket => "Shiprocket",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipmentLabel {
    pub carrier: CarrierKind,
    pub tracking_number: String,
    pub label_url: String,
    pub estimated_cost: Decimal,
}

pub trait ShippingCarrier {
    fn create_shipment_label(
        &self,
        picking: &StockPicking,
        weight_kg: Decimal,
    ) -> Result<ShipmentLabel, String>;
}

pub struct StandardCarrierAdapter {
    pub carrier: CarrierKind,
}

impl ShippingCarrier for StandardCarrierAdapter {
    fn create_shipment_label(
        &self,
        picking: &StockPicking,
        weight_kg: Decimal,
    ) -> Result<ShipmentLabel, String> {
        let prefix = match self.carrier {
            CarrierKind::Dhl => "DHL",
            CarrierKind::FedEx => "FDX",
            CarrierKind::Ups => "1Z",
            CarrierKind::Delhivery => "DLV",
            CarrierKind::Shiprocket => "SRK",
        };
        let tracking = format!("{}-{}", prefix, picking.name.replace('/', ""));
        let cost = (Decimal::new(65, 0) + weight_kg * Decimal::new(28, 0)).round_dp(2);
        Ok(ShipmentLabel {
            carrier: self.carrier,
            tracking_number: tracking.clone(),
            label_url: format!("https://labels.tcraft.local/{}.pdf", tracking),
            estimated_cost: cost,
        })
    }
}

// ---------------------------------------------------------------------------
// 8. Lot / Serial Traceability Tree
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceabilityRow {
    pub picking_id: String,
    pub picking_name: String,
    pub picking_type: PickingType,
    pub date: String,
    pub source_location: String,
    pub dest_location: String,
    pub qty: Decimal,
    pub lot_code: String,
    pub partner_name: String,
}

pub fn build_lot_traceability_rows(
    lot_code_or_id: &str,
    pickings: &[StockPicking],
    locations: &[StockLocation],
) -> Vec<TraceabilityRow> {
    let loc_name = |id: &str| -> String {
        locations
            .iter()
            .find(|l| l.id == id)
            .map(|l| l.complete_name.clone())
            .unwrap_or_else(|| id.to_string())
    };
    let needle = lot_code_or_id.trim().to_lowercase();
    let mut rows = Vec::new();
    for p in pickings {
        for m in &p.moves {
            for line in &m.move_lines {
                let matches = line.lot_code.to_lowercase() == needle
                    || line.lot_id.as_deref().map(|x| x.to_lowercase()) == Some(needle.clone());
                if matches {
                    rows.push(TraceabilityRow {
                        picking_id: p.id.clone(),
                        picking_name: p.name.clone(),
                        picking_type: p.picking_type,
                        date: p.date_done.clone().unwrap_or_else(|| p.scheduled_date.clone()),
                        source_location: loc_name(&line.source_location_id),
                        dest_location: loc_name(&line.dest_location_id),
                        qty: line.qty_done,
                        lot_code: line.lot_code.clone(),
                        partner_name: p.partner_name.clone(),
                    });
                }
            }
        }
    }
    rows.sort_by(|a, b| a.date.cmp(&b.date));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serial_validation_and_backorder() {
        let mut quants = Vec::new();
        let lots = vec![StockLotSerial {
            id: "lot_sn1".to_string(),
            tracking_type: TrackingType::Serial,
            code: "SN-001".to_string(),
            product_id: "p1".to_string(),
            product_name: "Laptop".to_string(),
            mfg_date: None,
            best_before: None,
            removal_date: None,
            alert_date: None,
            expiry_date: None,
            unit_cost: Decimal::from(50000),
        }];

        let mut bad_picking = StockPicking {
            id: "pk_1".to_string(),
            name: "WH/IN/0001".to_string(),
            picking_type: PickingType::Receipt,
            state: PickingState::Ready,
            partner_id: None,
            partner_name: "Vendor A".to_string(),
            scheduled_date: "2026-12-12".to_string(),
            date_done: None,
            origin: "PO001".to_string(),
            backorder_of_id: None,
            batch_id: None,
            carrier_name: None,
            carrier_tracking: None,
            moves: vec![StockMove {
                id: "m1".to_string(),
                picking_id: "pk_1".to_string(),
                product_id: "p1".to_string(),
                product_name: "Laptop".to_string(),
                source_location_id: "loc_vendors".to_string(),
                dest_location_id: "loc_wh_stock".to_string(),
                demand_qty: Decimal::from(2),
                done_qty: Decimal::ZERO,
                unit_cost: Decimal::from(50000),
                state: PickingState::Ready,
                move_lines: vec![StockMoveLine {
                    id: "ml1".to_string(),
                    move_id: "m1".to_string(),
                    product_id: "p1".to_string(),
                    product_name: "Laptop".to_string(),
                    source_location_id: "loc_vendors".to_string(),
                    dest_location_id: "loc_wh_stock".to_string(),
                    qty_demand: Decimal::from(2),
                    qty_done: Decimal::from(2),
                    lot_id: Some("lot_sn1".to_string()),
                    lot_code: "SN-001".to_string(),
                    package_id: None,
                    result_package_id: None,
                }],
            }],
        };

        // Serial with qty == 2 must fail
        assert!(validate_picking(
            &mut bad_picking,
            &mut quants,
            &lots,
            true,
            "2026-12-12",
            "pk_2",
            "WH/IN/0002"
        )
        .is_err());

        // Fix qty_done = 1 and validate partial receipt with backorder
        bad_picking.moves[0].move_lines[0].qty_done = Decimal::ONE;
        let res = validate_picking(
            &mut bad_picking,
            &mut quants,
            &lots,
            true,
            "2026-12-12",
            "pk_2",
            "WH/IN/0002",
        )
        .unwrap();
        assert!(res.backorder_picking.is_some());
        assert_eq!(res.backorder_picking.unwrap().moves[0].demand_qty, Decimal::ONE);
    }

    #[test]
    fn test_fifo_valuation_and_gs1_and_landed_cost() {
        let mut layers = Vec::new();
        let (v1, hook1) = compute_valuation_and_gl_hook(
            CostingMethod::Fifo,
            "p1",
            None,
            Decimal::from(10),
            Decimal::from(100),
            PickingType::Receipt,
            &mut layers,
            "2026-12-01",
            "pk_in_1",
        );
        assert_eq!(v1, Decimal::from(1000));
        assert!(hook1.is_some());

        let (v2, _) = compute_valuation_and_gl_hook(
            CostingMethod::Fifo,
            "p1",
            None,
            Decimal::from(10),
            Decimal::from(120),
            PickingType::Receipt,
            &mut layers,
            "2026-12-02",
            "pk_in_2",
        );
        assert_eq!(v2, Decimal::from(1200));

        let (cogs, _) = compute_valuation_and_gl_hook(
            CostingMethod::Fifo,
            "p1",
            None,
            Decimal::from(12),
            Decimal::ZERO,
            PickingType::Delivery,
            &mut layers,
            "2026-12-05",
            "pk_out_1",
        );
        // 10 * 100 + 2 * 120 = 1240
        assert_eq!(cogs, Decimal::from(1240));

        let parsed = parse_gs1_128("(01)08901234567890(17)270630(10)BATCH9(30)25");
        assert_eq!(parsed.gtin.as_deref(), Some("08901234567890"));
        assert_eq!(parsed.expiry_date.as_deref(), Some("2027-06-30"));
        assert_eq!(parsed.lot.as_deref(), Some("BATCH9"));
        assert_eq!(parsed.qty, Some(Decimal::from(25)));
    }

    #[test]
    fn test_fefo_removal_strategy_priority() {
        let lots = vec![
            StockLotSerial {
                id: "lot_later".into(),
                tracking_type: TrackingType::Lot,
                code: "L-DEC".into(),
                product_id: "p1".into(),
                product_name: "Milk".into(),
                mfg_date: None,
                best_before: None,
                removal_date: Some("2026-12-20".into()),
                alert_date: None,
                expiry_date: Some("2026-12-25".into()),
                unit_cost: Decimal::from(50),
            },
            StockLotSerial {
                id: "lot_sooner".into(),
                tracking_type: TrackingType::Lot,
                code: "L-NOV".into(),
                product_id: "p1".into(),
                product_name: "Milk".into(),
                mfg_date: None,
                best_before: None,
                removal_date: Some("2026-11-15".into()),
                alert_date: None,
                expiry_date: Some("2026-11-20".into()),
                unit_cost: Decimal::from(50),
            },
        ];
        let mut quants = vec![
            StockQuant {
                id: "q1".into(),
                product_id: "p1".into(),
                location_id: "loc_a".into(),
                lot_id: Some("lot_later".into()),
                package_id: None,
                quantity: Decimal::from(10),
                reserved_quantity: Decimal::ZERO,
            },
            StockQuant {
                id: "q2".into(),
                product_id: "p1".into(),
                location_id: "loc_a".into(),
                lot_id: Some("lot_sooner".into()),
                package_id: None,
                quantity: Decimal::from(5),
                reserved_quantity: Decimal::ZERO,
            },
        ];
        sort_quants_for_removal(&mut quants, &lots, RemovalStrategy::Fefo);
        assert_eq!(quants[0].lot_id.as_deref(), Some("lot_sooner"));
    }
}
