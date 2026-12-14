//! Phase 5 Manufacturing, Maintenance & Repairs Screens:
//! BillsOfMaterial, ManufacturingOrders, WorkCenters, MaintenanceBoard, RepairOrders.

use super::TCraftApp;
use crate::models::{next_unique_id, Decimal, DrCr, Voucher, VoucherLedgerEntry, VoucherType};
use crate::ui_engine::{
    data_table, drag_decimal, empty_state_card, kanban_board, kpi_card, primary_button,
    status_badge, KanbanAction, KanbanCard, KanbanColumn, TableColumn, UiPalette, UiTone,
};
use eframe::egui::{self, Context, RichText, Ui};
use tcraft_mrp::{
    compare_boms, complete_work_order, compute_repair_total, evaluate_quality_measure,
    pause_work_order, produce_mo, start_work_order, MaintenanceStage,
    MoState, QualityOutcome, UnbuildOrder, WorkCenterStatus, WorkOrderState,
};

impl TCraftApp {
    pub fn draw_bills_of_material(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let sel_bom_key = egui::Id::new("mrp_sel_bom");
        let qty_key = egui::Id::new("mrp_bom_qty");
        let cmp_open_key = egui::Id::new("mrp_bom_cmp_open");

        let mut sel_bom_id = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(sel_bom_key))
            .unwrap_or_else(|| "bom_seed_1".to_string());
        let mut target_qty = ui
            .ctx()
            .data_mut(|d| d.get_temp::<Decimal>(qty_key))
            .unwrap_or(Decimal::from(5));
        let mut cmp_open = ui.ctx().data_mut(|d| d.get_temp::<bool>(cmp_open_key)).unwrap_or(false);

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Bills of Materials (Multi-Level)").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New BoM").clicked() {
                let id = next_unique_id("bom");
                let code = format!("BOM-{:03}", self.active_company().boms.len() + 1);
                self.active_company_mut().boms.push(tcraft_mrp::BillOfMaterial {
                    id: id.clone(),
                    code,
                    version: 1,
                    product_id: "prod_new".into(),
                    product_name: "New Finished Good".into(),
                    bom_type: tcraft_mrp::BomType::Manufacture,
                    qty: Decimal::ONE,
                    lines: vec![tcraft_mrp::BomLine {
                        id: next_unique_id("bl"),
                        component_product_id: "prod_1".into(),
                        component_name: "Industrial Steel Sheet".into(),
                        qty: Decimal::ONE,
                        unit_cost: Decimal::from(4500),
                        variant_rule: None,
                    }],
                    byproducts: Vec::new(),
                    operations: Vec::new(),
                    extra_unit_cost: Decimal::ZERO,
                });
                sel_bom_id = id;
                self.persist();
            }
            if ui.button("Compare BoMs").clicked() {
                cmp_open = !cmp_open;
            }
        });
        ui.add_space(6.0);

        let mut bom_dirty = false;
        let mut del_bom = false;
        if let Some(b_idx) = self.active_company().boms.iter().position(|b| b.id == sel_bom_id) {
            ui.collapsing("Edit / Delete Selected BoM", |ui| {
                let b = &mut self.active_company_mut().boms[b_idx];
                ui.horizontal_wrapped(|ui| {
                    ui.label("Product:");
                    if ui.add(egui::TextEdit::singleline(&mut b.product_name).desired_width(180.0)).lost_focus() {
                        bom_dirty = true;
                    }
                    ui.label("Extra Cost ₹:");
                    if drag_decimal(ui, &mut b.extra_unit_cost, 10.0, 0.0..=1_000_000.0, "").changed() {
                        bom_dirty = true;
                    }
                    if ui.button("+ Add Component").clicked() {
                        b.lines.push(tcraft_mrp::BomLine {
                            id: next_unique_id("bl"),
                            component_product_id: "prod_comp".into(),
                            component_name: "Component".into(),
                            qty: Decimal::ONE,
                            unit_cost: Decimal::from(100),
                            variant_rule: None,
                        });
                        bom_dirty = true;
                    }
                    if ui.button("🗑 Delete BoM").clicked() {
                        del_bom = true;
                    }
                });
                let mut del_line: Option<usize> = None;
                for (l_idx, l) in b.lines.iter_mut().enumerate() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::TextEdit::singleline(&mut l.component_name).desired_width(180.0)).lost_focus() {
                            bom_dirty = true;
                        }
                        ui.label("Qty:");
                        if drag_decimal(ui, &mut l.qty, 0.5, 0.1..=10_000.0, "").changed() {
                            bom_dirty = true;
                        }
                        ui.label("Unit ₹:");
                        if drag_decimal(ui, &mut l.unit_cost, 10.0, 0.0..=1_000_000.0, "").changed() {
                            bom_dirty = true;
                        }
                        if ui.button("🗑").clicked() {
                            del_line = Some(l_idx);
                        }
                    });
                }
                if let Some(dl) = del_line {
                    b.lines.remove(dl);
                    bom_dirty = true;
                }
            });
        }
        if del_bom {
            self.active_company_mut().boms.retain(|b| b.id != sel_bom_id);
            sel_bom_id = self.active_company().boms.first().map(|b| b.id.clone()).unwrap_or_default();
            bom_dirty = true;
        }
        if bom_dirty {
            self.persist();
        }

        let comp = self.active_company();
        ui.horizontal_wrapped(|ui| {
            for b in &comp.boms {
                if ui.selectable_label(sel_bom_id == b.id, format!("{} ({})", b.code, b.product_name)).clicked() {
                    sel_bom_id = b.id.clone();
                }
            }
            ui.separator();
            ui.label("Target Produce Qty:");
            drag_decimal(ui, &mut target_qty, 1.0, 1.0..=10_000.0, "");
        });

        ui.add_space(6.0);
        let rows = match tcraft_mrp::explode_bom_checked(&sel_bom_id, target_qty, &comp.boms) {
            Ok(r) => r,
            Err(err) => {
                status_badge(ui, &pal, &err, UiTone::Danger);
                Vec::new()
            }
        };
        if rows.is_empty() {
            empty_state_card(ui, &pal, "No BoM Components", "Select or create a Bill of Material to inspect multi-level explosion.", "");
        } else {
            let cols = vec![
                TableColumn { header: "Component", numeric: false, width: 220.0 },
                TableColumn { header: "Required Qty", numeric: true, width: 100.0 },
                TableColumn { header: "Available Stock", numeric: true, width: 110.0 },
                TableColumn { header: "Unit Cost", numeric: true, width: 100.0 },
                TableColumn { header: "Total Cost", numeric: true, width: 110.0 },
            ];
            let tbl_rows: Vec<Vec<String>> = rows
                .iter()
                .map(|r| {
                    let indent = "  ".repeat(r.level.saturating_sub(1));
                    let avail: Decimal = comp
                        .stock_quants
                        .iter()
                        .filter(|q| q.product_id == r.product_id)
                        .map(|q| q.quantity)
                        .sum();
                    vec![
                        format!("{}L{} · {}", indent, r.level, r.product_name),
                        r.required_qty.to_string(),
                        avail.to_string(),
                        format!("₹{}", r.unit_cost),
                        format!("₹{}", r.total_cost),
                    ]
                })
                .collect();
            let total_cost: Decimal = rows.iter().map(|r| r.total_cost).sum();
            let footer = vec![
                "Total Material Cost".into(),
                String::new(),
                String::new(),
                String::new(),
                format!("₹{}", total_cost),
            ];
            let mut sel = None;
            data_table(ui, &pal, "bom_exp_tbl", &cols, &tbl_rows, &mut sel, Some(&footer));
        }

        if cmp_open && !comp.boms.is_empty() {
            ui.separator();
            let b0 = &comp.boms[0];
            let b1 = comp.boms.get(1).unwrap_or(b0);
            ui.label(RichText::new(format!("BoM Comparison: {} vs {}", b0.code, b1.code)).strong());
            for (name, qa, qb, delta) in compare_boms(b0, b1) {
                ui.label(format!("• {}: Qty A = {} | Qty B = {} | Cost Delta = ₹{}", name, qa, qb, delta));
            }
        }

        ui.add_space(6.0);
        ui.collapsing("Job Work (ITC-04) Pending & Dual UoM Calculator", |ui| {
            let jw_t_k = egui::Id::new("jw_target");
            let jw_i_k = egui::Id::new("jw_issued");
            let jw_c_k = egui::Id::new("jw_cons");
            let jw_s_k = egui::Id::new("jw_scrap");
            let jw_r_k = egui::Id::new("jw_recv");
            let mut jw_t = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(jw_t_k)).unwrap_or(Decimal::from(100));
            let mut jw_i = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(jw_i_k)).unwrap_or(Decimal::from(50));
            let mut jw_c = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(jw_c_k)).unwrap_or(Decimal::from(30));
            let mut jw_s = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(jw_s_k)).unwrap_or(Decimal::from(5));
            let mut jw_r = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(jw_r_k)).unwrap_or(Decimal::from(60));
            ui.horizontal_wrapped(|ui| {
                ui.label("Target:"); drag_decimal(ui, &mut jw_t, 1.0, 0.0..=1_000_000.0, "");
                ui.label("Issued Raw:"); drag_decimal(ui, &mut jw_i, 1.0, 0.0..=1_000_000.0, "");
                ui.label("Consumed:"); drag_decimal(ui, &mut jw_c, 1.0, 0.0..=1_000_000.0, "");
                ui.label("Scrap:"); drag_decimal(ui, &mut jw_s, 1.0, 0.0..=1_000_000.0, "");
                ui.label("Received FG:"); drag_decimal(ui, &mut jw_r, 1.0, 0.0..=1_000_000.0, "");
            });
            let sum = tcraft_acct_parity::compute_itc04_pending_summary(&tcraft_acct_parity::JobWorkOrder {
                id: "jw_live".into(),
                direction: tcraft_acct_parity::JobWorkDirection::JobWorkOut,
                order_no: "JW-LIVE".into(),
                target_qty: jw_t,
                issued_raw_qty: jw_i,
                consumed_raw_qty: jw_c,
                scrap_qty: jw_s,
                received_finished_qty: jw_r,
            });
            let dual = tcraft_acct_parity::format_dual_qty(
                sum.pending_finished_qty,
                &tcraft_acct_parity::AlternateUom {
                    primary_unit: "Nos".into(),
                    alt_unit: "Box".into(),
                    primary_per_alt: Decimal::from(12),
                },
            );
            ui.label(format!("ITC-04 Pending Raw: {}  |  Pending FG: {}", sum.pending_raw_qty, dual));
            ui.ctx().data_mut(|d| {
                d.insert_temp(jw_t_k, jw_t);
                d.insert_temp(jw_i_k, jw_i);
                d.insert_temp(jw_c_k, jw_c);
                d.insert_temp(jw_s_k, jw_s);
                d.insert_temp(jw_r_k, jw_r);
            });
        });

        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_bom_key, sel_bom_id);
            d.insert_temp(qty_key, target_qty);
            d.insert_temp(cmp_open_key, cmp_open);
        });
    }

    pub fn draw_manufacturing_orders(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let sel_mo_key = egui::Id::new("mrp_sel_mo");
        let tab_key = egui::Id::new("mrp_mo_tab");
        let qc_val_key = egui::Id::new("mrp_qc_val");
        let msg_key = egui::Id::new("mrp_mo_msg");

        let mut sel_mo_id = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(sel_mo_key))
            .unwrap_or_else(|| "mo_seed_1".to_string());
        let mut tab_idx = ui.ctx().data_mut(|d| d.get_temp::<usize>(tab_key)).unwrap_or(0);
        let mut qc_val = ui
            .ctx()
            .data_mut(|d| d.get_temp::<Decimal>(qc_val_key))
            .unwrap_or(Decimal::new(20, 1));
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Manufacturing Orders & Shop Floor").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New MO").clicked() {
                let comp = self.active_company_mut();
                let id = next_unique_id("mo");
                let num = format!("WH/MO/{:04}", comp.manufacturing_orders.len() + 1);
                let bom_opt = comp.boms.first().cloned();
                let (bom_id, pid, pname) = bom_opt
                    .map(|b| (b.id, b.product_id, b.product_name))
                    .unwrap_or_else(|| ("bom_seed_1".into(), "prod_1".into(), "New Assembly".into()));
                comp.manufacturing_orders.push(tcraft_mrp::ManufacturingOrder {
                    id: id.clone(),
                    number: num,
                    bom_id,
                    product_id: pid,
                    product_name: pname,
                    qty_to_produce: Decimal::from(5),
                    qty_produced: Decimal::ZERO,
                    state: MoState::Draft,
                    manufacturing_steps: 1,
                    scheduled_date: "2026-12-20".into(),
                    subcontract_mode: tcraft_mrp::SubcontractMode::None,
                    component_lines: Vec::new(),
                    work_order_ids: Vec::new(),
                    wip_value: Decimal::ZERO,
                    backorder_of_id: None,
                });
                sel_mo_id = id;
                msg = "Created new Manufacturing Order.".into();
                self.persist();
            }
        });
        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }

        let mos = self.active_company().manufacturing_orders.clone();
        ui.horizontal_wrapped(|ui| {
            for m in &mos {
                if ui.selectable_label(sel_mo_id == m.id, format!("{} ({})", m.number, m.state.label())).clicked() {
                    sel_mo_id = m.id.clone();
                }
            }
        });

        ui.separator();
        if let Some(mo_idx) = self
            .active_company()
            .manufacturing_orders
            .iter()
            .position(|m| m.id == sel_mo_id)
        {
            let comp = self.active_company().clone();
            let mo = &comp.manufacturing_orders[mo_idx];

            // Status bar
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{} — {}", mo.number, mo.product_name)).size(16.0).strong());
                ui.add_space(10.0);
                for st in [MoState::Draft, MoState::Confirmed, MoState::InProgress, MoState::ToClose, MoState::Done] {
                    let tone = if mo.state == st { UiTone::Primary } else { UiTone::Neutral };
                    status_badge(ui, &pal, st.label(), tone);
                }
            });
            let mut mo_hdr_dirty = false;
            ui.horizontal_wrapped(|ui| {
                let mo_mut = &mut self.active_company_mut().manufacturing_orders[mo_idx];
                ui.label("Product:");
                if ui.add(egui::TextEdit::singleline(&mut mo_mut.product_name).desired_width(180.0)).lost_focus() {
                    mo_hdr_dirty = true;
                }
                ui.label("Qty to Produce:");
                if drag_decimal(ui, &mut mo_mut.qty_to_produce, 1.0, 1.0..=10_000.0, "").changed() {
                    mo_hdr_dirty = true;
                }
                ui.label("Scheduled:");
                if ui.add(egui::TextEdit::singleline(&mut mo_mut.scheduled_date).desired_width(100.0)).lost_focus() {
                    mo_hdr_dirty = true;
                }
            });
            if mo_hdr_dirty {
                self.persist();
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (i, lbl) in ["Components", "Work Orders", "Quality Checks"].iter().enumerate() {
                    if ui.selectable_label(tab_idx == i, *lbl).clicked() {
                        tab_idx = i;
                    }
                }
            });

            let mut tab_dirty = false;
            ui.group(|ui| match tab_idx {
                0 => {
                    for cl in &mo.component_lines {
                        let avail: Decimal = comp
                            .stock_quants
                            .iter()
                            .filter(|q| q.product_id == cl.product_id)
                            .map(|q| q.quantity)
                            .sum();
                        let ok = avail >= cl.required_qty;
                        ui.horizontal(|ui| {
                            ui.label(format!("{}: Required {} | Consumed {} | On Hand {}", cl.product_name, cl.required_qty, cl.consumed_qty, avail));
                            status_badge(
                                ui,
                                &pal,
                                if ok { "Available" } else { "Shortage" },
                                if ok { UiTone::Success } else { UiTone::Danger },
                            );
                        });
                    }
                }
                1 => {
                    let wo_ids = mo.work_order_ids.clone();
                    let wos = &mut self.active_company_mut().work_orders;
                    for wo in wos.iter_mut().filter(|w| wo_ids.contains(&w.id)) {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&wo.name).strong());
                            status_badge(ui, &pal, wo.state.label(), UiTone::Primary);
                            ui.label(format!("Planned: {}m | Actual: {}m", wo.planned_mins, wo.actual_mins));
                            if wo.state != WorkOrderState::InProgress && wo.state != WorkOrderState::Done {
                                if ui.button("Start").clicked() {
                                    start_work_order(wo, "2026-12-12 10:00");
                                    tab_dirty = true;
                                }
                            }
                            if wo.state == WorkOrderState::InProgress {
                                if ui.button("Pause").clicked() {
                                    pause_work_order(wo, "2026-12-12 10:15", Decimal::from(15));
                                    tab_dirty = true;
                                }
                                if ui.button("Done").clicked() {
                                    complete_work_order(wo, "2026-12-12 11:00", Decimal::from(45));
                                    tab_dirty = true;
                                }
                            }
                        });
                    }
                }
                _ => {
                    let target_id = mo.id.clone();
                    let qcs = &mut self.active_company_mut().quality_checks;
                    for qc in qcs.iter_mut().filter(|q| q.target_ref_id == target_id) {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("{} (Range: {:?} - {:?}):", qc.title, qc.min_measure, qc.max_measure));
                            drag_decimal(ui, &mut qc_val, 0.1, 0.0..=1000.0, "");
                            if ui.button("Record Measure").clicked() {
                                evaluate_quality_measure(qc, qc_val);
                                tab_dirty = true;
                            }
                            let (lbl, tone) = match qc.outcome {
                                QualityOutcome::Pending => ("Pending", UiTone::Neutral),
                                QualityOutcome::Pass => ("Pass", UiTone::Success),
                                QualityOutcome::Fail => ("Fail", UiTone::Danger),
                            };
                            status_badge(ui, &pal, lbl, tone);
                        });
                    }
                }
            });
            if tab_dirty {
                self.persist();
            }

            ui.add_space(6.0);
            let can_produce = !matches!(self.active_company().manufacturing_orders[mo_idx].state, MoState::Done | MoState::Cancelled);
            ui.horizontal_wrapped(|ui| {
                if can_produce && primary_button(ui, &pal, "Produce All & Post WIP GL").clicked() {
                    let comp_mut = self.active_company_mut();
                    let target_qty = comp_mut.manufacturing_orders[mo_idx].qty_to_produce;
                    let _ = produce_mo(&mut comp_mut.manufacturing_orders[mo_idx], target_qty, false, "", "");
                    let wip = comp_mut.manufacturing_orders[mo_idx].wip_value;
                    let mo_num = comp_mut.manufacturing_orders[mo_idx].number.clone();
                    if wip > Decimal::ZERO {
                        let fg_id = crate::accounting::ensure_ledger_id(comp_mut, "Finished Goods Inventory", "Stock-in-Hand", DrCr::Dr);
                        let wip_id = crate::accounting::ensure_ledger_id(comp_mut, "Manufacturing WIP", "Direct Expenses", DrCr::Cr);
                        let mut v = Voucher::new_empty(VoucherType::Journal, "2026-12-12");
                        v.id = next_unique_id("v_mo");
                        v.voucher_number = format!("MO-WIP/{:04}", comp_mut.vouchers.len() + 1);
                        v.narration = format!("WIP-to-Finished-Goods GL for {}", mo_num);
                        v.grand_total = wip;
                        v.entries = vec![
                            VoucherLedgerEntry { ledger_id: fg_id, drcr: DrCr::Dr, amount: wip, cost_centre: String::new() },
                            VoucherLedgerEntry { ledger_id: wip_id, drcr: DrCr::Cr, amount: wip, cost_centre: String::new() },
                        ];
                        comp_mut.vouchers.push(v);
                    }
                    msg = format!("Produced {} units of {} (WIP GL ₹{} posted).", target_qty, mo_num, wip);
                    self.persist();
                }
                if can_produce && ui.button("Split MO (Produce Half + Backorder)").clicked() {
                    let comp_mut = self.active_company_mut();
                    let half = (comp_mut.manufacturing_orders[mo_idx].qty_to_produce / Decimal::from(2)).round_dp(0).max(Decimal::ONE);
                    let bo_id = next_unique_id("mo");
                    let bo_num = format!("WH/MO/{:04}", comp_mut.manufacturing_orders.len() + 1);
                    if let Some(bo) = produce_mo(&mut comp_mut.manufacturing_orders[mo_idx], half, true, &bo_id, &bo_num) {
                        comp_mut.manufacturing_orders.push(bo);
                        msg = format!("Produced {} and created backorder {}.", half, bo_num);
                        self.persist();
                    }
                }
                if can_produce && self.active_company().manufacturing_orders[mo_idx].qty_to_produce > Decimal::ONE && ui.button("Split MO Only").clicked() {
                    let comp_mut = self.active_company_mut();
                    let half = (comp_mut.manufacturing_orders[mo_idx].qty_to_produce / Decimal::from(2)).round_dp(0).max(Decimal::ONE);
                    let new_id = next_unique_id("mo_sp");
                    let new_num = format!("WH/MO/{:04}", comp_mut.manufacturing_orders.len() + 1);
                    match tcraft_mrp::split_mo(&mut comp_mut.manufacturing_orders[mo_idx], half, &new_id, &new_num) {
                        Ok(new_mo) => {
                            comp_mut.manufacturing_orders.push(new_mo);
                            msg = format!("Split {} units into new MO {}.", half, new_num);
                            self.persist();
                        }
                        Err(e) => msg = e,
                    }
                }
                if ui.button("Unbuild Order").clicked() {
                    let comp_mut = self.active_company_mut();
                    let mo_ro = comp_mut.manufacturing_orders[mo_idx].clone();
                    let num = format!("UB/{:04}", comp_mut.unbuild_orders.len() + 1);
                    let mut ub = UnbuildOrder {
                        id: next_unique_id("ub"),
                        number: num.clone(),
                        production_id: mo_ro.id.clone(),
                        product_name: mo_ro.product_name.clone(),
                        qty: Decimal::ONE,
                        state: "Draft".into(),
                    };
                    let restored = if let Some(bom) = comp_mut.boms.iter().find(|b| b.id == mo_ro.bom_id) {
                        tcraft_mrp::execute_unbuild(&mut ub, bom)
                    } else {
                        ub.state = "Done".into();
                        Vec::new()
                    };
                    comp_mut.unbuild_orders.push(ub);
                    msg = format!("Unbuild {} Done ({} component lines restored).", num, restored.len());
                    self.persist();
                }
                if ui.button("🗑 Delete MO").clicked() {
                    self.active_company_mut().manufacturing_orders.remove(mo_idx);
                    sel_mo_id = self
                        .active_company()
                        .manufacturing_orders
                        .first()
                        .map(|m| m.id.clone())
                        .unwrap_or_default();
                    msg = "Manufacturing Order deleted.".to_string();
                    self.persist();
                }
            });
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_mo_key, sel_mo_id);
            d.insert_temp(tab_key, tab_idx);
            d.insert_temp(qc_val_key, qc_val);
            d.insert_temp(msg_key, msg);
        });
    }

    pub fn draw_work_centers(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("Work Centers & OEE Monitor").size(pal.heading_font_size).strong());
        ui.add_space(8.0);

        let mut dirty = false;
        let wc_len = self.active_company().work_centers.len();
        ui.horizontal_wrapped(|ui| {
            for idx in 0..wc_len {
                let status = self.active_company().work_centers[idx].status;
                let tone = match status {
                    WorkCenterStatus::Running => UiTone::Success,
                    WorkCenterStatus::Idle => UiTone::Neutral,
                    WorkCenterStatus::Blocked => UiTone::Danger,
                };
                ui.group(|ui| {
                    ui.set_min_width(260.0);
                    let wc = &mut self.active_company_mut().work_centers[idx];
                    ui.horizontal(|ui| {
                        if ui.add(egui::TextEdit::singleline(&mut wc.name).desired_width(140.0)).lost_focus() {
                            dirty = true;
                        }
                        status_badge(ui, &pal, wc.status.label(), tone);
                    });
                    ui.horizontal(|ui| {
                        ui.label("₹/hr:");
                        if drag_decimal(ui, &mut wc.cost_per_hour, 25.0, 0.0..=100_000.0, "").changed() {
                            dirty = true;
                        }
                        ui.label("Cap:");
                        if drag_decimal(ui, &mut wc.capacity, 1.0, 1.0..=100.0, "").changed() {
                            dirty = true;
                        }
                    });
                    ui.label(format!("Code: {} | Setup: {}m | Cleanup: {}m", wc.code, wc.setup_mins, wc.cleanup_mins));
                    let oee_tone = if wc.actual_oee_pct >= wc.oee_target_pct { UiTone::Success } else { UiTone::Warning };
                    status_badge(
                        ui,
                        &pal,
                        &format!("OEE: {}% (Target {}%)", wc.actual_oee_pct, wc.oee_target_pct),
                        oee_tone,
                    );
                });
            }
        });
        if dirty {
            self.persist();
        }
    }

    pub fn draw_maintenance_board(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Equipment Maintenance Board").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New Request").clicked() {
                let eq = self.active_company().equipment_list.first().cloned();
                let (eq_id, eq_name) = eq
                    .map(|e| (e.id, e.name))
                    .unwrap_or_else(|| ("eq_1".into(), "CNC Machine".into()));
                self.active_company_mut().maintenance_requests.push(tcraft_mrp::MaintenanceRequest {
                    id: next_unique_id("mnt"),
                    title: "Preventive Service".into(),
                    equipment_id: eq_id,
                    equipment_name: eq_name,
                    kind: tcraft_mrp::MaintenanceKind::Preventive,
                    stage: MaintenanceStage::New,
                    scheduled_date: "2026-12-22".into(),
                    duration_hours: Decimal::from(2),
                    assigned_to: "Maintenance Team".into(),
                });
                self.persist();
            }
        });
        ui.add_space(6.0);

        let comp = self.active_company().clone();
        if let Some(eq) = comp.equipment_list.first() {
            ui.horizontal_wrapped(|ui| {
                kpi_card(ui, &pal, "Equipment Tracked", &comp.equipment_list.len().to_string(), None, UiTone::Primary);
                kpi_card(ui, &pal, "Avg MTBF", &format!("{} hrs", eq.mtbf_hours), None, UiTone::Success);
                kpi_card(ui, &pal, "Avg MTTR", &format!("{} hrs", eq.mttr_hours), None, UiTone::Neutral);
            });
        }

        ui.add_space(8.0);
        let stages = [
            ("New", MaintenanceStage::New),
            ("In Progress", MaintenanceStage::InProgress),
            ("Repaired", MaintenanceStage::Repaired),
            ("Scrap", MaintenanceStage::Scrap),
        ];
        let card_data: Vec<(String, MaintenanceStage, String, String, String)> = comp
            .maintenance_requests
            .iter()
            .map(|r| {
                (
                    r.id.clone(),
                    r.stage,
                    r.title.clone(),
                    format!("{} • {}", r.equipment_name, r.assigned_to),
                    format!("{} ({}h)", r.scheduled_date, r.duration_hours),
                )
            })
            .collect();
        let totals: Vec<String> = stages
            .iter()
            .map(|(_, st)| format!("{} reqs", card_data.iter().filter(|c| c.1 == *st).count()))
            .collect();
        let cols: Vec<KanbanColumn<'_>> = stages
            .iter()
            .enumerate()
            .map(|(idx, (title, st))| {
                let cards = card_data
                    .iter()
                    .filter(|c| c.1 == *st)
                    .map(|c| KanbanCard {
                        id: &c.0,
                        title: &c.2,
                        subtitle: &c.3,
                        value_label: &c.4,
                        badge: Some((c.1.label(), UiTone::Primary)),
                    })
                    .collect();
                KanbanColumn { id: title, title, total_label: &totals[idx], cards }
            })
            .collect();

        if let Some(KanbanAction::MoveCard { card_id, delta_col }) =
            kanban_board(ui, &pal, "maint_kanban", &cols)
        {
            if let Some(req) = self.active_company_mut().maintenance_requests.iter_mut().find(|r| r.id == card_id) {
                let cur = stages.iter().position(|(_, s)| *s == req.stage).unwrap_or(0);
                let next = (cur as i32 + delta_col).clamp(0, 3) as usize;
                req.stage = stages[next].1;
            }
            self.persist();
        }

        let mut mnt_dirty = false;
        let mut del_mnt_idx: Option<usize> = None;
        ui.add_space(6.0);
        ui.collapsing("Edit / Delete Maintenance Requests", |ui| {
            let len = self.active_company().maintenance_requests.len();
            for idx in 0..len {
                let r = &mut self.active_company_mut().maintenance_requests[idx];
                ui.horizontal_wrapped(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut r.title).desired_width(180.0)).lost_focus() {
                        mnt_dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut r.assigned_to).desired_width(130.0)).lost_focus() {
                        mnt_dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut r.scheduled_date).desired_width(98.0)).lost_focus() {
                        mnt_dirty = true;
                    }
                    ui.label("hrs:");
                    if drag_decimal(ui, &mut r.duration_hours, 0.5, 0.5..=200.0, "").changed() {
                        mnt_dirty = true;
                    }
                    if ui.button("🗑").on_hover_text("Delete request").clicked() {
                        del_mnt_idx = Some(idx);
                    }
                });
            }
        });
        if let Some(di) = del_mnt_idx {
            self.active_company_mut().maintenance_requests.remove(di);
            mnt_dirty = true;
        }
        if mnt_dirty {
            self.persist();
        }
    }

    pub fn draw_repair_orders(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let msg_key = egui::Id::new("rep_status_msg");
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Repair Orders & Warranty RMA").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New Repair Order").clicked() {
                let num = format!("REP/{:04}", self.active_company().repair_orders.len() + 1);
                self.active_company_mut().repair_orders.push(tcraft_mrp::RepairOrder {
                    id: next_unique_id("rep"),
                    number: num,
                    partner_name: "Customer".into(),
                    product_name: "Industrial Unit".into(),
                    serial_no: "SN-0001".into(),
                    under_warranty: false,
                    repair_fee: Decimal::from(1500),
                    parts: Vec::new(),
                    state: "Draft".into(),
                    invoice_voucher_id: None,
                });
                self.persist();
            }
        });
        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }
        ui.add_space(6.0);

        let mut create_inv_idx: Option<usize> = None;
        let mut del_ro_idx: Option<usize> = None;
        let mut ro_dirty = false;
        let len = self.active_company().repair_orders.len();
        for idx in 0..len {
            let ro = &mut self.active_company_mut().repair_orders[idx];
            ui.group(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{} — {} ({})", ro.number, ro.product_name, ro.serial_no)).strong());
                    ui.label("Customer:");
                    if ui.add(egui::TextEdit::singleline(&mut ro.partner_name).desired_width(160.0)).lost_focus() {
                        ro_dirty = true;
                    }
                    if ui.checkbox(&mut ro.under_warranty, "Under Warranty (₹0 Charge)").changed() {
                        ro_dirty = true;
                    }
                    ui.label("Fee ₹:");
                    if drag_decimal(ui, &mut ro.repair_fee, 100.0, 0.0..=500_000.0, "").changed() {
                        ro_dirty = true;
                    }
                    if ui.button("🗑").on_hover_text("Delete repair order").clicked() {
                        del_ro_idx = Some(idx);
                    }
                });
                for p in &ro.parts {
                    ui.label(format!("• Part: {} × {} @ ₹{}", p.product_name, p.qty, p.unit_price));
                }
                let total = compute_repair_total(ro);
                ui.horizontal(|ui| {
                    status_badge(ui, &pal, &format!("Total Billable: ₹{}", total), if ro.under_warranty { UiTone::Neutral } else { UiTone::Primary });
                    if ro.invoice_voucher_id.is_none() && primary_button(ui, &pal, "Create Repair Invoice").clicked() {
                        create_inv_idx = Some(idx);
                    } else if let Some(vid) = &ro.invoice_voucher_id {
                        status_badge(ui, &pal, &format!("Invoiced ({})", vid), UiTone::Success);
                    }
                });
            });
        }
        if let Some(di) = del_ro_idx {
            self.active_company_mut().repair_orders.remove(di);
            ro_dirty = true;
        }
        if ro_dirty {
            self.persist();
        }

        if let Some(idx) = create_inv_idx {
            let comp = self.active_company_mut();
            let total = compute_repair_total(&comp.repair_orders[idx]);
            let deb_id = crate::accounting::ensure_ledger_id(comp, &comp.repair_orders[idx].partner_name.clone(), "Sundry Debtors", DrCr::Dr);
            let rev_id = crate::accounting::ensure_ledger_id(comp, "GST Sales", "Sales Accounts", DrCr::Cr);
            let vid = next_unique_id("v_rep");
            let mut v = Voucher::new_empty(VoucherType::Sales, "2026-12-12");
            v.id = vid.clone();
            v.voucher_number = format!("REP-INV/{:04}", comp.vouchers.len() + 1);
            v.narration = format!("Repair Invoice for {}", comp.repair_orders[idx].number);
            v.grand_total = total;
            v.entries = vec![
                VoucherLedgerEntry { ledger_id: deb_id, drcr: DrCr::Dr, amount: total, cost_centre: String::new() },
                VoucherLedgerEntry { ledger_id: rev_id, drcr: DrCr::Cr, amount: total, cost_centre: String::new() },
            ];
            comp.vouchers.push(v);
            comp.repair_orders[idx].invoice_voucher_id = Some(vid);
            comp.repair_orders[idx].state = "Invoiced".into();
            msg = format!("Created Repair Invoice for ₹{}", total);
            self.persist();
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(msg_key, msg);
        });
    }
}
