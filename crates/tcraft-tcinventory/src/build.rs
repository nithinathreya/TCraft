//! Build Orders, FEFO/FIFO Auto-Allocation, QC Gates & Exact Unit Costing.

use crate::part::{BomLine, PartTestTemplate};
use crate::stock::{install_into_assembly, take_stock, StockHistoryEntry, StockInstance, StockStatus};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum BuildStatus {
    Pending = 10,
    Production = 20,
    OnHold = 25,
    Cancelled = 30,
    Complete = 40,
}

impl Default for BuildStatus {
    fn default() -> Self {
        Self::Pending
    }
}

impl BuildStatus {
    pub fn code(self) -> i32 {
        self as i32
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Production => "In Production",
            Self::OnHold => "On Hold",
            Self::Cancelled => "Cancelled",
            Self::Complete => "Complete",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BuildOrder {
    pub id: String,
    pub reference: String,
    pub part_id: String,
    pub parent_build_id: Option<String>,
    pub destination_location_id: String,
    pub quantity: Decimal,
    pub completed: Decimal,
    pub overhead_cost: Decimal,
    pub status: BuildStatus,
    pub created_at: String,
    pub target_date: String,
    pub notes: String,
}

impl Default for BuildOrder {
    fn default() -> Self {
        Self {
            id: String::new(),
            reference: String::new(),
            part_id: String::new(),
            parent_build_id: None,
            destination_location_id: String::new(),
            quantity: Decimal::ONE,
            completed: Decimal::ZERO,
            overhead_cost: Decimal::ZERO,
            status: BuildStatus::Pending,
            created_at: String::new(),
            target_date: String::new(),
            notes: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BuildLine {
    pub id: String,
    pub build_id: String,
    pub bom_line_id: String,
    pub sub_part_id: String,
    pub required_qty: Decimal,
    pub allocated_qty: Decimal,
    pub consumed_qty: Decimal,
    pub consumable: bool,
}

impl Default for BuildLine {
    fn default() -> Self {
        Self {
            id: String::new(),
            build_id: String::new(),
            bom_line_id: String::new(),
            sub_part_id: String::new(),
            required_qty: Decimal::ZERO,
            allocated_qty: Decimal::ZERO,
            consumed_qty: Decimal::ZERO,
            consumable: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BuildAllocation {
    pub id: String,
    pub build_id: String,
    pub build_line_id: String,
    pub stock_instance_id: String,
    pub quantity: Decimal,
    pub install_into_output_id: Option<String>,
}

impl Default for BuildAllocation {
    fn default() -> Self {
        Self {
            id: String::new(),
            build_id: String::new(),
            build_line_id: String::new(),
            stock_instance_id: String::new(),
            quantity: Decimal::ZERO,
            install_into_output_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildAccountingPosting {
    pub build_id: String,
    pub reference: String,
    pub finished_part_id: String,
    pub output_qty: Decimal,
    pub raw_material_cost: Decimal,
    pub overhead_cost: Decimal,
    pub unit_cost: Decimal,
}

/// Expands a target part's BOM into `BuildOrder` + `Vec<BuildLine>`.
pub fn create_build_order(
    build: BuildOrder,
    boms: &[BomLine],
) -> (BuildOrder, Vec<BuildLine>) {
    let lines = boms
        .iter()
        .filter(|b| b.parent_part_id == build.part_id)
        .enumerate()
        .map(|(i, b)| BuildLine {
            id: format!("{}_bl_{}", build.id, i + 1),
            build_id: build.id.clone(),
            bom_line_id: b.id.clone(),
            sub_part_id: b.sub_part_id.clone(),
            required_qty: (b.effective_qty_per_unit() * build.quantity).round_dp(4),
            allocated_qty: Decimal::ZERO,
            consumed_qty: Decimal::ZERO,
            consumable: b.consumable,
        })
        .collect();
    (build, lines)
}

/// Auto-allocates available stock **FEFO (earliest expiry first)** then **FIFO (oldest created_at first)**,
/// strictly excluding expired, quarantined, damaged-unusable, installed, or reserved stock.
pub fn auto_allocate_build(
    build_id: &str,
    build_lines: &mut [BuildLine],
    allocations: &mut Vec<BuildAllocation>,
    boms: &[BomLine],
    instances: &[StockInstance],
    today_ymd: &str,
) -> Vec<(String, Decimal)> {
    let mut shortages = Vec::new();

    for line in build_lines.iter_mut().filter(|l| l.build_id == build_id && !l.consumable) {
        let mut needed = (line.required_qty - line.allocated_qty).max(Decimal::ZERO);
        if needed <= Decimal::ZERO {
            continue;
        }

        let mut allowed_parts = vec![line.sub_part_id.clone()];
        if let Some(bom) = boms.iter().find(|b| b.id == line.bom_line_id) {
            for sub in &bom.substitutes {
                allowed_parts.push(sub.part_id.clone());
            }
        }

        let mut candidates: Vec<&StockInstance> = instances
            .iter()
            .filter(|i| {
                allowed_parts.contains(&i.part_id)
                    && i.is_in_stock()
                    && i.status != StockStatus::Quarantined
                    && !i.is_expired(today_ymd)
            })
            .collect();

        // FEFO first (missing expiry treated as far future), then FIFO
        candidates.sort_by(|a, b| {
            let ea = a.expiry_date.as_deref().unwrap_or("9999-12-31");
            let eb = b.expiry_date.as_deref().unwrap_or("9999-12-31");
            ea.cmp(eb).then_with(|| a.created_at.cmp(&b.created_at))
        });

        for inst in candidates {
            if needed <= Decimal::ZERO {
                break;
            }
            let already_alloc: Decimal = allocations
                .iter()
                .filter(|a| a.stock_instance_id == inst.id)
                .map(|a| a.quantity)
                .sum();
            let free = (inst.quantity - already_alloc).max(Decimal::ZERO);
            if free <= Decimal::ZERO {
                continue;
            }
            let take = free.min(needed);
            allocations.push(BuildAllocation {
                id: format!("ba_{}_{}", build_id, allocations.len() + 1),
                build_id: build_id.to_string(),
                build_line_id: line.id.clone(),
                stock_instance_id: inst.id.clone(),
                quantity: take,
                install_into_output_id: None,
            });
            line.allocated_qty += take;
            needed -= take;
        }

        if needed > Decimal::ZERO {
            shortages.push((line.sub_part_id.clone(), needed));
        }
    }

    shortages
}

/// Completes a build output: enforces required QC test templates (unless `skip_qc`),
/// consumes allocated stock, mints finished goods `StockInstance` with exact unit cost,
/// and returns a `BuildAccountingPosting` for TCraft's `VoucherType::StockJournal`.
pub fn complete_build_output(
    build: &mut BuildOrder,
    build_lines: &mut [BuildLine],
    allocations: &mut Vec<BuildAllocation>,
    instances: &mut Vec<StockInstance>,
    history: &mut Vec<StockHistoryEntry>,
    test_templates: &[PartTestTemplate],
    output_instance_id: String,
    output_qty: Decimal,
    output_batch: String,
    skip_qc: bool,
    user: &str,
    ts: &str,
) -> Result<BuildAccountingPosting, String> {
    if output_qty <= Decimal::ZERO {
        return Err("Output quantity must be greater than zero.".to_string());
    }
    if build.status == BuildStatus::Cancelled || build.status == BuildStatus::Complete {
        return Err(format!("Cannot complete output on {} build.", build.status.label()));
    }

    // QC Gate: verify every required PartTestTemplate has a latest passing StockTestResult
    if !skip_qc {
        let required_tests: Vec<&PartTestTemplate> = test_templates
            .iter()
            .filter(|t| t.part_id == build.part_id && t.required)
            .collect();
        if !required_tests.is_empty() {
            let output_results = instances
                .iter()
                .find(|i| i.id == output_instance_id)
                .map(|i| i.test_results.as_slice())
                .unwrap_or(&[]);
            for req in required_tests {
                let passed = output_results
                    .iter()
                    .rev()
                    .find(|r| r.test_name == req.test_name)
                    .map(|r| r.passed)
                    .unwrap_or(false);
                if !passed {
                    return Err(format!(
                        "QC Gate blocked: required test '{}' has not passed on output '{}'.",
                        req.test_name, output_instance_id
                    ));
                }
            }
        }
    }

    // Consume allocations belonging to this build
    let mut material_cost = Decimal::ZERO;
    let build_allocs: Vec<BuildAllocation> = allocations
        .iter()
        .filter(|a| a.build_id == build.id)
        .cloned()
        .collect();

    for alloc in &build_allocs {
        if let Some(inst) = instances.iter().find(|i| i.id == alloc.stock_instance_id) {
            material_cost += alloc.quantity * inst.unit_purchase_price;
            if inst.is_serialized() && alloc.install_into_output_id.is_some() {
                install_into_assembly(
                    instances,
                    history,
                    &alloc.stock_instance_id,
                    &output_instance_id,
                    user,
                    ts,
                )?;
            } else {
                take_stock(
                    instances,
                    history,
                    &alloc.stock_instance_id,
                    alloc.quantity,
                    &format!("Consumed by Build {}", build.reference),
                    user,
                    ts,
                )?;
            }
        }
        if let Some(line) = build_lines.iter_mut().find(|l| l.id == alloc.build_line_id) {
            line.consumed_qty += alloc.quantity;
        }
    }
    allocations.retain(|a| a.build_id != build.id);

    let unit_cost = ((material_cost + build.overhead_cost) / output_qty).round_dp(4);

    if let Some(existing) = instances.iter_mut().find(|i| i.id == output_instance_id) {
        existing.status = StockStatus::Ok;
        existing.location_id = build.destination_location_id.clone();
        existing.quantity = output_qty;
        existing.unit_purchase_price = unit_cost;
        if !output_batch.trim().is_empty() {
            existing.batch = output_batch;
        }
    } else {
        instances.push(StockInstance {
            id: output_instance_id,
            part_id: build.part_id.clone(),
            location_id: build.destination_location_id.clone(),
            serial: None,
            batch: output_batch,
            quantity: output_qty,
            status: StockStatus::Ok,
            unit_purchase_price: unit_cost,
            expiry_date: None,
            stocktake_date: None,
            created_at: ts.to_string(),
            belongs_to_instance_id: None,
            sales_order_id: None,
            purchase_order_id: None,
            notes: format!("Built from {}", build.reference),
            test_results: Vec::new(),
        });
    }

    build.completed += output_qty;
    if build.status == BuildStatus::Pending {
        build.status = BuildStatus::Production;
    }

    Ok(BuildAccountingPosting {
        build_id: build.id.clone(),
        reference: build.reference.clone(),
        finished_part_id: build.part_id.clone(),
        output_qty,
        raw_material_cost: material_cost.round_dp(2),
        overhead_cost: build.overhead_cost.round_dp(2),
        unit_cost,
    })
}

pub fn finish_build(build: &mut BuildOrder, all_builds: &[BuildOrder]) -> Result<(), String> {
    let has_open_child = all_builds.iter().any(|b| {
        b.parent_build_id.as_deref() == Some(build.id.as_str())
            && !matches!(b.status, BuildStatus::Complete | BuildStatus::Cancelled)
    });
    if has_open_child {
        return Err("Cannot finish build while open child sub-builds remain.".to_string());
    }
    build.status = BuildStatus::Complete;
    Ok(())
}
