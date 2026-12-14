//! Phase 2 Inventory & Warehouse Screens:
//! Warehouse Locations & Putaway, Transfer Pickings (Kanban/List + Barcode + Backorder),
//! Reordering Rules & Replenishment, Landed Costs with Live Preview, and Lot/Serial Traceability.

use super::TCraftApp;
use crate::accounting::{post_landed_cost_in_company, validate_picking_in_company};
use crate::models::{next_unique_id, Decimal};
use crate::ui_engine::{
    confirm_dialog, data_table, drag_decimal, empty_state_card, kanban_board, kpi_card,
    primary_button, status_badge, KanbanAction, KanbanCard, KanbanColumn, TableColumn, UiPalette,
    UiTone,
};
use eframe::egui::{self, Context, RichText, Ui};
use rust_decimal::prelude::ToPrimitive;
use tcraft_inventory::{
    build_lot_traceability_rows, check_lot_expiry, compute_landed_cost_allocations,
    evaluate_reordering_rules, parse_gs1_128, picking_has_partial_quantities, CarrierKind,
    ExpiryStatus, LandedCost, LandedCostLine, LandedCostSplitMethod, LocationUsage, PickingState,
    PickingType, PutawayRule, RemovalStrategy, ReorderingRule, ScrapOrder, ShippingCarrier,
    StandardCarrierAdapter, StockLocation, StockMove, StockMoveLine, StockPicking,
};

