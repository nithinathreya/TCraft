//! Hierarchical Stock Locations, Serialized Stock Instances & Full Audit History.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StockLocationNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub description: String,
    pub structural: bool,
    pub external: bool,
    pub pathstring: String,
}

impl Default for StockLocationNode {
    fn default() -> Self {
        Self {
            id: String::new(),
            parent_id: None,
            name: String::new(),
            description: String::new(),
            structural: false,
            external: false,
            pathstring: String::new(),
        }
    }
}

pub fn rebuild_location_paths(locations: &mut [StockLocationNode]) {
    let by_id: HashMap<String, (Option<String>, String)> = locations
        .iter()
        .map(|l| (l.id.clone(), (l.parent_id.clone(), l.name.clone())))
        .collect();

    for loc in locations.iter_mut() {
        let mut parts = Vec::new();
        let mut cur_id = Some(loc.id.clone());
        let mut visited = HashSet::new();
        while let Some(id) = cur_id {
            if !visited.insert(id.clone()) {
                break;
            }
            if let Some((parent, name)) = by_id.get(&id) {
                parts.push(name.clone());
                cur_id = parent.clone();
            } else {
                break;
            }
        }
        parts.reverse();
        loc.pathstring = parts.join("/");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum StockStatus {
    Ok = 10,
    Attention = 50,
    Damaged = 55,
    Destroyed = 60,
    Rejected = 65,
    Lost = 70,
    Quarantined = 75,
    Returned = 85,
}

impl Default for StockStatus {
    fn default() -> Self {
        Self::Ok
    }
}

impl StockStatus {
    pub fn all() -> &'static [Self] {
        &[
            Self::Ok,
            Self::Attention,
            Self::Damaged,
            Self::Destroyed,
            Self::Rejected,
            Self::Lost,
            Self::Quarantined,
            Self::Returned,
        ]
    }

    pub fn code(self) -> i32 {
        self as i32
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Attention => "Attention",
            Self::Damaged => "Damaged",
            Self::Destroyed => "Destroyed",
            Self::Rejected => "Rejected",
            Self::Lost => "Lost",
            Self::Quarantined => "Quarantined",
            Self::Returned => "Returned",
        }
    }

    pub fn is_usable_status(self) -> bool {
        matches!(
            self,
            Self::Ok | Self::Attention | Self::Damaged | Self::Returned
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum StockHistoryCode {
    Created = 1,
    StockAdd = 10,
    StockRemove = 11,
    StockCount = 12,
    StockMove = 20,
    SplitFromParent = 30,
    SplitChildItem = 31,
    MergeItem = 32,
    Serialized = 35,
    Installed = 40,
    Uninstalled = 41,
    StatusChange = 50,
    TestResult = 60,
}

impl Default for StockHistoryCode {
    fn default() -> Self {
        Self::Created
    }
}

impl StockHistoryCode {
    pub fn code(self) -> i32 {
        self as i32
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Created => "Created",
            Self::StockAdd => "Added",
            Self::StockRemove => "Removed",
            Self::StockCount => "Stocktake Count",
            Self::StockMove => "Moved",
            Self::SplitFromParent => "Split (Parent)",
            Self::SplitChildItem => "Split (Child)",
            Self::MergeItem => "Merged",
            Self::Serialized => "Serialized",
            Self::Installed => "Installed",
            Self::Uninstalled => "Uninstalled",
            Self::StatusChange => "Status Changed",
            Self::TestResult => "QC Test",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StockHistoryEntry {
    pub id: String,
    pub instance_id: String,
    pub code: StockHistoryCode,
    pub delta_qty: Decimal,
    pub new_qty: Decimal,
    pub notes: String,
    pub user: String,
    pub timestamp_utc: String,
}

impl Default for StockHistoryEntry {
    fn default() -> Self {
        Self {
            id: String::new(),
            instance_id: String::new(),
            code: StockHistoryCode::Created,
            delta_qty: Decimal::ZERO,
            new_qty: Decimal::ZERO,
            notes: String::new(),
            user: "admin".to_string(),
            timestamp_utc: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StockTestResult {
    pub test_name: String,
    pub passed: bool,
    pub value: String,
    pub notes: String,
    pub timestamp_utc: String,
    pub user: String,
}

impl Default for StockTestResult {
    fn default() -> Self {
        Self {
            test_name: String::new(),
            passed: false,
            value: String::new(),
            notes: String::new(),
            timestamp_utc: String::new(),
            user: "admin".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StockInstance {
    pub id: String,
    pub part_id: String,
    pub location_id: String,
    pub serial: Option<String>,
    pub batch: String,
    pub quantity: Decimal,
    pub status: StockStatus,
    pub unit_purchase_price: Decimal,
    pub expiry_date: Option<String>,
    pub stocktake_date: Option<String>,
    pub created_at: String,
    pub belongs_to_instance_id: Option<String>,
    pub sales_order_id: Option<String>,
    pub purchase_order_id: Option<String>,
    pub notes: String,
    pub test_results: Vec<StockTestResult>,
}

impl Default for StockInstance {
    fn default() -> Self {
        Self {
            id: String::new(),
            part_id: String::new(),
            location_id: String::new(),
            serial: None,
            batch: String::new(),
            quantity: Decimal::ZERO,
            status: StockStatus::Ok,
            unit_purchase_price: Decimal::ZERO,
            expiry_date: None,
            stocktake_date: None,
            created_at: String::new(),
            belongs_to_instance_id: None,
            sales_order_id: None,
            purchase_order_id: None,
            notes: String::new(),
            test_results: Vec::new(),
        }
    }
}

impl StockInstance {
    pub fn is_serialized(&self) -> bool {
        self.serial.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false)
    }

    pub fn is_in_stock(&self) -> bool {
        self.status.is_usable_status()
            && self.quantity > Decimal::ZERO
            && self.belongs_to_instance_id.is_none()
            && self.sales_order_id.is_none()
    }

    pub fn is_expired(&self, today_ymd: &str) -> bool {
        self.expiry_date
            .as_deref()
            .map(|exp| !exp.trim().is_empty() && exp < today_ymd)
            .unwrap_or(false)
    }
}

fn push_history(
    history: &mut Vec<StockHistoryEntry>,
    instance_id: &str,
    code: StockHistoryCode,
    delta_qty: Decimal,
    new_qty: Decimal,
    notes: impl Into<String>,
    user: &str,
    timestamp_utc: &str,
) {
    let id = format!(
        "sh_{}_{}_{}",
        history.len() + 1,
        chrono::Utc::now().timestamp_millis(),
        code.code()
    );
    history.push(StockHistoryEntry {
        id,
        instance_id: instance_id.to_string(),
        code,
        delta_qty,
        new_qty,
        notes: notes.into(),
        user: user.to_string(),
        timestamp_utc: timestamp_utc.to_string(),
    });
}

pub fn add_stock(
    instances: &mut [StockInstance],
    history: &mut Vec<StockHistoryEntry>,
    instance_id: &str,
    qty: Decimal,
    notes: &str,
    user: &str,
    ts: &str,
) -> Result<(), String> {
    if qty <= Decimal::ZERO {
        return Err("Quantity to add must be greater than zero.".to_string());
    }
    let item = instances
        .iter_mut()
        .find(|i| i.id == instance_id)
        .ok_or_else(|| format!("Stock instance '{}' not found.", instance_id))?;
    if item.is_serialized() {
        return Err("Cannot add bulk quantity to a serialized unit.".to_string());
    }
    item.quantity += qty;
    let new_qty = item.quantity;
    push_history(
        history,
        instance_id,
        StockHistoryCode::StockAdd,
        qty,
        new_qty,
        notes,
        user,
        ts,
    );
    Ok(())
}

pub fn take_stock(
    instances: &mut [StockInstance],
    history: &mut Vec<StockHistoryEntry>,
    instance_id: &str,
    qty: Decimal,
    notes: &str,
    user: &str,
    ts: &str,
) -> Result<(), String> {
    if qty <= Decimal::ZERO {
        return Err("Quantity to take must be greater than zero.".to_string());
    }
    let item = instances
        .iter_mut()
        .find(|i| i.id == instance_id)
        .ok_or_else(|| format!("Stock instance '{}' not found.", instance_id))?;
    if qty > item.quantity {
        return Err(format!(
            "Insufficient stock: requested {}, available {}.",
            qty, item.quantity
        ));
    }
    if item.is_serialized() && qty != item.quantity {
        return Err("Serialized stock units must be removed in full (qty 1).".to_string());
    }
    item.quantity -= qty;
    let new_qty = item.quantity;
    push_history(
        history,
        instance_id,
        StockHistoryCode::StockRemove,
        -qty,
        new_qty,
        notes,
        user,
        ts,
    );
    Ok(())
}

pub fn count_stock(
    instances: &mut [StockInstance],
    history: &mut Vec<StockHistoryEntry>,
    instance_id: &str,
    counted_qty: Decimal,
    date_ymd: &str,
    notes: &str,
    user: &str,
    ts: &str,
) -> Result<Decimal, String> {
    if counted_qty < Decimal::ZERO {
        return Err("Counted quantity cannot be negative.".to_string());
    }
    let item = instances
        .iter_mut()
        .find(|i| i.id == instance_id)
        .ok_or_else(|| format!("Stock instance '{}' not found.", instance_id))?;
    let delta = counted_qty - item.quantity;
    item.quantity = counted_qty;
    item.stocktake_date = Some(date_ymd.to_string());
    push_history(
        history,
        instance_id,
        StockHistoryCode::StockCount,
        delta,
        counted_qty,
        format!("{} (variance {})", notes, delta),
        user,
        ts,
    );
    Ok(delta)
}

pub fn split_stock(
    instances: &mut Vec<StockInstance>,
    history: &mut Vec<StockHistoryEntry>,
    instance_id: &str,
    split_qty: Decimal,
    new_id: String,
    dest_location_id: Option<String>,
    user: &str,
    ts: &str,
) -> Result<String, String> {
    if split_qty <= Decimal::ZERO {
        return Err("Split quantity must be greater than zero.".to_string());
    }
    let idx = instances
        .iter()
        .position(|i| i.id == instance_id)
        .ok_or_else(|| format!("Stock instance '{}' not found.", instance_id))?;
    if instances[idx].is_serialized() {
        return Err("Serialized stock cannot be split.".to_string());
    }
    if split_qty >= instances[idx].quantity {
        return Err("Split quantity must be less than available quantity.".to_string());
    }

    instances[idx].quantity -= split_qty;
    let parent_new_qty = instances[idx].quantity;
    let mut child = instances[idx].clone();
    child.id = new_id.clone();
    child.quantity = split_qty;
    child.created_at = ts.to_string();
    if let Some(loc) = dest_location_id {
        child.location_id = loc;
    }
    instances.push(child);

    push_history(
        history,
        instance_id,
        StockHistoryCode::SplitFromParent,
        -split_qty,
        parent_new_qty,
        format!("Split {} into {}", split_qty, new_id),
        user,
        ts,
    );
    push_history(
        history,
        &new_id,
        StockHistoryCode::SplitChildItem,
        split_qty,
        split_qty,
        format!("Split from parent {}", instance_id),
        user,
        ts,
    );
    Ok(new_id)
}

pub fn move_stock(
    instances: &mut Vec<StockInstance>,
    history: &mut Vec<StockHistoryEntry>,
    instance_id: &str,
    qty: Decimal,
    dest_location_id: &str,
    new_split_id: Option<String>,
    user: &str,
    ts: &str,
) -> Result<String, String> {
    if qty <= Decimal::ZERO {
        return Err("Move quantity must be greater than zero.".to_string());
    }
    let idx = instances
        .iter()
        .position(|i| i.id == instance_id)
        .ok_or_else(|| format!("Stock instance '{}' not found.", instance_id))?;
    if qty > instances[idx].quantity {
        return Err("Move quantity exceeds available stock.".to_string());
    }

    if qty == instances[idx].quantity {
        let old_loc = instances[idx].location_id.clone();
        instances[idx].location_id = dest_location_id.to_string();
        let cur_qty = instances[idx].quantity;
        push_history(
            history,
            instance_id,
            StockHistoryCode::StockMove,
            Decimal::ZERO,
            cur_qty,
            format!("Moved from {} to {}", old_loc, dest_location_id),
            user,
            ts,
        );
        Ok(instance_id.to_string())
    } else {
        let cid = new_split_id
            .unwrap_or_else(|| format!("{}_m_{}", instance_id, chrono::Utc::now().timestamp_millis()));
        split_stock(
            instances,
            history,
            instance_id,
            qty,
            cid.clone(),
            Some(dest_location_id.to_string()),
            user,
            ts,
        )?;
        push_history(
            history,
            &cid,
            StockHistoryCode::StockMove,
            Decimal::ZERO,
            qty,
            format!("Moved partial {} to {}", qty, dest_location_id),
            user,
            ts,
        );
        Ok(cid)
    }
}

pub fn merge_stock(
    instances: &mut Vec<StockInstance>,
    history: &mut Vec<StockHistoryEntry>,
    source_id: &str,
    target_id: &str,
    user: &str,
    ts: &str,
) -> Result<(), String> {
    if source_id == target_id {
        return Err("Cannot merge a stock instance with itself.".to_string());
    }
    let src_idx = instances
        .iter()
        .position(|i| i.id == source_id)
        .ok_or_else(|| format!("Source '{}' not found.", source_id))?;
    let tgt_idx = instances
        .iter()
        .position(|i| i.id == target_id)
        .ok_or_else(|| format!("Target '{}' not found.", target_id))?;

    let src = &instances[src_idx];
    let tgt = &instances[tgt_idx];
    if src.is_serialized() || tgt.is_serialized() {
        return Err("Serialized stock items cannot be merged.".to_string());
    }
    if src.part_id != tgt.part_id
        || src.location_id != tgt.location_id
        || src.status != tgt.status
        || src.batch != tgt.batch
    {
        return Err(
            "Only compatible non-serialized items (same part, location, status, and batch) can be merged."
                .to_string(),
        );
    }

    let moved_qty = src.quantity;
    instances[tgt_idx].quantity += moved_qty;
    let new_qty = instances[tgt_idx].quantity;
    instances.remove(src_idx);

    push_history(
        history,
        target_id,
        StockHistoryCode::MergeItem,
        moved_qty,
        new_qty,
        format!("Merged {} units from {}", moved_qty, source_id),
        user,
        ts,
    );
    Ok(())
}

pub fn serialize_stock(
    instances: &mut Vec<StockInstance>,
    history: &mut Vec<StockHistoryEntry>,
    bulk_instance_id: &str,
    serials: &[String],
    id_prefix: &str,
    user: &str,
    ts: &str,
) -> Result<Vec<String>, String> {
    if serials.is_empty() {
        return Err("Provide at least one serial number.".to_string());
    }
    let bulk_idx = instances
        .iter()
        .position(|i| i.id == bulk_instance_id)
        .ok_or_else(|| format!("Stock instance '{}' not found.", bulk_instance_id))?;
    if instances[bulk_idx].is_serialized() {
        return Err("Source stock instance is already serialized.".to_string());
    }
    let count_dec = Decimal::from(serials.len() as u64);
    if instances[bulk_idx].quantity < count_dec {
        return Err(format!(
            "Not enough bulk quantity ({}) to serialize {} units.",
            instances[bulk_idx].quantity,
            serials.len()
        ));
    }

    let part_id = instances[bulk_idx].part_id.clone();
    let mut seen = HashSet::new();
    for s in serials {
        let sn = s.trim();
        if sn.is_empty() {
            return Err("Serial numbers cannot be blank.".to_string());
        }
        if !seen.insert(sn.to_string()) {
            return Err(format!("Duplicate serial number in batch: '{}'.", sn));
        }
        let exists = instances
            .iter()
            .any(|i| i.part_id == part_id && i.serial.as_deref() == Some(sn));
        if exists {
            return Err(format!(
                "Serial number '{}' already exists for part '{}'.",
                sn, part_id
            ));
        }
    }

    instances[bulk_idx].quantity -= count_dec;
    let remaining = instances[bulk_idx].quantity;
    let template = instances[bulk_idx].clone();
    let mut created_ids = Vec::with_capacity(serials.len());

    for (i, s) in serials.iter().enumerate() {
        let sn = s.trim().to_string();
        let new_id = format!("{}_{}_{}", id_prefix, i + 1, sn);
        let mut child = template.clone();
        child.id = new_id.clone();
        child.serial = Some(sn.clone());
        child.quantity = Decimal::ONE;
        child.created_at = ts.to_string();
        instances.push(child);
        push_history(
            history,
            &new_id,
            StockHistoryCode::Serialized,
            Decimal::ONE,
            Decimal::ONE,
            format!("Serialized S/N {} from {}", sn, bulk_instance_id),
            user,
            ts,
        );
        created_ids.push(new_id);
    }

    push_history(
        history,
        bulk_instance_id,
        StockHistoryCode::Serialized,
        -count_dec,
        remaining,
        format!("Serialized {} units", serials.len()),
        user,
        ts,
    );
    Ok(created_ids)
}

pub fn install_into_assembly(
    instances: &mut [StockInstance],
    history: &mut Vec<StockHistoryEntry>,
    child_instance_id: &str,
    parent_assembly_id: &str,
    user: &str,
    ts: &str,
) -> Result<(), String> {
    if child_instance_id == parent_assembly_id {
        return Err("Cannot install a stock unit into itself.".to_string());
    }
    if !instances.iter().any(|i| i.id == parent_assembly_id) {
        return Err(format!("Parent assembly '{}' not found.", parent_assembly_id));
    }
    let child = instances
        .iter_mut()
        .find(|i| i.id == child_instance_id)
        .ok_or_else(|| format!("Child instance '{}' not found.", child_instance_id))?;
    if child.belongs_to_instance_id.is_some() {
        return Err("Component is already installed in another assembly.".to_string());
    }
    child.belongs_to_instance_id = Some(parent_assembly_id.to_string());
    let qty = child.quantity;
    push_history(
        history,
        child_instance_id,
        StockHistoryCode::Installed,
        Decimal::ZERO,
        qty,
        format!("Installed into assembly {}", parent_assembly_id),
        user,
        ts,
    );
    Ok(())
}

pub fn uninstall_from_assembly(
    instances: &mut [StockInstance],
    history: &mut Vec<StockHistoryEntry>,
    child_instance_id: &str,
    dest_location_id: &str,
    user: &str,
    ts: &str,
) -> Result<(), String> {
    let child = instances
        .iter_mut()
        .find(|i| i.id == child_instance_id)
        .ok_or_else(|| format!("Child instance '{}' not found.", child_instance_id))?;
    let prev = child
        .belongs_to_instance_id
        .take()
        .ok_or_else(|| "Component is not currently installed in any assembly.".to_string())?;
    child.location_id = dest_location_id.to_string();
    let qty = child.quantity;
    push_history(
        history,
        child_instance_id,
        StockHistoryCode::Uninstalled,
        Decimal::ZERO,
        qty,
        format!("Uninstalled from {} to {}", prev, dest_location_id),
        user,
        ts,
    );
    Ok(())
}

pub fn record_test_result(
    instances: &mut [StockInstance],
    history: &mut Vec<StockHistoryEntry>,
    instance_id: &str,
    result: StockTestResult,
) -> Result<(), String> {
    let item = instances
        .iter_mut()
        .find(|i| i.id == instance_id)
        .ok_or_else(|| format!("Stock instance '{}' not found.", instance_id))?;
    let qty = item.quantity;
    let note = format!(
        "QC '{}': {} ({})",
        result.test_name,
        if result.passed { "PASS" } else { "FAIL" },
        result.value
    );
    let user = result.user.clone();
    let ts = result.timestamp_utc.clone();
    item.test_results.push(result);
    push_history(
        history,
        instance_id,
        StockHistoryCode::TestResult,
        Decimal::ZERO,
        qty,
        note,
        &user,
        &ts,
    );
    Ok(())
}
