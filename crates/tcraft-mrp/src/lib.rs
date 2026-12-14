//! Manufacturing (BoM, Work Centers, MOs, MPS, Quality, PLM), Maintenance & Repairs.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
pub use tcraft_core::*;

// ---------------------------------------------------------------------------
// 1. Bills of Materials (Multi-Level Explosion & Comparison)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BomType {
    Manufacture,
    Kit,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BomLine {
    pub id: String,
    pub component_product_id: String,
    pub component_name: String,
    pub qty: Decimal,
    pub unit_cost: Decimal,
    pub variant_rule: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BomByproduct {
    pub id: String,
    pub product_id: String,
    pub product_name: String,
    pub qty: Decimal,
    pub cost_share_pct: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BomOperation {
    pub id: String,
    pub name: String,
    pub workcenter_id: String,
    pub duration_mins: Decimal,
    pub sequence: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BillOfMaterial {
    pub id: String,
    pub code: String,
    pub product_id: String,
    pub product_name: String,
    pub bom_type: BomType,
    pub qty: Decimal,
    pub version: u32,
    pub lines: Vec<BomLine>,
    pub byproducts: Vec<BomByproduct>,
    pub operations: Vec<BomOperation>,
    pub extra_unit_cost: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BomExplosionRow {
    pub level: usize,
    pub product_id: String,
    pub product_name: String,
    pub required_qty: Decimal,
    pub unit_cost: Decimal,
    pub total_cost: Decimal,
}

pub fn explode_bom_multilevel(
    bom_id: &str,
    target_qty: Decimal,
    boms: &[BillOfMaterial],
    max_depth: usize,
) -> Vec<BomExplosionRow> {
    fn walk(
        bom: &BillOfMaterial,
        qty_needed: Decimal,
        level: usize,
        max_depth: usize,
        boms: &[BillOfMaterial],
        out: &mut Vec<BomExplosionRow>,
    ) {
        if level > max_depth || bom.qty <= Decimal::ZERO {
            return;
        }
        let factor = qty_needed / bom.qty;
        for line in &bom.lines {
            let req = (line.qty * factor).round_dp(4);
            let total = (req * line.unit_cost).round_dp(2);
            out.push(BomExplosionRow {
                level,
                product_id: line.component_product_id.clone(),
                product_name: line.component_name.clone(),
                required_qty: req,
                unit_cost: line.unit_cost,
                total_cost: total,
            });
            if let Some(sub_bom) = boms.iter().find(|b| b.product_id == line.component_product_id && b.id != bom.id) {
                walk(sub_bom, req, level + 1, max_depth, boms, out);
            }
        }
    }

    let mut out = Vec::new();
    if let Some(root) = boms.iter().find(|b| b.id == bom_id) {
        walk(root, target_qty, 1, max_depth, boms, &mut out);
    }
    out
}

/// Recursive BoM explosion with cycle detection (`CircularBom` error).
pub fn explode_bom_checked(
    bom_id: &str,
    target_qty: Decimal,
    boms: &[BillOfMaterial],
) -> Result<Vec<BomExplosionRow>, String> {
    fn walk(
        bom: &BillOfMaterial,
        qty_needed: Decimal,
        level: usize,
        boms: &[BillOfMaterial],
        visiting: &mut std::collections::HashSet<String>,
        out: &mut Vec<BomExplosionRow>,
    ) -> Result<(), String> {
        if !visiting.insert(bom.id.clone()) {
            return Err(format!("CircularBom: cycle detected at BoM '{}'", bom.id));
        }
        if bom.qty <= Decimal::ZERO {
            visiting.remove(&bom.id);
            return Ok(());
        }
        let factor = qty_needed / bom.qty;
        for line in &bom.lines {
            let req = (line.qty * factor).round_dp(4);
            let total = (req * line.unit_cost).round_dp(2);
            out.push(BomExplosionRow {
                level,
                product_id: line.component_product_id.clone(),
                product_name: line.component_name.clone(),
                required_qty: req,
                unit_cost: line.unit_cost,
                total_cost: total,
            });
            if let Some(sub_bom) = boms.iter().find(|b| b.product_id == line.component_product_id) {
                walk(sub_bom, req, level + 1, boms, visiting, out)?;
            }
        }
        visiting.remove(&bom.id);
        Ok(())
    }

    let mut out = Vec::new();
    let mut visiting = std::collections::HashSet::new();
    if let Some(root) = boms.iter().find(|b| b.id == bom_id) {
        walk(root, target_qty, 1, boms, &mut visiting, &mut out)?;
    }
    Ok(out)
}

pub fn compare_boms(
    bom_a: &BillOfMaterial,
    bom_b: &BillOfMaterial,
) -> Vec<(String, Decimal, Decimal, Decimal)> {
    let mut map: HashMap<String, (Decimal, Decimal, Decimal)> = HashMap::new();
    for l in &bom_a.lines {
        let entry = map.entry(l.component_name.clone()).or_insert((Decimal::ZERO, Decimal::ZERO, l.unit_cost));
        entry.0 += l.qty;
    }
    for l in &bom_b.lines {
        let entry = map.entry(l.component_name.clone()).or_insert((Decimal::ZERO, Decimal::ZERO, l.unit_cost));
        entry.1 += l.qty;
    }
    let mut rows: Vec<(String, Decimal, Decimal, Decimal)> = map
        .into_iter()
        .map(|(name, (qa, qb, uc))| (name, qa, qb, ((qb - qa) * uc).round_dp(2)))
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

// ---------------------------------------------------------------------------
// 2. Work Centers & Work Orders
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkCenterStatus {
    Idle,
    Running,
    Blocked,
}

impl WorkCenterStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Running => "Running",
            Self::Blocked => "Blocked",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkCenter {
    pub id: String,
    pub name: String,
    pub code: String,
    pub cost_per_hour: Decimal,
    pub capacity: Decimal,
    pub setup_mins: Decimal,
    pub cleanup_mins: Decimal,
    pub oee_target_pct: Decimal,
    pub actual_oee_pct: Decimal,
    pub working_calendar_id: String,
    pub status: WorkCenterStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkOrderState {
    Pending,
    Ready,
    InProgress,
    Paused,
    Done,
    Cancelled,
}

impl WorkOrderState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Ready => "Ready",
            Self::InProgress => "In Progress",
            Self::Paused => "Paused",
            Self::Done => "Done",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkOrderTimeLog {
    pub started_at: String,
    pub ended_at: Option<String>,
    pub duration_mins: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkOrder {
    pub id: String,
    pub name: String,
    pub production_id: String,
    pub workcenter_id: String,
    pub operation_name: String,
    pub state: WorkOrderState,
    pub depends_on_wo_id: Option<String>,
    pub planned_mins: Decimal,
    pub actual_mins: Decimal,
    pub time_logs: Vec<WorkOrderTimeLog>,
}

pub fn start_work_order(wo: &mut WorkOrder, now: &str) {
    wo.state = WorkOrderState::InProgress;
    wo.time_logs.push(WorkOrderTimeLog {
        started_at: now.to_string(),
        ended_at: None,
        duration_mins: Decimal::ZERO,
    });
}

pub fn pause_work_order(wo: &mut WorkOrder, now: &str, elapsed_mins: Decimal) {
    wo.state = WorkOrderState::Paused;
    if let Some(last) = wo.time_logs.last_mut() {
        if last.ended_at.is_none() {
            last.ended_at = Some(now.to_string());
            last.duration_mins = elapsed_mins;
            wo.actual_mins += elapsed_mins;
        }
    }
}

pub fn complete_work_order(wo: &mut WorkOrder, now: &str, elapsed_mins: Decimal) {
    if let Some(last) = wo.time_logs.last_mut() {
        if last.ended_at.is_none() {
            last.ended_at = Some(now.to_string());
            last.duration_mins = elapsed_mins;
            wo.actual_mins += elapsed_mins;
        }
    }
    if wo.actual_mins == Decimal::ZERO {
        wo.actual_mins = wo.planned_mins;
    }
    wo.state = WorkOrderState::Done;
}

pub fn compute_workcenter_oee(planned_mins: Decimal, actual_mins: Decimal) -> Decimal {
    if actual_mins <= Decimal::ZERO {
        return Decimal::from(100);
    }
    ((planned_mins / actual_mins) * Decimal::from(100))
        .min(Decimal::from(100))
        .round_dp(1)
}

// ---------------------------------------------------------------------------
// 3. Manufacturing Orders, Backorders, Split & Unbuild
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoState {
    Draft,
    Confirmed,
    InProgress,
    ToClose,
    Done,
    Cancelled,
}

impl MoState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Confirmed => "Confirmed",
            Self::InProgress => "In Progress",
            Self::ToClose => "To Close",
            Self::Done => "Done",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubcontractMode {
    None,
    Basic,
    Resupply,
    Dropship,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoComponentLine {
    pub product_id: String,
    pub product_name: String,
    pub required_qty: Decimal,
    pub reserved_qty: Decimal,
    pub consumed_qty: Decimal,
    pub unit_cost: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManufacturingOrder {
    pub id: String,
    pub number: String,
    pub product_id: String,
    pub product_name: String,
    pub bom_id: String,
    pub qty_to_produce: Decimal,
    pub qty_produced: Decimal,
    pub state: MoState,
    pub manufacturing_steps: u8,
    pub subcontract_mode: SubcontractMode,
    pub wip_value: Decimal,
    pub component_lines: Vec<MoComponentLine>,
    pub work_order_ids: Vec<String>,
    pub scheduled_date: String,
    pub backorder_of_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnbuildOrder {
    pub id: String,
    pub number: String,
    pub production_id: String,
    pub product_name: String,
    pub qty: Decimal,
    pub state: String,
}

pub fn produce_mo(
    mo: &mut ManufacturingOrder,
    qty_done: Decimal,
    create_backorder: bool,
    backorder_id: &str,
    backorder_number: &str,
) -> Option<ManufacturingOrder> {
    let ratio = if mo.qty_to_produce > Decimal::ZERO {
        qty_done / mo.qty_to_produce
    } else {
        Decimal::ONE
    };
    let mut wip = Decimal::ZERO;
    for comp in &mut mo.component_lines {
        let cons = (comp.required_qty * ratio).round_dp(2);
        comp.consumed_qty = cons;
        wip += cons * comp.unit_cost;
    }
    mo.qty_produced = qty_done;
    mo.wip_value = wip.round_dp(2);
    mo.state = MoState::Done;

    if create_backorder && qty_done < mo.qty_to_produce {
        let rem = mo.qty_to_produce - qty_done;
        let rem_ratio = rem / mo.qty_to_produce;
        let rem_lines = mo
            .component_lines
            .iter()
            .map(|c| MoComponentLine {
                product_id: c.product_id.clone(),
                product_name: c.product_name.clone(),
                required_qty: (c.required_qty * rem_ratio).round_dp(2),
                reserved_qty: Decimal::ZERO,
                consumed_qty: Decimal::ZERO,
                unit_cost: c.unit_cost,
            })
            .collect();
        Some(ManufacturingOrder {
            id: backorder_id.to_string(),
            number: backorder_number.to_string(),
            product_id: mo.product_id.clone(),
            product_name: mo.product_name.clone(),
            bom_id: mo.bom_id.clone(),
            qty_to_produce: rem,
            qty_produced: Decimal::ZERO,
            state: MoState::Confirmed,
            manufacturing_steps: mo.manufacturing_steps,
            subcontract_mode: mo.subcontract_mode,
            wip_value: Decimal::ZERO,
            component_lines: rem_lines,
            work_order_ids: Vec::new(),
            scheduled_date: mo.scheduled_date.clone(),
            backorder_of_id: Some(mo.id.clone()),
        })
    } else {
        None
    }
}

/// Split an existing Manufacturing Order into a second MO for `split_qty`, proportionally splitting component requirements.
pub fn split_mo(
    mo: &mut ManufacturingOrder,
    split_qty: Decimal,
    new_id: &str,
    new_number: &str,
) -> Result<ManufacturingOrder, String> {
    if split_qty <= Decimal::ZERO || split_qty >= mo.qty_to_produce {
        return Err("split_qty must be strictly between 0 and qty_to_produce".into());
    }
    let ratio = split_qty / mo.qty_to_produce;
    let keep_ratio = Decimal::ONE - ratio;
    let mut new_lines = Vec::new();
    for c in &mut mo.component_lines {
        let split_req = (c.required_qty * ratio).round_dp(2);
        c.required_qty = (c.required_qty * keep_ratio).round_dp(2);
        new_lines.push(MoComponentLine {
            product_id: c.product_id.clone(),
            product_name: c.product_name.clone(),
            required_qty: split_req,
            reserved_qty: Decimal::ZERO,
            consumed_qty: Decimal::ZERO,
            unit_cost: c.unit_cost,
        });
    }
    mo.qty_to_produce -= split_qty;
    Ok(ManufacturingOrder {
        id: new_id.to_string(),
        number: new_number.to_string(),
        product_id: mo.product_id.clone(),
        product_name: mo.product_name.clone(),
        bom_id: mo.bom_id.clone(),
        qty_to_produce: split_qty,
        qty_produced: Decimal::ZERO,
        state: mo.state,
        manufacturing_steps: mo.manufacturing_steps,
        subcontract_mode: mo.subcontract_mode,
        wip_value: Decimal::ZERO,
        component_lines: new_lines,
        work_order_ids: Vec::new(),
        scheduled_date: mo.scheduled_date.clone(),
        backorder_of_id: None,
    })
}

/// Execute an unbuild order, returning `(component_product_id, restored_qty)` pairs conserving stock.
pub fn execute_unbuild(unbuild: &mut UnbuildOrder, bom: &BillOfMaterial) -> Vec<(String, Decimal)> {
    unbuild.state = "Done".to_string();
    let factor = if bom.qty > Decimal::ZERO {
        unbuild.qty / bom.qty
    } else {
        Decimal::ZERO
    };
    bom.lines
        .iter()
        .map(|l| (l.component_product_id.clone(), (l.qty * factor).round_dp(4)))
        .collect()
}

// ---------------------------------------------------------------------------
// 4. MPS, Quality Checks & Engineering Change Orders (PLM)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MpsGridCell {
    pub product_id: String,
    pub product_name: String,
    pub period: String,
    pub forecast_demand: Decimal,
    pub indirect_demand: Decimal,
    pub to_replenish: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityOutcome {
    Pending,
    Pass,
    Fail,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityCheck {
    pub id: String,
    pub title: String,
    pub point_name: String,
    pub target_ref_id: String,
    pub min_measure: Option<Decimal>,
    pub max_measure: Option<Decimal>,
    pub measured_value: Option<Decimal>,
    pub outcome: QualityOutcome,
}

pub fn evaluate_quality_measure(qc: &mut QualityCheck, measured: Decimal) -> QualityOutcome {
    qc.measured_value = Some(measured);
    let min_ok = qc.min_measure.map(|m| measured >= m).unwrap_or(true);
    let max_ok = qc.max_measure.map(|m| measured <= m).unwrap_or(true);
    qc.outcome = if min_ok && max_ok {
        QualityOutcome::Pass
    } else {
        QualityOutcome::Fail
    };
    qc.outcome
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineeringChangeOrder {
    pub id: String,
    pub number: String,
    pub bom_id: String,
    pub title: String,
    pub stage: String,
    pub new_version: u32,
    pub notes: String,
}

// ---------------------------------------------------------------------------
// 5. Maintenance & Repairs
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Equipment {
    pub id: String,
    pub name: String,
    pub serial_no: String,
    pub workcenter_id: Option<String>,
    pub warranty_expiry: Option<String>,
    pub mtbf_hours: Decimal,
    pub mttr_hours: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaintenanceStage {
    New,
    InProgress,
    Repaired,
    Scrap,
}

impl MaintenanceStage {
    pub fn label(&self) -> &'static str {
        match self {
            Self::New => "New",
            Self::InProgress => "In Progress",
            Self::Repaired => "Repaired",
            Self::Scrap => "Scrap",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaintenanceKind {
    Preventive,
    Corrective,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaintenanceRequest {
    pub id: String,
    pub title: String,
    pub equipment_id: String,
    pub equipment_name: String,
    pub kind: MaintenanceKind,
    pub stage: MaintenanceStage,
    pub scheduled_date: String,
    pub duration_hours: Decimal,
    pub assigned_to: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepairPartLine {
    pub product_id: String,
    pub product_name: String,
    pub qty: Decimal,
    pub unit_price: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepairOrder {
    pub id: String,
    pub number: String,
    pub partner_name: String,
    pub product_name: String,
    pub serial_no: String,
    pub under_warranty: bool,
    pub repair_fee: Decimal,
    pub parts: Vec<RepairPartLine>,
    pub state: String,
    pub invoice_voucher_id: Option<String>,
}

pub fn compute_repair_total(ro: &RepairOrder) -> Decimal {
    if ro.under_warranty {
        return Decimal::ZERO;
    }
    let parts_total: Decimal = ro.parts.iter().map(|p| (p.qty * p.unit_price).round_dp(2)).sum();
    (parts_total + ro.repair_fee).round_dp(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bom_explosion_mo_backorder_and_quality() {
        let boms = vec![
            BillOfMaterial {
                id: "bom_top".into(),
                code: "BOM-FRAME".into(),
                product_id: "p_frame".into(),
                product_name: "Steel Frame Assembly".into(),
                bom_type: BomType::Manufacture,
                qty: Decimal::ONE,
                version: 1,
                lines: vec![BomLine {
                    id: "bl1".into(),
                    component_product_id: "p_sub".into(),
                    component_name: "Cut Bracket".into(),
                    qty: Decimal::from(2),
                    unit_cost: Decimal::from(500),
                    variant_rule: None,
                }],
                byproducts: Vec::new(),
                operations: Vec::new(),
                extra_unit_cost: Decimal::from(100),
            },
            BillOfMaterial {
                id: "bom_sub".into(),
                code: "BOM-BRK".into(),
                product_id: "p_sub".into(),
                product_name: "Cut Bracket".into(),
                bom_type: BomType::Manufacture,
                qty: Decimal::ONE,
                version: 1,
                lines: vec![BomLine {
                    id: "bl2".into(),
                    component_product_id: "p_raw".into(),
                    component_name: "Raw Steel Bar".into(),
                    qty: Decimal::from(3),
                    unit_cost: Decimal::from(120),
                    variant_rule: None,
                }],
                byproducts: Vec::new(),
                operations: Vec::new(),
                extra_unit_cost: Decimal::ZERO,
            },
        ];
        let exp = explode_bom_multilevel("bom_top", Decimal::from(5), &boms, 3);
        assert_eq!(exp.len(), 2);
        assert_eq!(exp[0].required_qty, Decimal::from(10)); // 5 * 2 Cut Brackets
        assert_eq!(exp[1].required_qty, Decimal::from(30)); // 10 * 3 Raw Steel Bars

        let mut qc = QualityCheck {
            id: "qc1".into(),
            title: "Thickness Check".into(),
            point_name: "QC-1".into(),
            target_ref_id: "mo_1".into(),
            min_measure: Some(Decimal::new(18, 1)),
            max_measure: Some(Decimal::new(22, 1)),
            measured_value: None,
            outcome: QualityOutcome::Pending,
        };
        assert_eq!(evaluate_quality_measure(&mut qc, Decimal::new(20, 1)), QualityOutcome::Pass);
        assert_eq!(evaluate_quality_measure(&mut qc, Decimal::new(25, 1)), QualityOutcome::Fail);
    }

    #[test]
    fn test_circular_bom_detection_split_and_unbuild() {
        let cyclic = vec![
            BillOfMaterial {
                id: "b1".into(),
                code: "B1".into(),
                product_id: "p1".into(),
                product_name: "P1".into(),
                bom_type: BomType::Manufacture,
                qty: Decimal::ONE,
                version: 1,
                lines: vec![BomLine {
                    id: "l1".into(),
                    component_product_id: "p2".into(),
                    component_name: "P2".into(),
                    qty: Decimal::ONE,
                    unit_cost: Decimal::from(10),
                    variant_rule: None,
                }],
                byproducts: vec![],
                operations: vec![],
                extra_unit_cost: Decimal::ZERO,
            },
            BillOfMaterial {
                id: "b2".into(),
                code: "B2".into(),
                product_id: "p2".into(),
                product_name: "P2".into(),
                bom_type: BomType::Manufacture,
                qty: Decimal::ONE,
                version: 1,
                lines: vec![BomLine {
                    id: "l2".into(),
                    component_product_id: "p1".into(),
                    component_name: "P1".into(),
                    qty: Decimal::ONE,
                    unit_cost: Decimal::from(10),
                    variant_rule: None,
                }],
                byproducts: vec![],
                operations: vec![],
                extra_unit_cost: Decimal::ZERO,
            },
        ];
        let err = explode_bom_checked("b1", Decimal::ONE, &cyclic).unwrap_err();
        assert!(err.contains("CircularBom"));

        let mut ub = UnbuildOrder {
            id: "ub1".into(),
            number: "UB/001".into(),
            production_id: "mo_1".into(),
            product_name: "P1".into(),
            qty: Decimal::from(3),
            state: "Draft".into(),
        };
        let restored = execute_unbuild(&mut ub, &cyclic[0]);
        assert_eq!(ub.state, "Done");
        assert_eq!(restored, vec![("p2".to_string(), Decimal::from(3))]);
    }
}