impl TCraftApp {
    pub fn draw_warehouse_locations(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let loc_count = self.active_company().stock_locations.len();
        ui.horizontal_wrapped(|ui| {
            ui.heading(
                RichText::new("Warehouse Locations & Putaway")
                    .size(pal.heading_font_size)
                    .strong(),
            );
            ui.add_space(8.0);
            status_badge(
                ui,
                &pal,
                &format!("{} Locations", loc_count),
                UiTone::Primary,
            );
        });
        ui.add_space(6.0);

        let sel_id_key = egui::Id::new("inv_sel_loc_id");
        let new_loc_key = egui::Id::new("inv_new_loc_name");
        let new_put_cat_key = egui::Id::new("inv_new_put_cat");

        let mut selected_loc_id = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(sel_id_key))
            .unwrap_or_else(|| "loc_wh_stock".to_string());
        let mut new_loc_name = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(new_loc_key))
            .unwrap_or_default();
        let mut new_put_cat = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(new_put_cat_key))
            .unwrap_or_default();

        let mut create_child_loc = false;
        let mut add_putaway = false;
        let mut new_strategy: Option<(String, RemovalStrategy)> = None;

        let comp_snapshot = self.active_company().clone();
        ui.columns(2, |cols| {
            // Left: Location Hierarchy Tree
            cols[0].group(|ui| {
                ui.label(RichText::new("Location Hierarchy").strong());
                ui.separator();
                egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                    for loc in &comp_snapshot.stock_locations {
                        let indent = if loc.parent_id.is_none() {
                            0.0
                        } else if loc.complete_name.matches('/').count() >= 2 {
                            28.0
                        } else {
                            14.0
                        };
                        ui.horizontal(|ui| {
                            ui.add_space(indent);
                            let is_sel = selected_loc_id == loc.id;
                            let label = format!("{} ({})", loc.complete_name, loc.usage.label());
                            if ui.selectable_label(is_sel, label).clicked() {
                                selected_loc_id = loc.id.clone();
                            }
                        });
                    }
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut new_loc_name)
                            .hint_text("New child bin (e.g. Rack-B)"),
                    );
                    if primary_button(ui, &pal, "+ Add Child").clicked() {
                        if new_loc_name.trim().is_empty() {
                            new_loc_name = format!("Bin-{}", comp_snapshot.stock_locations.len() + 1);
                        }
                        create_child_loc = true;
                    }
                });
            });

            // Right: Selected Location Details, Quants & Putaway Rules
            cols[1].group(|ui| {
                if let Some(loc_idx) = comp_snapshot
                    .stock_locations
                    .iter()
                    .position(|l| l.id == selected_loc_id)
                {
                    let loc = &comp_snapshot.stock_locations[loc_idx];
                    let mut loc_dirty = false;
                    let mut delete_loc = false;
                    ui.horizontal_wrapped(|ui| {
                        let l_mut = &mut self.active_company_mut().stock_locations[loc_idx];
                        ui.label("Name:");
                        if ui.add(egui::TextEdit::singleline(&mut l_mut.name).desired_width(150.0)).lost_focus() {
                            l_mut.complete_name = l_mut.name.clone();
                            loc_dirty = true;
                        }
                        ui.label("Barcode:");
                        if ui.add(egui::TextEdit::singleline(&mut l_mut.barcode).desired_width(110.0)).lost_focus() {
                            loc_dirty = true;
                        }
                        status_badge(ui, &pal, loc.usage.label(), UiTone::Neutral);
                        let has_children = comp_snapshot
                            .stock_locations
                            .iter()
                            .any(|c| c.parent_id.as_deref() == Some(loc.id.as_str()));
                        if !has_children && loc.parent_id.is_some() && ui.button("🗑 Delete Location").clicked() {
                            delete_loc = true;
                        }
                    });
                    if delete_loc {
                        let del_id = selected_loc_id.clone();
                        self.active_company_mut().stock_locations.retain(|l| l.id != del_id);
                        selected_loc_id = self
                            .active_company()
                            .stock_locations
                            .first()
                            .map(|l| l.id.clone())
                            .unwrap_or_default();
                        loc_dirty = true;
                    }
                    if loc_dirty {
                        self.persist();
                    }
                    ui.add_space(4.0);
                    let mut strat = loc.removal_strategy;
                    ui.horizontal(|ui| {
                        ui.label("Removal Strategy:");
                        egui::ComboBox::from_id_salt("loc_removal_strat")
                            .selected_text(strat.label())
                            .show_ui(ui, |ui| {
                                for s in [
                                    RemovalStrategy::Fifo,
                                    RemovalStrategy::Lifo,
                                    RemovalStrategy::Fefo,
                                    RemovalStrategy::Closest,
                                    RemovalStrategy::LeastPackages,
                                ] {
                                    if ui.selectable_value(&mut strat, s, s.label()).clicked() {
                                        new_strategy = Some((loc.id.clone(), s));
                                    }
                                }
                            });
                    });

                    ui.separator();
                    ui.label(RichText::new("Stock Quants at Location").strong());
                    let quant_rows: Vec<Vec<String>> = comp_snapshot
                        .stock_quants
                        .iter()
                        .filter(|q| q.location_id == loc.id)
                        .map(|q| {
                            vec![
                                q.product_id.clone(),
                                q.lot_id.clone().unwrap_or_else(|| "-".to_string()),
                                q.quantity.to_string(),
                                q.reserved_quantity.to_string(),
                            ]
                        })
                        .collect();
                    if quant_rows.is_empty() {
                        empty_state_card(
                            ui,
                            &pal,
                            "No Stock Quants",
                            "No inventory currently stored in this location.",
                            "",
                        );
                    } else {
                        let cols_def = vec![
                            TableColumn { header: "Product", numeric: false, width: 120.0 },
                            TableColumn { header: "Lot/Serial", numeric: false, width: 110.0 },
                            TableColumn { header: "On Hand", numeric: true, width: 80.0 },
                            TableColumn { header: "Reserved", numeric: true, width: 80.0 },
                        ];
                        let mut sel_row = None;
                        data_table(
                            ui,
                            &pal,
                            "loc_quants_tbl",
                            &cols_def,
                            &quant_rows,
                            &mut sel_row,
                            None,
                        );
                    }

                    ui.separator();
                    ui.label(RichText::new("Putaway Rules (Incoming -> Sub-Bin)").strong());
                    let mut del_put_id: Option<String> = None;
                    for pr in comp_snapshot
                        .putaway_rules
                        .iter()
                        .filter(|r| r.in_location_id == loc.id)
                    {
                        ui.horizontal(|ui| {
                            status_badge(
                                ui,
                                &pal,
                                pr.category
                                    .as_deref()
                                    .or(pr.product_id.as_deref())
                                    .unwrap_or("All"),
                                UiTone::Success,
                            );
                            ui.label(format!("-> {}", pr.out_location_id));
                            if ui.button("🗑").on_hover_text("Delete putaway rule").clicked() {
                                del_put_id = Some(pr.id.clone());
                            }
                        });
                    }
                    if let Some(pid) = del_put_id {
                        self.active_company_mut().putaway_rules.retain(|r| r.id != pid);
                        self.persist();
                    }
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut new_put_cat)
                                .hint_text("Category (e.g. Pharma)"),
                        );
                        if ui.button("+ Add Putaway").clicked() {
                            if new_put_cat.trim().is_empty() {
                                new_put_cat = "General".to_string();
                            }
                            add_putaway = true;
                        }
                    });
                    ui.add_space(6.0);
                    let comp_snap = self.active_company();
                    let mut loc_quants: Vec<tcraft_inventory::StockQuant> = comp_snap
                        .stock_quants
                        .iter()
                        .filter(|q| q.location_id == selected_loc_id)
                        .cloned()
                        .collect();
                    let strat = comp_snap
                        .stock_locations
                        .iter()
                        .find(|l| l.id == selected_loc_id)
                        .map(|l| l.removal_strategy)
                        .unwrap_or_default();
                    tcraft_inventory::sort_quants_for_removal(&mut loc_quants, &comp_snap.stock_lots, strat);
                    ui.label(RichText::new(format!("Removal Queue ({})", strat.label())).strong());
                    for (idx, q) in loc_quants.iter().take(5).enumerate() {
                        ui.label(format!("{}. Product {} — Qty {} (Lot: {})", idx + 1, q.product_id, q.quantity, q.lot_id.as_deref().unwrap_or("-")));
                    }
                }
            });
        });

        let strategy_changed = new_strategy.is_some();
        let comp = self.active_company_mut();
        if let Some((lid, s)) = new_strategy {
            if let Some(l) = comp.stock_locations.iter_mut().find(|l| l.id == lid) {
                l.removal_strategy = s;
            }
        }
        if create_child_loc {
            let parent_complete = comp
                .stock_locations
                .iter()
                .find(|l| l.id == selected_loc_id)
                .map(|l| l.complete_name.clone())
                .unwrap_or_else(|| "WH/Stock".to_string());
            let id = next_unique_id("loc");
            comp.stock_locations.push(StockLocation {
                id: id.clone(),
                parent_id: Some(selected_loc_id.clone()),
                name: new_loc_name.trim().to_string(),
                complete_name: format!("{}/{}", parent_complete, new_loc_name.trim()),
                usage: LocationUsage::Internal,
                barcode: format!("LOC-{}", comp.stock_locations.len() + 1),
                removal_strategy: RemovalStrategy::Fifo,
            });
            selected_loc_id = id;
            new_loc_name.clear();
        }
        if add_putaway {
            let out_id = comp
                .stock_locations
                .iter()
                .find(|l| l.parent_id.as_deref() == Some(selected_loc_id.as_str()))
                .map(|l| l.id.clone())
                .unwrap_or_else(|| selected_loc_id.clone());
            comp.putaway_rules.push(PutawayRule {
                id: next_unique_id("put"),
                product_id: None,
                category: Some(new_put_cat.trim().to_string()),
                in_location_id: selected_loc_id.clone(),
                out_location_id: out_id,
            });
            new_put_cat.clear();
        }
        if strategy_changed || create_child_loc || add_putaway {
            self.persist();
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_id_key, selected_loc_id);
            d.insert_temp(new_loc_key, new_loc_name);
            d.insert_temp(new_put_cat_key, new_put_cat);
        });
    }

    pub fn draw_transfer_pickings(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let filter_key = egui::Id::new("inv_pk_filter");
        let view_kanban_key = egui::Id::new("inv_pk_kanban");
        let barcode_key = egui::Id::new("inv_pk_barcode");
        let sel_pk_key = egui::Id::new("inv_pk_selected");
        let bo_prompt_key = egui::Id::new("inv_pk_bo_prompt");
        let msg_key = egui::Id::new("inv_pk_msg");

        let mut filter_idx = ui.ctx().data_mut(|d| d.get_temp::<usize>(filter_key)).unwrap_or(0);
        let mut is_kanban = ui.ctx().data_mut(|d| d.get_temp::<bool>(view_kanban_key)).unwrap_or(false);
        let mut barcode_input = ui.ctx().data_mut(|d| d.get_temp::<String>(barcode_key)).unwrap_or_default();
        let mut sel_pk_id = ui.ctx().data_mut(|d| d.get_temp::<String>(sel_pk_key)).unwrap_or_default();
        let mut bo_prompt_idx = ui.ctx().data_mut(|d| d.get_temp::<Option<usize>>(bo_prompt_key)).unwrap_or(None);
        let mut status_msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.heading(
                RichText::new("Transfer Pickings & Barcode Dock")
                    .size(pal.heading_font_size)
                    .strong(),
            );
            ui.add_space(12.0);
            for (idx, lbl) in ["All", "Receipts", "Internal", "Deliveries", "Dropships"]
                .iter()
                .enumerate()
            {
                if ui.selectable_label(filter_idx == idx, *lbl).clicked() {
                    filter_idx = idx;
                }
            }
            ui.separator();
            ui.checkbox(&mut is_kanban, "Kanban View");
            if primary_button(ui, &pal, "+ New Delivery").clicked() {
                let comp = self.active_company_mut();
                let id = next_unique_id("pk");
                let name = format!("WH/OUT/{:04}", comp.stock_pickings.len() + 1);
                comp.stock_pickings.push(StockPicking {
                    id: id.clone(),
                    name,
                    picking_type: PickingType::Delivery,
                    state: PickingState::Ready,
                    partner_id: None,
                    partner_name: "Walk-in Customer".to_string(),
                    scheduled_date: "2026-12-12".to_string(),
                    date_done: None,
                    origin: "SO/26-27/NEW".to_string(),
                    backorder_of_id: None,
                    batch_id: None,
                    carrier_name: None,
                    carrier_tracking: None,
                    moves: vec![StockMove {
                        id: next_unique_id("mv"),
                        picking_id: id.clone(),
                        product_id: "prod_1".to_string(),
                        product_name: "Industrial Steel Sheet".to_string(),
                        source_location_id: "loc_wh_stock".to_string(),
                        dest_location_id: "loc_customers".to_string(),
                        demand_qty: Decimal::from(4),
                        done_qty: Decimal::ZERO,
                        unit_cost: Decimal::from(4500),
                        state: PickingState::Ready,
                        move_lines: vec![StockMoveLine {
                            id: next_unique_id("mvl"),
                            move_id: "mv".to_string(),
                            product_id: "prod_1".to_string(),
                            product_name: "Industrial Steel Sheet".to_string(),
                            source_location_id: "loc_wh_stock".to_string(),
                            dest_location_id: "loc_customers".to_string(),
                            qty_demand: Decimal::from(4),
                            qty_done: Decimal::ZERO,
                            lot_id: Some("lot_seed_1".to_string()),
                            lot_code: "LOT-2026-01".to_string(),
                            package_id: None,
                            result_package_id: None,
                        }],
                    }],
                });
                sel_pk_id = id;
            }
        });

        if !status_msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &status_msg, UiTone::Primary);
        }

        // Barcode scanner bar (supports GS1-128 or product/lot code)
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Barcode / GS1-128 Scan:");
            let resp = ui.add(
                egui::TextEdit::singleline(&mut barcode_input)
                    .hint_text("Scan SKU or (01)GTIN(17)YYMMDD(10)LOT(30)QTY"),
            );
            let trigger_scan = ui.button("Scan (+1 / Apply)").clicked()
                || (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
            if trigger_scan && !barcode_input.trim().is_empty() {
                let parsed = parse_gs1_128(&barcode_input);
                let comp = self.active_company_mut();
                if let Some(pk) = comp.stock_pickings.iter_mut().find(|p| p.id == sel_pk_id) {
                    let add_qty = parsed.qty.unwrap_or(Decimal::ONE);
                    if let Some(mv) = pk.moves.first_mut() {
                        mv.done_qty += add_qty;
                        if let Some(line) = mv.move_lines.first_mut() {
                            line.qty_done += add_qty;
                            if let Some(lot) = &parsed.lot {
                                line.lot_code = lot.clone();
                            }
                        }
                        status_msg = format!(
                            "Scanned {} -> +{} qty applied to {}",
                            parsed.lot.as_deref().unwrap_or(barcode_input.trim()),
                            add_qty,
                            pk.name
                        );
                    }
                } else {
                    status_msg = "Select a Ready picking first to scan into.".to_string();
                }
                barcode_input.clear();
            }
        });

        ui.add_space(6.0);
        let comp_pickings = self.active_company().stock_pickings.clone();
        let filtered: Vec<&StockPicking> = comp_pickings
            .iter()
            .filter(|p| match filter_idx {
                1 => p.picking_type == PickingType::Receipt,
                2 => p.picking_type == PickingType::Internal,
                3 => p.picking_type == PickingType::Delivery,
                4 => p.picking_type == PickingType::Dropship,
                _ => true,
            })
            .collect();

        if is_kanban {
            let stage_defs = [
                ("Draft", PickingState::Draft),
                ("Waiting", PickingState::Waiting),
                ("Ready", PickingState::Ready),
                ("Done", PickingState::Done),
            ];
            let card_subtitles: Vec<(String, String, String, String, PickingState, UiTone)> = filtered
                .iter()
                .map(|p| {
                    let tone = match p.state {
                        PickingState::Done => UiTone::Success,
                        PickingState::Ready => UiTone::Primary,
                        PickingState::Waiting => UiTone::Warning,
                        _ => UiTone::Neutral,
                    };
                    (
                        p.id.clone(),
                        p.name.clone(),
                        format!("{} · {}", p.picking_type.label(), p.partner_name),
                        format!("{} moves", p.moves.len()),
                        p.state,
                        tone,
                    )
                })
                .collect();
            let col_totals: Vec<String> = stage_defs
                .iter()
                .map(|(_, st)| {
                    let cnt = card_subtitles.iter().filter(|c| c.4 == *st).count();
                    format!("{} transfers", cnt)
                })
                .collect();
            let columns: Vec<KanbanColumn<'_>> = stage_defs
                .iter()
                .enumerate()
                .map(|(idx, (title, st))| {
                    let cards = card_subtitles
                        .iter()
                        .filter(|c| c.4 == *st)
                        .map(|c| KanbanCard {
                            id: &c.0,
                            title: &c.1,
                            subtitle: &c.2,
                            value_label: &c.3,
                            badge: Some((c.4.label(), c.5)),
                        })
                        .collect();
                    KanbanColumn {
                        id: title,
                        title,
                        total_label: &col_totals[idx],
                        cards,
                    }
                })
                .collect();
            if let Some(KanbanAction::SelectCard(clicked_id)) =
                kanban_board(ui, &pal, "pk_kanban_board", &columns)
            {
                sel_pk_id = clicked_id;
            }
        } else {
            let cols = vec![
                TableColumn { header: "Reference", numeric: false, width: 110.0 },
                TableColumn { header: "Type", numeric: false, width: 110.0 },
                TableColumn { header: "Partner", numeric: false, width: 170.0 },
                TableColumn { header: "Scheduled", numeric: false, width: 95.0 },
                TableColumn { header: "Origin", numeric: false, width: 110.0 },
                TableColumn { header: "State", numeric: false, width: 90.0 },
            ];
            let rows: Vec<Vec<String>> = filtered
                .iter()
                .map(|p| {
                    vec![
                        p.name.clone(),
                        p.picking_type.label().to_string(),
                        p.partner_name.clone(),
                        p.scheduled_date.clone(),
                        p.origin.clone(),
                        p.state.label().to_string(),
                    ]
                })
                .collect();
            let mut sel_row = filtered.iter().position(|p| p.id == sel_pk_id);
            data_table(ui, &pal, "pk_list_tbl", &cols, &rows, &mut sel_row, None);
            if let Some(r) = sel_row {
                if let Some(p) = filtered.get(r) {
                    sel_pk_id = p.id.clone();
                }
            }
        }

        // Selected Picking Detail & Validate / Carrier Label / Backorder Modal
        if let Some(pk_idx) = self
            .active_company()
            .stock_pickings
            .iter()
            .position(|p| p.id == sel_pk_id)
        {
            ui.separator();
            let pk = &mut self.active_company_mut().stock_pickings[pk_idx];
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&pk.name).size(15.0).strong());
                status_badge(
                    ui,
                    &pal,
                    pk.state.label(),
                    if pk.state == PickingState::Done {
                        UiTone::Success
                    } else {
                        UiTone::Primary
                    },
                );
                if let Some(trk) = &pk.carrier_tracking {
                    status_badge(ui, &pal, &format!("Tracking: {}", trk), UiTone::Success);
                }
            });

            let mut pk_dirty = false;
            let mut delete_pk = false;
            ui.horizontal_wrapped(|ui| {
                ui.label("Partner:");
                if ui.add(egui::TextEdit::singleline(&mut pk.partner_name).desired_width(170.0)).lost_focus() {
                    pk_dirty = true;
                }
                ui.label("Scheduled:");
                if ui.add(egui::TextEdit::singleline(&mut pk.scheduled_date).desired_width(98.0)).lost_focus() {
                    pk_dirty = true;
                }
                ui.label("Origin:");
                if ui.add(egui::TextEdit::singleline(&mut pk.origin).desired_width(110.0)).lost_focus() {
                    pk_dirty = true;
                }
                if ui.button("🗑 Delete Picking").clicked() {
                    delete_pk = true;
                }
            });

            let mut del_mv_idx: Option<usize> = None;
            for (mv_idx, mv) in pk.moves.iter_mut().enumerate() {
                let max_d = mv.demand_qty.to_f64().unwrap_or(1000.0).max(1.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut mv.product_name).desired_width(160.0)).lost_focus() {
                        pk_dirty = true;
                    }
                    ui.label("Demand:");
                    if drag_decimal(ui, &mut mv.demand_qty, 1.0, 0.0..=100_000.0, "").changed() {
                        pk_dirty = true;
                    }
                    ui.label("Done:");
                    if drag_decimal(ui, &mut mv.done_qty, 0.5, 0.0..=max_d, "").changed() {
                        pk_dirty = true;
                    }
                    ui.label("Unit ₹:");
                    if drag_decimal(ui, &mut mv.unit_cost, 10.0, 0.0..=10_000_000.0, "").changed() {
                        pk_dirty = true;
                    }
                    if let Some(line) = mv.move_lines.first_mut() {
                        line.qty_done = mv.done_qty;
                        ui.label(format!("Lot: {}", line.lot_code));
                    }
                    if ui.button("🗑").on_hover_text("Remove move line").clicked() {
                        del_mv_idx = Some(mv_idx);
                    }
                });
            }
            if let Some(dm) = del_mv_idx {
                pk.moves.remove(dm);
                pk_dirty = true;
            }
            if ui.button("+ Add Move Line").clicked() {
                let pk_id_cur = pk.id.clone();
                pk.moves.push(StockMove {
                    id: next_unique_id("mv"),
                    picking_id: pk_id_cur,
                    product_id: "prod_1".into(),
                    product_name: "New Item".into(),
                    source_location_id: "loc_vendors".into(),
                    dest_location_id: "loc_wh_stock".into(),
                    demand_qty: Decimal::ONE,
                    done_qty: Decimal::ZERO,
                    unit_cost: Decimal::from(1000),
                    state: PickingState::Ready,
                    move_lines: Vec::new(),
                });
                pk_dirty = true;
            }

            let can_validate = !matches!(pk.state, PickingState::Done | PickingState::Cancelled);
            let is_partial = picking_has_partial_quantities(pk);
            let pk_clone = pk.clone();

            ui.horizontal(|ui| {
                if can_validate && primary_button(ui, &pal, "Validate Transfer").clicked() {
                    if is_partial {
                        bo_prompt_idx = Some(pk_idx);
                    } else {
                        match validate_picking_in_company(
                            self.active_company_mut(),
                            pk_idx,
                            false,
                            "2026-12-12",
                        ) {
                            Ok(res) => {
                                status_msg = format!(
                                    "Validated {} ({} quants updated, GL posted)",
                                    res.completed_picking_id, res.quants_updated
                                );
                                pk_dirty = true;
                            }
                            Err(e) => status_msg = format!("Validation error: {}", e),
                        }
                    }
                }
                if ui.button("Generate Delhivery Label").clicked() {
                    let adapter = StandardCarrierAdapter {
                        carrier: CarrierKind::Delhivery,
                    };
                    if let Ok(lbl) = adapter.create_shipment_label(&pk_clone, Decimal::from(5)) {
                        let p_mut = &mut self.active_company_mut().stock_pickings[pk_idx];
                        p_mut.carrier_name = Some(lbl.carrier.label().to_string());
                        p_mut.carrier_tracking = Some(lbl.tracking_number.clone());
                        status_msg = format!(
                            "Label generated: {} (Est. ₹{})",
                            lbl.tracking_number, lbl.estimated_cost
                        );
                        pk_dirty = true;
                    }
                }
            });
            if delete_pk {
                self.active_company_mut().stock_pickings.remove(pk_idx);
                sel_pk_id = self
                    .active_company()
                    .stock_pickings
                    .first()
                    .map(|p| p.id.clone())
                    .unwrap_or_default();
                pk_dirty = true;
            }
            if pk_dirty {
                self.persist();
            }
        }

        if let Some(idx) = bo_prompt_idx {
            let mut open = true;
            if let Some(confirmed) = confirm_dialog(
                ui.ctx(),
                &pal,
                "Create Backorder?",
                "You processed fewer items than demanded. Create a backorder picking for the remaining quantity?",
                "Create Backorder",
                false,
                &mut open,
            ) {
                if confirmed {
                    match validate_picking_in_company(
                        self.active_company_mut(),
                        idx,
                        true,
                        "2026-12-12",
                    ) {
                        Ok(res) => {
                            status_msg = format!(
                                "Validated with backorder: {}",
                                res.backorder_picking.map(|b| b.name).unwrap_or_default()
                            );
                            self.persist();
                        }
                        Err(e) => status_msg = e,
                    }
                } else {
                    let _ = validate_picking_in_company(
                        self.active_company_mut(),
                        idx,
                        false,
                        "2026-12-12",
                    );
                    self.persist();
                    status_msg = "Validated without backorder.".to_string();
                }
                bo_prompt_idx = None;
            }
            if !open {
                bo_prompt_idx = None;
            }
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(filter_key, filter_idx);
            d.insert_temp(view_kanban_key, is_kanban);
            d.insert_temp(barcode_key, barcode_input);
            d.insert_temp(sel_pk_key, sel_pk_id);
            d.insert_temp(bo_prompt_key, bo_prompt_idx);
            d.insert_temp(msg_key, status_msg);
        });
    }

    pub fn draw_reordering_rules(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(
            RichText::new("Reordering Rules, Forecast & Scrap")
                .size(pal.heading_font_size)
                .strong(),
        );
        ui.add_space(6.0);

        let suggestions = {
            let comp = self.active_company();
            evaluate_reordering_rules(
                &comp.reordering_rules,
                &comp.stock_quants,
                &comp.stock_pickings,
            )
        };
        let scrap_count = self.active_company().scrap_orders.len();

        let need_order_count = suggestions
            .iter()
            .filter(|s| s.qty_to_order > Decimal::ZERO)
            .count();
        ui.horizontal_wrapped(|ui| {
            kpi_card(
                ui,
                &pal,
                "Active Rules",
                &suggestions.len().to_string(),
                None,
                UiTone::Primary,
            );
            kpi_card(
                ui,
                &pal,
                "Needs Replenishment",
                &need_order_count.to_string(),
                Some("Forecast < Min Qty"),
                if need_order_count > 0 {
                    UiTone::Warning
                } else {
                    UiTone::Success
                },
            );
            kpi_card(
                ui,
                &pal,
                "Scrap Orders",
                &scrap_count.to_string(),
                None,
                UiTone::Neutral,
            );
        });

        ui.add_space(8.0);
        let mut ro_dirty = false;
        let mut del_ro_idx: Option<usize> = None;
        ui.collapsing("Edit / Delete Reordering Rules", |ui| {
            let len = self.active_company().reordering_rules.len();
            for idx in 0..len {
                let r = &mut self.active_company_mut().reordering_rules[idx];
                ui.horizontal_wrapped(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut r.product_name).desired_width(170.0)).lost_focus() {
                        ro_dirty = true;
                    }
                    ui.label("Min:");
                    if drag_decimal(ui, &mut r.min_qty, 1.0, 0.0..=100_000.0, "").changed() {
                        ro_dirty = true;
                    }
                    ui.label("Max:");
                    if drag_decimal(ui, &mut r.max_qty, 1.0, 0.0..=100_000.0, "").changed() {
                        ro_dirty = true;
                    }
                    ui.label("Mult:");
                    if drag_decimal(ui, &mut r.qty_multiple, 1.0, 1.0..=10_000.0, "").changed() {
                        ro_dirty = true;
                    }
                    if ui.button("🗑").on_hover_text("Delete rule").clicked() {
                        del_ro_idx = Some(idx);
                    }
                });
            }
        });
        if let Some(di) = del_ro_idx {
            self.active_company_mut().reordering_rules.remove(di);
            ro_dirty = true;
        }
        if ro_dirty {
            self.persist();
        }

        ui.add_space(8.0);
        let mut spawn_order: Option<(String, String, Decimal)> = None;
        for s in &suggestions {
            ui.group(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&s.product_name).strong());
                    ui.label(format!(
                        "On Hand: {} | In: {} | Out: {} | Forecast: {} | Min/Max: {}/{}",
                        s.on_hand, s.incoming, s.outgoing, s.forecasted, s.min_qty, s.max_qty
                    ));
                    if s.qty_to_order > Decimal::ZERO {
                        status_badge(
                            ui,
                            &pal,
                            &format!("Order {}", s.qty_to_order),
                            UiTone::Warning,
                        );
                        if primary_button(ui, &pal, "Order Once").clicked() {
                            spawn_order = Some((
                                s.product_id.clone(),
                                s.product_name.clone(),
                                s.qty_to_order,
                            ));
                        }
                    } else {
                        status_badge(ui, &pal, "Stock Healthy", UiTone::Success);
                    }
                });
            });
        }

        if let Some((pid, pname, qty)) = spawn_order {
            let comp = self.active_company_mut();
            let id = next_unique_id("pk");
            let name = format!("WH/IN/{:04}", comp.stock_pickings.len() + 1);
            comp.stock_pickings.push(StockPicking {
                id: id.clone(),
                name,
                picking_type: PickingType::Receipt,
                state: PickingState::Ready,
                partner_id: None,
                partner_name: "Auto-Replenishment Vendor".to_string(),
                scheduled_date: "2026-12-16".to_string(),
                date_done: None,
                origin: format!("Replenish {}", pid),
                backorder_of_id: None,
                batch_id: None,
                carrier_name: None,
                carrier_tracking: None,
                moves: vec![StockMove {
                    id: next_unique_id("mv"),
                    picking_id: id,
                    product_id: pid,
                    product_name: pname,
                    source_location_id: "loc_vendors".to_string(),
                    dest_location_id: "loc_wh_stock".to_string(),
                    demand_qty: qty,
                    done_qty: Decimal::ZERO,
                    unit_cost: Decimal::from(4500),
                    state: PickingState::Ready,
                    move_lines: Vec::new(),
                }],
            });
            self.persist();
        }

        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("+ Add Sample Reordering Rule").clicked() {
                let comp = self.active_company_mut();
                comp.reordering_rules.push(ReorderingRule {
                    id: next_unique_id("ro"),
                    product_id: format!("prod_{}", comp.reordering_rules.len() + 1),
                    product_name: format!("Component SKU #{}", comp.reordering_rules.len() + 1),
                    location_id: "loc_wh_stock".to_string(),
                    min_qty: Decimal::from(10),
                    max_qty: Decimal::from(50),
                    qty_multiple: Decimal::from(5),
                    lead_days: 2,
                    temporary: false,
                    active: true,
                });
                self.persist();
            }
            if ui.button("Record Scrap (1 unit)").clicked() {
                let comp = self.active_company_mut();
                comp.scrap_orders.push(ScrapOrder {
                    id: next_unique_id("scr"),
                    name: format!("SP/{:04}", comp.scrap_orders.len() + 1),
                    date: "2026-12-12".to_string(),
                    product_id: "prod_1".to_string(),
                    product_name: "Industrial Steel Sheet".to_string(),
                    qty: Decimal::ONE,
                    lot_id: Some("lot_seed_1".to_string()),
                    source_location_id: "loc_wh_stock".to_string(),
                    scrap_location_id: "loc_scrap".to_string(),
                    state: "Done".to_string(),
                });
                self.persist();
            }
        });
    }

    pub fn draw_landed_costs(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(
            RichText::new("Landed Costs & Valuation Adjustments")
                .size(pal.heading_font_size)
                .strong(),
        );
        ui.add_space(6.0);

        let freight_key = egui::Id::new("lc_freight_amt");
        let split_key = egui::Id::new("lc_split_method");
        let msg_key = egui::Id::new("lc_status_msg");

        let mut freight_amt = ui
            .ctx()
            .data_mut(|d| d.get_temp::<Decimal>(freight_key))
            .unwrap_or(Decimal::from(5000));
        let mut split_method = ui
            .ctx()
            .data_mut(|d| d.get_temp::<LandedCostSplitMethod>(split_key))
            .unwrap_or(LandedCostSplitMethod::CurrentCost);
        let mut msg = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(msg_key))
            .unwrap_or_default();

        let comp_snapshot = self.active_company().clone();
        let mut post_draft: Option<LandedCost> = None;

        ui.group(|ui| {
            ui.label(RichText::new("New Landed Cost Bill / Freight Allocation").strong());
            ui.horizontal_wrapped(|ui| {
                ui.label("Freight & Customs Charge (₹):");
                drag_decimal(ui, &mut freight_amt, 50.0, 0.0..=10_000_000.0, " ₹");
                ui.label("Split Method:");
                egui::ComboBox::from_id_salt("lc_split_combo")
                    .selected_text(split_method.label())
                    .show_ui(ui, |ui| {
                        for m in [
                            LandedCostSplitMethod::Equal,
                            LandedCostSplitMethod::Quantity,
                            LandedCostSplitMethod::CurrentCost,
                            LandedCostSplitMethod::Weight,
                            LandedCostSplitMethod::Volume,
                        ] {
                            ui.selectable_value(&mut split_method, m, m.label());
                        }
                    });
            });

            let receipt_ids: Vec<String> = comp_snapshot
                .stock_pickings
                .iter()
                .filter(|p| p.picking_type == PickingType::Receipt)
                .map(|p| p.id.clone())
                .collect();

            let draft_lc = LandedCost {
                id: "lc_preview".to_string(),
                name: format!("LC/{:04}", comp_snapshot.landed_costs.len() + 1),
                date: "2026-12-12".to_string(),
                picking_ids: receipt_ids,
                cost_lines: vec![LandedCostLine {
                    id: "lcl_1".to_string(),
                    name: "Freight & Customs Duty".to_string(),
                    account_name: "Landed Cost Clearing".to_string(),
                    split_method,
                    amount: freight_amt,
                }],
                state: "Draft".to_string(),
                allocations: Vec::new(),
            };

            let preview = compute_landed_cost_allocations(&draft_lc, &comp_snapshot.stock_pickings);
            ui.add_space(6.0);
            ui.label(
                RichText::new("Live Allocation Preview (Original Value -> Added Cost -> New Unit Cost)")
                    .strong(),
            );
            if preview.is_empty() {
                empty_state_card(
                    ui,
                    &pal,
                    "No Receipt Pickings",
                    "Create or select a Receipt picking to preview landed cost allocation.",
                    "",
                );
            } else {
                let cols = vec![
                    TableColumn { header: "Product", numeric: false, width: 180.0 },
                    TableColumn { header: "Qty", numeric: true, width: 70.0 },
                    TableColumn { header: "Original Value", numeric: true, width: 110.0 },
                    TableColumn { header: "Added Landed Cost", numeric: true, width: 130.0 },
                    TableColumn { header: "New Unit Cost", numeric: true, width: 110.0 },
                ];
                let rows: Vec<Vec<String>> = preview
                    .iter()
                    .map(|a| {
                        vec![
                            a.product_name.clone(),
                            a.original_qty.to_string(),
                            format!("₹{}", a.original_value),
                            format!("₹{}", a.added_landed_cost),
                            format!("₹{}", a.new_unit_cost),
                        ]
                    })
                    .collect();
                let mut sel = None;
                data_table(ui, &pal, "lc_preview_tbl", &cols, &rows, &mut sel, None);

                ui.add_space(6.0);
                if primary_button(ui, &pal, "Post Landed Cost to Valuation & GL").clicked() {
                    post_draft = Some(draft_lc);
                }
            }
        });

        if let Some(draft_lc) = post_draft {
            let comp = self.active_company_mut();
            comp.landed_costs.push(draft_lc);
            let idx = comp.landed_costs.len() - 1;
            match post_landed_cost_in_company(comp, idx) {
                Ok(allocs) => {
                    msg = format!(
                        "Posted Landed Cost across {} lines (GL Voucher created).",
                        allocs.len()
                    );
                    self.persist();
                }
                Err(e) => msg = format!("Error: {}", e),
            }
        }

        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }

        let mut del_lc_idx: Option<usize> = None;
        let lc_len = self.active_company().landed_costs.len();
        if lc_len > 0 {
            ui.add_space(8.0);
            ui.label(RichText::new("Existing Landed Cost Documents").strong());
            for idx in 0..lc_len {
                let lc = &self.active_company().landed_costs[idx];
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&lc.name).strong());
                    ui.label(format!("{} | {} line(s)", lc.date, lc.cost_lines.len()));
                    status_badge(ui, &pal, &lc.state, if lc.state == "Posted" { UiTone::Success } else { UiTone::Neutral });
                    if lc.state != "Posted" && ui.button("🗑").on_hover_text("Delete draft landed cost").clicked() {
                        del_lc_idx = Some(idx);
                    }
                });
            }
        }
        if let Some(di) = del_lc_idx {
            self.active_company_mut().landed_costs.remove(di);
            self.persist();
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(freight_key, freight_amt);
            d.insert_temp(split_key, split_method);
            d.insert_temp(msg_key, msg);
        });
    }

    pub fn draw_traceability_report(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(
            RichText::new("Lot & Serial Traceability Report")
                .size(pal.heading_font_size)
                .strong(),
        );
        ui.add_space(6.0);

        let lot_key = egui::Id::new("trace_lot_query");
        let mut lot_query = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(lot_key))
            .unwrap_or_else(|| "LOT-2026-01".to_string());

        let comp = self.active_company();
        ui.horizontal_wrapped(|ui| {
            ui.label("Lot / Serial Code:");
            ui.add(egui::TextEdit::singleline(&mut lot_query).hint_text("Enter Lot or Serial"));
            for lot in &comp.stock_lots {
                if ui.selectable_label(lot_query == lot.code, &lot.code).clicked() {
                    lot_query = lot.code.clone();
                }
                let exp = check_lot_expiry(lot, "2026-12-12");
                let (lbl, tone) = match exp {
                    ExpiryStatus::Valid => ("Valid", UiTone::Success),
                    ExpiryStatus::AlertSoon => ("Expiring Soon", UiTone::Warning),
                    ExpiryStatus::Expired => ("Expired", UiTone::Danger),
                };
                status_badge(ui, &pal, lbl, tone);
            }
        });

        ui.add_space(8.0);
        let rows = build_lot_traceability_rows(&lot_query, &comp.stock_pickings, &comp.stock_locations);
        if rows.is_empty() {
            empty_state_card(
                ui,
                &pal,
                "No Traceability Moves",
                "No stock moves recorded yet for this lot/serial.",
                "",
            );
        } else {
            let cols = vec![
                TableColumn { header: "Date", numeric: false, width: 95.0 },
                TableColumn { header: "Picking", numeric: false, width: 110.0 },
                TableColumn { header: "Type", numeric: false, width: 110.0 },
                TableColumn { header: "From Location", numeric: false, width: 150.0 },
                TableColumn { header: "To Location", numeric: false, width: 150.0 },
                TableColumn { header: "Qty", numeric: true, width: 70.0 },
                TableColumn { header: "Partner", numeric: false, width: 150.0 },
            ];
            let tbl_rows: Vec<Vec<String>> = rows
                .iter()
                .map(|r| {
                    vec![
                        r.date.clone(),
                        r.picking_name.clone(),
                        r.picking_type.label().to_string(),
                        r.source_location.clone(),
                        r.dest_location.clone(),
                        r.qty.to_string(),
                        r.partner_name.clone(),
                    ]
                })
                .collect();
            let mut sel = None;
            data_table(ui, &pal, "trace_tbl", &cols, &tbl_rows, &mut sel, None);
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(lot_key, lot_query);
        });
    }
}
