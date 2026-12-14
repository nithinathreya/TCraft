//! Modern, compact, fully editable & persistent TCinventory screens:
//! Parts & BOMs, Location Tree & Serialized Stock, Build Orders, and Orders/RMA/Transfers.

use super::TCraftApp;
use crate::ui_engine::{primary_button, status_badge, UiPalette, UiTone};
use eframe::egui::{self, Context, RichText, Ui};
use rust_decimal::Decimal;
use tcraft_tcinventory::{
    add_stock, auto_allocate_build, can_build_quantity, complete_build_output,
    complete_return_order, complete_sales_shipment, complete_transfer_order, count_stock,
    create_build_order, finish_build, move_stock, parse_tcinventory_qr, rebuild_category_paths,
    rebuild_location_paths, receive_po_line, record_test_result, resolve_supplier_unit_price,
    serialize_stock, split_stock, take_stock, validate_bom_addition, BomLine, BuildOrder,
    BuildStatus, PartCategoryNode, PartSpec, PartTestTemplate, PoStatus, PurchaseOrder,
    PurchaseOrderLine, ReturnOrder, ReturnOrderLine, ReturnOutcome, SalesOrder,
    SalesOrderAllocation, SalesOrderLine, SalesOrderShipment, SoStatus, StockInstance,
    StockLocationNode, StockStatus, StockTestResult, SupplierPart, SupplierPriceBreak,
    TcBarcodePayload, TransferOrder,
};

fn parse_dec(s: &str, fallback: Decimal) -> Decimal {
    s.trim().parse::<Decimal>().unwrap_or(fallback)
}

fn dec_edit(ui: &mut Ui, val: &mut Decimal, width: f32) -> bool {
    let draft_id = ui.make_persistent_id(("dec_draft", val as *const Decimal as usize));
    let mut s = ui
        .ctx()
        .data_mut(|d| d.get_temp::<String>(draft_id))
        .unwrap_or_else(|| val.to_string());
    let resp = ui.add(egui::TextEdit::singleline(&mut s).desired_width(width));
    let mut changed = false;
    if resp.changed() {
        if let Ok(parsed) = s.trim().parse::<Decimal>() {
            if parsed != *val {
                *val = parsed;
                changed = true;
            }
        }
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, s));
    } else if resp.lost_focus() {
        if let Ok(parsed) = s.trim().parse::<Decimal>() {
            if parsed != *val {
                *val = parsed;
                changed = true;
            }
        }
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    } else if !resp.has_focus() {
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    }
    changed
}

fn status_tone(st: StockStatus) -> UiTone {
    match st {
        StockStatus::Ok => UiTone::Success,
        StockStatus::Attention | StockStatus::Returned => UiTone::Warning,
        StockStatus::Damaged | StockStatus::Rejected | StockStatus::Destroyed | StockStatus::Lost => {
            UiTone::Danger
        }
        StockStatus::Quarantined => UiTone::Primary,
    }
}

impl TCraftApp {
    /// 1. Hierarchical Parts, Categories, Multi-Level BOMs & QC Templates (Fully Editable).
    pub fn draw_tcinventory_parts(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let sel_cat_k = egui::Id::new("tci_sel_cat");
        let sel_part_k = egui::Id::new("tci_sel_part");
        let new_cat_k = egui::Id::new("tci_new_cat_name");
        let new_part_k = egui::Id::new("tci_new_part_name");
        let new_ipn_k = egui::Id::new("tci_new_part_ipn");
        let bom_sub_k = egui::Id::new("tci_bom_sub");
        let bom_qty_k = egui::Id::new("tci_bom_qty");
        let qc_name_k = egui::Id::new("tci_qc_name");
        let msg_k = egui::Id::new("tci_parts_msg");

        let mut sel_cat = ui.ctx().data_mut(|d| d.get_temp::<String>(sel_cat_k)).unwrap_or_default();
        let mut sel_part = ui.ctx().data_mut(|d| d.get_temp::<String>(sel_part_k)).unwrap_or_default();
        let mut new_cat = ui.ctx().data_mut(|d| d.get_temp::<String>(new_cat_k)).unwrap_or_default();
        let mut new_part = ui.ctx().data_mut(|d| d.get_temp::<String>(new_part_k)).unwrap_or_default();
        let mut new_ipn = ui.ctx().data_mut(|d| d.get_temp::<String>(new_ipn_k)).unwrap_or_default();
        let mut bom_sub = ui.ctx().data_mut(|d| d.get_temp::<String>(bom_sub_k)).unwrap_or_default();
        let mut bom_qty = ui.ctx().data_mut(|d| d.get_temp::<String>(bom_qty_k)).unwrap_or_else(|| "1".into());
        let mut qc_name = ui.ctx().data_mut(|d| d.get_temp::<String>(qc_name_k)).unwrap_or_default();
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_k)).unwrap_or_default();
        let mut dirty = false;

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Parts, Categories & BOMs").size(pal.heading_font_size).strong());
            ui.add_space(8.0);
            status_badge(
                ui,
                &pal,
                &format!(
                    "{} parts • {} categories",
                    self.active_company().tcinventory.parts.len(),
                    self.active_company().tcinventory.categories.len()
                ),
                UiTone::Primary,
            );
            if !msg.is_empty() {
                status_badge(ui, &pal, &msg, UiTone::Success);
            }
        });
        ui.add_space(4.0);

        let total_w = ui.available_width();
        let left_w = (total_w * 0.25).clamp(180.0, 260.0);
        ui.horizontal_top(|ui| {
            // Left: Compact Category Tree + Inline Edit Selected Category
            ui.vertical(|ui| {
                ui.set_width(left_w);
                ui.group(|ui| {
                    ui.label(RichText::new("Category Tree").strong().small());
                    if ui.selectable_label(sel_cat.is_empty(), "All Categories").clicked() {
                        sel_cat.clear();
                    }
                    let cats = self.active_company().tcinventory.categories.clone();
                    for cat in &cats {
                        let depth = cat.pathstring.matches('/').count();
                        let tag = if cat.structural { " [S]" } else { "" };
                        let label = format!("{}{}{}", "  ".repeat(depth), cat.name, tag);
                        if ui.selectable_label(sel_cat == cat.id, RichText::new(label).small()).clicked() {
                            sel_cat = cat.id.clone();
                        }
                    }
                    if !sel_cat.is_empty() {
                        let mut del_cat = false;
                        if let Some(ci) = self.active_company().tcinventory.categories.iter().position(|c| c.id == sel_cat) {
                            ui.separator();
                            let tci = &mut self.active_company_mut().tcinventory;
                            let mut name_changed = false;
                            if ui.add(egui::TextEdit::singleline(&mut tci.categories[ci].name).desired_width(left_w - 20.0)).lost_focus() {
                                name_changed = true;
                                dirty = true;
                            }
                            if ui.add(egui::TextEdit::singleline(&mut tci.categories[ci].description).hint_text("Description").desired_width(left_w - 20.0)).lost_focus() {
                                dirty = true;
                            }
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut tci.categories[ci].structural, "Struct").changed() {
                                    dirty = true;
                                }
                                if ui.small_button("🗑 Del").clicked() {
                                    del_cat = true;
                                }
                            });
                            if name_changed {
                                rebuild_category_paths(&mut tci.categories);
                            }
                        }
                        if del_cat {
                            self.active_company_mut().tcinventory.categories.retain(|c| c.id != sel_cat);
                            sel_cat.clear();
                            msg = "Deleted category.".into();
                            dirty = true;
                        }
                    }
                    ui.separator();
                    ui.add(egui::TextEdit::singleline(&mut new_cat).hint_text("New category...").desired_width(left_w - 20.0));
                    if ui.small_button("+ Add Category").clicked() {
                        let nm = if new_cat.trim().is_empty() {
                            format!("Category {}", cats.len() + 1)
                        } else {
                            new_cat.trim().to_string()
                        };
                        let parent_id = if sel_cat.is_empty() { None } else { Some(sel_cat.clone()) };
                        let tci = &mut self.active_company_mut().tcinventory;
                        tci.categories.push(PartCategoryNode {
                            id: crate::models::next_unique_id("cat"),
                            parent_id,
                            name: nm.clone(),
                            ..Default::default()
                        });
                        rebuild_category_paths(&mut tci.categories);
                        new_cat.clear();
                        msg = format!("Added category '{}'", nm);
                        dirty = true;
                    }
                });
            });

            // Right: Compact Parts Table + Full Part Editor + BOM & QC Editors
            ui.vertical(|ui| {
                ui.group(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut new_ipn).hint_text("IPN").desired_width(105.0));
                        ui.add(egui::TextEdit::singleline(&mut new_part).hint_text("Part name").desired_width(160.0));
                        if primary_button(ui, &pal, "+ Add Part").clicked() {
                            let idx = self.active_company().tcinventory.parts.len() + 1;
                            let nm = if new_part.trim().is_empty() { format!("Part #{}", idx) } else { new_part.trim().to_string() };
                            let ipn = if new_ipn.trim().is_empty() { format!("PRT-{:03}", idx) } else { new_ipn.trim().to_string() };
                            let pid = crate::models::next_unique_id("prt");
                            let cat_id = if sel_cat.is_empty() { None } else { Some(sel_cat.clone()) };
                            self.active_company_mut().tcinventory.parts.push(PartSpec {
                                id: pid.clone(),
                                category_id: cat_id,
                                name: nm.clone(),
                                ipn,
                                is_assembly: true,
                                is_component: true,
                                ..Default::default()
                            });
                            sel_part = pid;
                            new_part.clear();
                            new_ipn.clear();
                            msg = format!("Created part '{}'", nm);
                            dirty = true;
                        }
                    });
                    ui.add_space(4.0);

                    let tci_ro = self.active_company().tcinventory.clone();
                    if sel_part.is_empty() {
                        if let Some(first) = tci_ro.parts.first() {
                            sel_part = first.id.clone();
                        }
                    }

                    egui::ScrollArea::horizontal().id_salt("tci_parts_tbl_scroll").show(ui, |ui| {
                        egui::Grid::new("tci_parts_grid").striped(true).spacing([10.0, 3.0]).show(ui, |ui| {
                            for h in ["IPN", "Part Name", "Rev", "Flags", "Stock", "Can Build"] {
                                ui.label(RichText::new(h).strong().small());
                            }
                            ui.end_row();
                            for p in tci_ro.parts.iter().filter(|p| {
                                sel_cat.is_empty() || p.category_id.as_deref() == Some(sel_cat.as_str())
                            }) {
                                let avail = tci_ro.available_qty_for_part(&p.id, &today);
                                let buildable = can_build_quantity(&p.id, &tci_ro.boms, &tci_ro.parts, |pid| {
                                    tci_ro.available_qty_for_part(pid, &today)
                                });
                                let mut flags = Vec::new();
                                if p.is_assembly { flags.push("ASM"); }
                                if p.is_trackable { flags.push("SN"); }
                                if p.is_template { flags.push("TPL"); }
                                if p.is_component { flags.push("CMP"); }

                                if ui.selectable_label(sel_part == p.id, RichText::new(&p.ipn).monospace().small()).clicked() {
                                    sel_part = p.id.clone();
                                }
                                ui.label(RichText::new(&p.name).small());
                                ui.label(RichText::new(&p.revision).small());
                                ui.label(RichText::new(flags.join("·")).small());
                                ui.label(RichText::new(avail.to_string()).monospace().small());
                                ui.label(RichText::new(buildable.to_string()).monospace().small());
                                ui.end_row();
                            }
                        });
                    });
                });

                // Selected Part Inline Editor + BOM & QC
                if !sel_part.is_empty() {
                    let cat_opts: Vec<(Option<String>, String)> = std::iter::once((None, "— None —".to_string()))
                        .chain(
                            self.active_company()
                                .tcinventory
                                .categories
                                .iter()
                                .map(|c| (Some(c.id.clone()), c.pathstring.clone())),
                        )
                        .collect();
                    let mut del_part = false;
                    if let Some(pi) = self.active_company().tcinventory.parts.iter().position(|p| p.id == sel_part) {
                        ui.add_space(4.0);
                        ui.group(|ui| {
                            let p = &mut self.active_company_mut().tcinventory.parts[pi];
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("Edit Selected Part").strong().small());
                                ui.label(RichText::new("IPN:").small());
                                if ui.add(egui::TextEdit::singleline(&mut p.ipn).desired_width(100.0)).lost_focus() { dirty = true; }
                                ui.label(RichText::new("Name:").small());
                                if ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(160.0)).lost_focus() { dirty = true; }
                                ui.label(RichText::new("Rev:").small());
                                if ui.add(egui::TextEdit::singleline(&mut p.revision).desired_width(40.0)).lost_focus() { dirty = true; }
                                ui.label(RichText::new("Min Stock:").small());
                                if dec_edit(ui, &mut p.minimum_stock, 55.0) { dirty = true; }
                                if ui.small_button("🗑 Delete Part").clicked() { del_part = true; }
                            });
                            ui.horizontal_wrapped(|ui| {
                                let cur_cat_lbl = cat_opts.iter().find(|(id, _)| id == &p.category_id).map(|(_, l)| l.as_str()).unwrap_or("Category");
                                egui::ComboBox::from_id_salt("tci_edit_part_cat")
                                    .selected_text(cur_cat_lbl)
                                    .width(150.0)
                                    .show_ui(ui, |ui| {
                                        for (cid, clbl) in &cat_opts {
                                            if ui.selectable_value(&mut p.category_id, cid.clone(), clbl).changed() { dirty = true; }
                                        }
                                    });
                                if ui.checkbox(&mut p.is_assembly, "ASM").changed() { dirty = true; }
                                if ui.checkbox(&mut p.is_component, "CMP").changed() { dirty = true; }
                                if ui.checkbox(&mut p.is_trackable, "Serial").changed() { dirty = true; }
                                if ui.checkbox(&mut p.is_purchaseable, "Buy").changed() { dirty = true; }
                                if ui.checkbox(&mut p.is_salable, "Sell").changed() { dirty = true; }
                                if ui.checkbox(&mut p.is_template, "Tpl").changed() { dirty = true; }
                                if ui.checkbox(&mut p.locked, "Lock").changed() { dirty = true; }
                            });
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Notes:").small());
                                if ui.add(egui::TextEdit::singleline(&mut p.description).desired_width(360.0)).lost_focus() { dirty = true; }
                            });
                        });
                    }
                    if del_part {
                        self.active_company_mut().tcinventory.parts.retain(|p| p.id != sel_part);
                        sel_part.clear();
                        msg = "Deleted part.".into();
                        dirty = true;
                    } else {
                        let parts_opts: Vec<(String, String)> = self
                            .active_company()
                            .tcinventory
                            .parts
                            .iter()
                            .map(|p| (p.id.clone(), format!("{} ({})", p.name, p.ipn)))
                            .collect();
                        if bom_sub.is_empty() {
                            if let Some((pid, _)) = parts_opts.iter().find(|(id, _)| id != &sel_part) {
                                bom_sub = pid.clone();
                            }
                        }

                        ui.add_space(4.0);
                        ui.columns(2, |cols| {
                            cols[0].group(|ui| {
                                ui.label(RichText::new("BOM Lines (Editable & Cycle-Checked)").strong().small());
                                let mut del_bom_id: Option<String> = None;
                                for bi in 0..self.active_company().tcinventory.boms.len() {
                                    if self.active_company().tcinventory.boms[bi].parent_part_id != sel_part {
                                        continue;
                                    }
                                    let sub_id = self.active_company().tcinventory.boms[bi].sub_part_id.clone();
                                    let sub_name = parts_opts.iter().find(|(id, _)| id == &sub_id).map(|(_, n)| n.as_str()).unwrap_or(&sub_id);
                                    let bl = &mut self.active_company_mut().tcinventory.boms[bi];
                                    let mut line_changed = false;
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(RichText::new(sub_name).small());
                                        ui.label(RichText::new("×").small());
                                        if dec_edit(ui, &mut bl.quantity, 42.0) { line_changed = true; }
                                        ui.label(RichText::new("+%").small());
                                        if dec_edit(ui, &mut bl.overage_pct, 36.0) { line_changed = true; }
                                        if ui.checkbox(&mut bl.consumable, "Cons").changed() { line_changed = true; }
                                        if ui.checkbox(&mut bl.optional, "Opt").changed() { line_changed = true; }
                                        if ui.small_button("🗑").clicked() {
                                            del_bom_id = Some(bl.id.clone());
                                        }
                                    });
                                    if line_changed {
                                        bl.refresh_checksum();
                                        dirty = true;
                                    }
                                }
                                if let Some(bid) = del_bom_id {
                                    self.active_company_mut().tcinventory.boms.retain(|b| b.id != bid);
                                    dirty = true;
                                }
                                ui.horizontal_wrapped(|ui| {
                                    let cur_sub_lbl = parts_opts.iter().find(|(id, _)| id == &bom_sub).map(|(_, n)| n.as_str()).unwrap_or("Component");
                                    egui::ComboBox::from_id_salt("tci_bom_sub_combo")
                                        .selected_text(cur_sub_lbl)
                                        .width(140.0)
                                        .show_ui(ui, |ui| {
                                            for (pid, lbl) in &parts_opts {
                                                ui.selectable_value(&mut bom_sub, pid.clone(), lbl);
                                            }
                                        });
                                    ui.add(egui::TextEdit::singleline(&mut bom_qty).desired_width(45.0));
                                    if ui.small_button("+ Add BOM").clicked() {
                                        let tci = &mut self.active_company_mut().tcinventory;
                                        match validate_bom_addition(&tci.boms, &sel_part, &bom_sub) {
                                            Ok(()) => {
                                                let mut bl = BomLine {
                                                    id: crate::models::next_unique_id("bom"),
                                                    parent_part_id: sel_part.clone(),
                                                    sub_part_id: bom_sub.clone(),
                                                    quantity: parse_dec(&bom_qty, Decimal::ONE).max(Decimal::ONE),
                                                    ..Default::default()
                                                };
                                                bl.refresh_checksum();
                                                tci.boms.push(bl);
                                                msg = "Added BOM line.".into();
                                                dirty = true;
                                            }
                                            Err(e) => msg = e,
                                        }
                                    }
                                });
                            });

                            cols[1].group(|ui| {
                                ui.label(RichText::new("QC Test Templates (Editable)").strong().small());
                                let mut del_qc_id: Option<String> = None;
                                for ti in 0..self.active_company().tcinventory.test_templates.len() {
                                    if self.active_company().tcinventory.test_templates[ti].part_id != sel_part {
                                        continue;
                                    }
                                    let tt = &mut self.active_company_mut().tcinventory.test_templates[ti];
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.add(egui::TextEdit::singleline(&mut tt.test_name).desired_width(130.0)).lost_focus() { dirty = true; }
                                        if ui.checkbox(&mut tt.required, "Req").changed() { dirty = true; }
                                        if ui.checkbox(&mut tt.requires_value, "Val").changed() { dirty = true; }
                                        if ui.small_button("🗑").clicked() {
                                            del_qc_id = Some(tt.id.clone());
                                        }
                                    });
                                }
                                if let Some(tid) = del_qc_id {
                                    self.active_company_mut().tcinventory.test_templates.retain(|t| t.id != tid);
                                    dirty = true;
                                }
                                ui.horizontal_wrapped(|ui| {
                                    ui.add(egui::TextEdit::singleline(&mut qc_name).hint_text("Test name...").desired_width(135.0));
                                    if ui.small_button("+ Add QC").clicked() {
                                        let nm = if qc_name.trim().is_empty() { "Visual Inspection".into() } else { qc_name.trim().to_string() };
                                        self.active_company_mut().tcinventory.test_templates.push(PartTestTemplate {
                                            id: crate::models::next_unique_id("tt"),
                                            part_id: sel_part.clone(),
                                            test_name: nm.clone(),
                                            required: true,
                                            ..Default::default()
                                        });
                                        qc_name.clear();
                                        msg = format!("Added QC template '{}'", nm);
                                        dirty = true;
                                    }
                                });
                            });
                        });
                    }
                }
            });
        });

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_cat_k, sel_cat);
            d.insert_temp(sel_part_k, sel_part);
            d.insert_temp(new_cat_k, new_cat);
            d.insert_temp(new_part_k, new_part);
            d.insert_temp(new_ipn_k, new_ipn);
            d.insert_temp(bom_sub_k, bom_sub);
            d.insert_temp(bom_qty_k, bom_qty);
            d.insert_temp(qc_name_k, qc_name);
            d.insert_temp(msg_k, msg);
        });
    }

    /// 2. Hierarchical Stock Locations, Serialized Stock Instances & Audit History (Fully Editable).
    pub fn draw_tcinventory_stock(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let ts = chrono::Utc::now().to_rfc3339();

        let sel_loc_k = egui::Id::new("tci_sel_loc");
        let sel_inst_k = egui::Id::new("tci_sel_inst");
        let new_loc_k = egui::Id::new("tci_new_loc");
        let qty_k = egui::Id::new("tci_act_qty");
        let ser_k = egui::Id::new("tci_act_ser");
        let dest_k = egui::Id::new("tci_act_dest");
        let qr_k = egui::Id::new("tci_qr_scan");
        let msg_k = egui::Id::new("tci_stock_msg");

        let mut sel_loc = ui.ctx().data_mut(|d| d.get_temp::<String>(sel_loc_k)).unwrap_or_default();
        let mut sel_inst = ui.ctx().data_mut(|d| d.get_temp::<String>(sel_inst_k)).unwrap_or_default();
        let mut new_loc = ui.ctx().data_mut(|d| d.get_temp::<String>(new_loc_k)).unwrap_or_default();
        let mut qty_s = ui.ctx().data_mut(|d| d.get_temp::<String>(qty_k)).unwrap_or_else(|| "5".into());
        let mut ser_s = ui.ctx().data_mut(|d| d.get_temp::<String>(ser_k)).unwrap_or_default();
        let mut dest_loc = ui.ctx().data_mut(|d| d.get_temp::<String>(dest_k)).unwrap_or_default();
        let mut qr_s = ui.ctx().data_mut(|d| d.get_temp::<String>(qr_k)).unwrap_or_default();
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_k)).unwrap_or_default();
        let mut dirty = false;

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Location Tree & Serialized Stock").size(pal.heading_font_size).strong());
            ui.add_space(8.0);
            ui.add(egui::TextEdit::singleline(&mut qr_s).hint_text("Scan QR JSON or barcode...").desired_width(185.0));
            if ui.small_button("Scan").clicked() {
                match parse_tcinventory_qr(&qr_s) {
                    TcBarcodePayload::StockItem(id) => { sel_inst = id.clone(); msg = format!("Jumped to stock {}", id); }
                    TcBarcodePayload::StockLocation(id) => { sel_loc = id.clone(); msg = format!("Filtered bin {}", id); }
                    TcBarcodePayload::Part(id) => { msg = format!("Scanned part {}", id); }
                    TcBarcodePayload::Build(id) => { msg = format!("Scanned build {}", id); }
                    TcBarcodePayload::SalesOrder(id) => { msg = format!("Scanned SO {}", id); }
                    TcBarcodePayload::PurchaseOrder(id) => { msg = format!("Scanned PO {}", id); }
                    TcBarcodePayload::External(raw) => { msg = format!("External barcode: {}", raw); }
                }
            }
            if !msg.is_empty() {
                status_badge(ui, &pal, &msg, UiTone::Success);
            }
        });
        ui.add_space(4.0);

        let total_w = ui.available_width();
        let left_w = (total_w * 0.24).clamp(170.0, 240.0);
        ui.horizontal_top(|ui| {
            // Left: Location Tree + Inline Edit
            ui.vertical(|ui| {
                ui.set_width(left_w);
                ui.group(|ui| {
                    ui.label(RichText::new("Stock Locations").strong().small());
                    if ui.selectable_label(sel_loc.is_empty(), "All Locations").clicked() {
                        sel_loc.clear();
                    }
                    let locs = self.active_company().tcinventory.locations.clone();
                    for l in &locs {
                        let depth = l.pathstring.matches('/').count();
                        let label = format!("{}{}", "  ".repeat(depth), l.name);
                        if ui.selectable_label(sel_loc == l.id, RichText::new(label).small()).clicked() {
                            sel_loc = l.id.clone();
                        }
                    }
                    if !sel_loc.is_empty() {
                        let mut del_loc = false;
                        if let Some(li) = self.active_company().tcinventory.locations.iter().position(|l| l.id == sel_loc) {
                            ui.separator();
                            let tci = &mut self.active_company_mut().tcinventory;
                            let mut renamed = false;
                            if ui.add(egui::TextEdit::singleline(&mut tci.locations[li].name).desired_width(left_w - 20.0)).lost_focus() {
                                renamed = true;
                                dirty = true;
                            }
                            if ui.add(egui::TextEdit::singleline(&mut tci.locations[li].description).hint_text("Description").desired_width(left_w - 20.0)).lost_focus() {
                                dirty = true;
                            }
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut tci.locations[li].structural, "Struct").changed() { dirty = true; }
                                if ui.small_button("🗑 Del").clicked() { del_loc = true; }
                            });
                            if renamed {
                                rebuild_location_paths(&mut tci.locations);
                            }
                        }
                        if del_loc {
                            self.active_company_mut().tcinventory.locations.retain(|l| l.id != sel_loc);
                            sel_loc.clear();
                            msg = "Deleted location.".into();
                            dirty = true;
                        }
                    }
                    ui.separator();
                    ui.add(egui::TextEdit::singleline(&mut new_loc).hint_text("New bin...").desired_width(left_w - 20.0));
                    if ui.small_button("+ Add Location").clicked() {
                        let nm = if new_loc.trim().is_empty() { format!("Bin-{}", locs.len() + 1) } else { new_loc.trim().to_string() };
                        let parent_id = if sel_loc.is_empty() { None } else { Some(sel_loc.clone()) };
                        let tci = &mut self.active_company_mut().tcinventory;
                        tci.locations.push(StockLocationNode {
                            id: crate::models::next_unique_id("loc"),
                            parent_id,
                            name: nm.clone(),
                            ..Default::default()
                        });
                        rebuild_location_paths(&mut tci.locations);
                        new_loc.clear();
                        msg = format!("Added location '{}'", nm);
                        dirty = true;
                    }
                });
            });

            // Right: Action Bar + Table + Selected Lot Editor + Audit Timeline
            ui.vertical(|ui| {
                let tci_ro = self.active_company().tcinventory.clone();
                if sel_inst.is_empty() {
                    if let Some(first) = tci_ro.stock_instances.first() {
                        sel_inst = first.id.clone();
                    }
                }
                if dest_loc.is_empty() {
                    if let Some(l) = tci_ro.locations.iter().find(|l| !l.structural) {
                        dest_loc = l.id.clone();
                    }
                }

                ui.group(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        if primary_button(ui, &pal, "+ Add Lot").clicked() {
                            let part_id = tci_ro.parts.first().map(|p| p.id.clone()).unwrap_or_default();
                            let loc_id = if !sel_loc.is_empty() { sel_loc.clone() } else { dest_loc.clone() };
                            let nid = crate::models::next_unique_id("si");
                            self.active_company_mut().tcinventory.stock_instances.push(StockInstance {
                                id: nid.clone(),
                                part_id,
                                location_id: loc_id,
                                batch: format!("B-{}", today),
                                quantity: parse_dec(&qty_s, Decimal::from(10)),
                                status: StockStatus::Ok,
                                unit_purchase_price: Decimal::from(100),
                                created_at: today.clone(),
                                ..Default::default()
                            });
                            sel_inst = nid;
                            msg = "Added stock lot.".into();
                            dirty = true;
                        }
                        ui.label(RichText::new("Qty:").small());
                        ui.add(egui::TextEdit::singleline(&mut qty_s).desired_width(46.0));
                        if ui.small_button("Add").clicked() {
                            let tci = &mut self.active_company_mut().tcinventory;
                            match add_stock(&mut tci.stock_instances, &mut tci.stock_history, &sel_inst, parse_dec(&qty_s, Decimal::ONE), "Manual add", "admin", &ts) {
                                Ok(()) => { msg = "Added stock.".into(); dirty = true; }
                                Err(e) => msg = e,
                            }
                        }
                        if ui.small_button("Take").clicked() {
                            let tci = &mut self.active_company_mut().tcinventory;
                            match take_stock(&mut tci.stock_instances, &mut tci.stock_history, &sel_inst, parse_dec(&qty_s, Decimal::ONE), "Manual take", "admin", &ts) {
                                Ok(()) => { msg = "Removed stock.".into(); dirty = true; }
                                Err(e) => msg = e,
                            }
                        }
                        if ui.small_button("Count").clicked() {
                            let tci = &mut self.active_company_mut().tcinventory;
                            match count_stock(&mut tci.stock_instances, &mut tci.stock_history, &sel_inst, parse_dec(&qty_s, Decimal::ZERO), &today, "Stocktake", "admin", &ts) {
                                Ok(v) => { msg = format!("Counted (var {}).", v); dirty = true; }
                                Err(e) => msg = e,
                            }
                        }
                        if ui.small_button("Split").clicked() {
                            let cid = crate::models::next_unique_id("si");
                            let tci = &mut self.active_company_mut().tcinventory;
                            match split_stock(&mut tci.stock_instances, &mut tci.stock_history, &sel_inst, parse_dec(&qty_s, Decimal::ONE), cid.clone(), None, "admin", &ts) {
                                Ok(_) => { msg = format!("Split into {}", cid); dirty = true; }
                                Err(e) => msg = e,
                            }
                        }
                        let dest_lbl = tci_ro.locations.iter().find(|l| l.id == dest_loc).map(|l| l.name.as_str()).unwrap_or("Dest Bin");
                        egui::ComboBox::from_id_salt("tci_move_dest_combo")
                            .selected_text(dest_lbl)
                            .width(105.0)
                            .show_ui(ui, |ui| {
                                for l in &tci_ro.locations {
                                    ui.selectable_value(&mut dest_loc, l.id.clone(), &l.pathstring);
                                }
                            });
                        if ui.small_button("Move →").clicked() {
                            let tci = &mut self.active_company_mut().tcinventory;
                            match move_stock(&mut tci.stock_instances, &mut tci.stock_history, &sel_inst, parse_dec(&qty_s, Decimal::ONE), &dest_loc, None, "admin", &ts) {
                                Ok(_) => { msg = "Moved stock.".into(); dirty = true; }
                                Err(e) => msg = e,
                            }
                        }
                        ui.add(egui::TextEdit::singleline(&mut ser_s).hint_text("SN1,SN2").desired_width(82.0));
                        if ui.small_button("Serialize").clicked() {
                            let serials: Vec<String> = ser_s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
                            let tci = &mut self.active_company_mut().tcinventory;
                            match serialize_stock(&mut tci.stock_instances, &mut tci.stock_history, &sel_inst, &serials, "sn", "admin", &ts) {
                                Ok(ids) => { msg = format!("Serialized {} unit(s).", ids.len()); ser_s.clear(); dirty = true; }
                                Err(e) => msg = e,
                            }
                        }
                        if ui.small_button("QC Pass").clicked() {
                            let tci = &mut self.active_company_mut().tcinventory;
                            let res = StockTestResult {
                                test_name: "Power-On Self Test".into(),
                                passed: true,
                                value: "PASS".into(),
                                notes: "Recorded via Stock screen".into(),
                                timestamp_utc: ts.clone(),
                                user: "admin".into(),
                            };
                            match record_test_result(&mut tci.stock_instances, &mut tci.stock_history, &sel_inst, res) {
                                Ok(()) => { msg = "Recorded QC PASS.".into(); dirty = true; }
                                Err(e) => msg = e,
                            }
                        }
                    });
                });

                ui.add_space(4.0);
                ui.group(|ui| {
                    egui::ScrollArea::horizontal().id_salt("tci_stock_tbl_scroll").show(ui, |ui| {
                        egui::Grid::new("tci_stock_grid").striped(true).spacing([10.0, 3.0]).show(ui, |ui| {
                            for h in ["ID", "Part", "Location", "Batch / S/N", "Qty", "Status", "Expiry"] {
                                ui.label(RichText::new(h).strong().small());
                            }
                            ui.end_row();
                            for si in tci_ro.stock_instances.iter().filter(|i| sel_loc.is_empty() || i.location_id == sel_loc) {
                                let p_name = tci_ro.parts.iter().find(|p| p.id == si.part_id).map(|p| p.name.as_str()).unwrap_or(&si.part_id);
                                let l_name = tci_ro.locations.iter().find(|l| l.id == si.location_id).map(|l| l.name.as_str()).unwrap_or(&si.location_id);
                                if ui.selectable_label(sel_inst == si.id, RichText::new(&si.id).monospace().small()).clicked() {
                                    sel_inst = si.id.clone();
                                }
                                ui.label(RichText::new(p_name).small());
                                ui.label(RichText::new(l_name).small());
                                let bs = si.serial.as_deref().map(|s| format!("S/N: {}", s)).unwrap_or_else(|| si.batch.clone());
                                ui.label(RichText::new(bs).monospace().small());
                                ui.label(RichText::new(si.quantity.to_string()).monospace().small());
                                status_badge(ui, &pal, si.status.label(), status_tone(si.status));
                                let exp = si.expiry_date.as_deref().unwrap_or("—");
                                let exp_lbl = if si.is_expired(&today) { format!("⚠ {}", exp) } else { exp.to_string() };
                                ui.label(RichText::new(exp_lbl).small());
                                ui.end_row();
                            }
                        });
                    });
                });

                // Inline Editor for Selected Stock Instance
                if let Some(ii) = self.active_company().tcinventory.stock_instances.iter().position(|i| i.id == sel_inst) {
                    let mut del_si = false;
                    let part_opts: Vec<(String, String)> = tci_ro.parts.iter().map(|p| (p.id.clone(), p.name.clone())).collect();
                    let loc_opts: Vec<(String, String)> = tci_ro.locations.iter().map(|l| (l.id.clone(), l.pathstring.clone())).collect();
                    ui.add_space(4.0);
                    ui.group(|ui| {
                        let si = &mut self.active_company_mut().tcinventory.stock_instances[ii];
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(format!("Edit Lot {}", si.id)).strong().small());
                            let cur_p = part_opts.iter().find(|(id, _)| id == &si.part_id).map(|(_, n)| n.as_str()).unwrap_or("Part");
                            egui::ComboBox::from_id_salt("tci_edit_si_part")
                                .selected_text(cur_p)
                                .width(135.0)
                                .show_ui(ui, |ui| {
                                    for (pid, pname) in &part_opts {
                                        if ui.selectable_value(&mut si.part_id, pid.clone(), pname).changed() { dirty = true; }
                                    }
                                });
                            let cur_l = loc_opts.iter().find(|(id, _)| id == &si.location_id).map(|(_, n)| n.as_str()).unwrap_or("Loc");
                            egui::ComboBox::from_id_salt("tci_edit_si_loc")
                                .selected_text(cur_l)
                                .width(135.0)
                                .show_ui(ui, |ui| {
                                    for (lid, lname) in &loc_opts {
                                        if ui.selectable_value(&mut si.location_id, lid.clone(), lname).changed() { dirty = true; }
                                    }
                                });
                            egui::ComboBox::from_id_salt("tci_edit_si_status")
                                .selected_text(si.status.label())
                                .width(95.0)
                                .show_ui(ui, |ui| {
                                    for st in StockStatus::all() {
                                        if ui.selectable_value(&mut si.status, *st, st.label()).changed() { dirty = true; }
                                    }
                                });
                            if ui.small_button("🗑 Delete Lot").clicked() { del_si = true; }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Batch:").small());
                            if ui.add(egui::TextEdit::singleline(&mut si.batch).desired_width(90.0)).lost_focus() { dirty = true; }
                            ui.label(RichText::new("Unit Cost ₹:").small());
                            if dec_edit(ui, &mut si.unit_purchase_price, 65.0) { dirty = true; }
                            ui.label(RichText::new("Expiry:").small());
                            let mut exp_s = si.expiry_date.clone().unwrap_or_default();
                            if ui.add(egui::TextEdit::singleline(&mut exp_s).hint_text("YYYY-MM-DD").desired_width(88.0)).lost_focus() {
                                si.expiry_date = if exp_s.trim().is_empty() { None } else { Some(exp_s.trim().to_string()) };
                                dirty = true;
                            }
                            ui.label(RichText::new("Notes:").small());
                            if ui.add(egui::TextEdit::singleline(&mut si.notes).desired_width(150.0)).lost_focus() { dirty = true; }
                        });
                    });
                    if del_si {
                        self.active_company_mut().tcinventory.stock_instances.retain(|i| i.id != sel_inst);
                        sel_inst.clear();
                        msg = "Deleted stock lot.".into();
                        dirty = true;
                    }
                }

                ui.add_space(4.0);
                ui.collapsing(format!("Audit History Timeline ({} entries)", tci_ro.stock_history.len()), |ui| {
                    for h in tci_ro.stock_history.iter().rev().take(12) {
                        ui.label(RichText::new(format!("[{}] {} — Δ {} → {} ({})", h.code.label(), h.instance_id, h.delta_qty, h.new_qty, h.notes)).monospace().small());
                    }
                });
            });
        });

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_loc_k, sel_loc);
            d.insert_temp(sel_inst_k, sel_inst);
            d.insert_temp(new_loc_k, new_loc);
            d.insert_temp(qty_k, qty_s);
            d.insert_temp(ser_k, ser_s);
            d.insert_temp(dest_k, dest_loc);
            d.insert_temp(qr_k, qr_s);
            d.insert_temp(msg_k, msg);
        });
    }

    /// 3. Build Orders, FEFO Auto-Allocation, QC Gate & Output Costing (Fully Editable).
    pub fn draw_tcinventory_builds(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let ts = chrono::Utc::now().to_rfc3339();
        let msg_k = egui::Id::new("tci_builds_msg");
        let skip_qc_k = egui::Id::new("tci_builds_skip_qc");
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_k)).unwrap_or_default();
        let mut skip_qc = ui.ctx().data_mut(|d| d.get_temp::<bool>(skip_qc_k)).unwrap_or(false);
        let mut dirty = false;

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Build Orders & FEFO Allocation").size(pal.heading_font_size).strong());
            ui.add_space(8.0);
            if primary_button(ui, &pal, "+ New Build Order").clicked() {
                let tci = &mut self.active_company_mut().tcinventory;
                let part_id = tci.parts.iter().find(|p| p.is_assembly).or_else(|| tci.parts.first()).map(|p| p.id.clone()).unwrap_or_default();
                let dest = tci.locations.iter().find(|l| !l.structural).map(|l| l.id.clone()).unwrap_or_default();
                let idx = tci.build_orders.len() + 1;
                let bid = crate::models::next_unique_id("bo");
                let (bo, lines) = create_build_order(
                    BuildOrder {
                        id: bid,
                        reference: format!("BO-2026-{:03}", idx),
                        part_id,
                        destination_location_id: dest,
                        quantity: Decimal::from(5),
                        overhead_cost: Decimal::from(250),
                        status: BuildStatus::Pending,
                        created_at: today.clone(),
                        target_date: today.clone(),
                        ..Default::default()
                    },
                    &tci.boms,
                );
                tci.build_orders.push(bo);
                tci.build_lines.extend(lines);
                msg = "Created new Build Order.".into();
                dirty = true;
            }
            ui.checkbox(&mut skip_qc, "Admin Override QC Gate");
            if !msg.is_empty() {
                status_badge(ui, &pal, &msg, UiTone::Success);
            }
        });
        ui.add_space(4.0);

        let part_opts: Vec<(String, String)> = self.active_company().tcinventory.parts.iter().map(|p| (p.id.clone(), p.name.clone())).collect();
        let loc_opts: Vec<(String, String)> = self.active_company().tcinventory.locations.iter().map(|l| (l.id.clone(), l.pathstring.clone())).collect();
        let mut del_bo_idx: Option<usize> = None;

        let bo_count = self.active_company().tcinventory.build_orders.len();
        for idx in 0..bo_count {
            let bo = self.active_company().tcinventory.build_orders[idx].clone();
            let lines: Vec<_> = self.active_company().tcinventory.build_lines.iter().filter(|l| l.build_id == bo.id).cloned().collect();

            ui.group(|ui| {
                ui.horizontal_wrapped(|ui| {
                    let bo_mut = &mut self.active_company_mut().tcinventory.build_orders[idx];
                    if ui.add(egui::TextEdit::singleline(&mut bo_mut.reference).desired_width(105.0)).lost_focus() { dirty = true; }
                    let cur_p = part_opts.iter().find(|(id, _)| id == &bo_mut.part_id).map(|(_, n)| n.as_str()).unwrap_or("Part");
                    egui::ComboBox::from_id_salt(("tci_bo_part", &bo.id))
                        .selected_text(cur_p)
                        .width(135.0)
                        .show_ui(ui, |ui| {
                            for (pid, pname) in &part_opts {
                                if ui.selectable_value(&mut bo_mut.part_id, pid.clone(), pname).changed() { dirty = true; }
                            }
                        });
                    ui.label(RichText::new("Qty:").small());
                    if dec_edit(ui, &mut bo_mut.quantity, 48.0) { dirty = true; }
                    ui.label(RichText::new("OH ₹:").small());
                    if dec_edit(ui, &mut bo_mut.overhead_cost, 60.0) { dirty = true; }
                    let cur_l = loc_opts.iter().find(|(id, _)| id == &bo_mut.destination_location_id).map(|(_, n)| n.as_str()).unwrap_or("Dest");
                    egui::ComboBox::from_id_salt(("tci_bo_loc", &bo.id))
                        .selected_text(cur_l)
                        .width(120.0)
                        .show_ui(ui, |ui| {
                            for (lid, lname) in &loc_opts {
                                if ui.selectable_value(&mut bo_mut.destination_location_id, lid.clone(), lname).changed() { dirty = true; }
                            }
                        });
                    status_badge(
                        ui,
                        &pal,
                        bo.status.label(),
                        match bo.status {
                            BuildStatus::Complete => UiTone::Success,
                            BuildStatus::Production => UiTone::Primary,
                            BuildStatus::OnHold => UiTone::Warning,
                            BuildStatus::Cancelled => UiTone::Danger,
                            BuildStatus::Pending => UiTone::Neutral,
                        },
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    let bo_mut = &mut self.active_company_mut().tcinventory.build_orders[idx];
                    ui.label(RichText::new("Target:").small());
                    if ui.add(egui::TextEdit::singleline(&mut bo_mut.target_date).desired_width(88.0)).lost_focus() { dirty = true; }
                    ui.label(RichText::new("Notes:").small());
                    if ui.add(egui::TextEdit::singleline(&mut bo_mut.notes).desired_width(150.0)).lost_focus() { dirty = true; }
                    if ui.small_button("Auto-Allocate (FEFO)").clicked() {
                        let tci = &mut self.active_company_mut().tcinventory;
                        let shortages = auto_allocate_build(&bo.id, &mut tci.build_lines, &mut tci.build_allocations, &tci.boms, &tci.stock_instances, &today);
                        if tci.build_orders[idx].status == BuildStatus::Pending {
                            tci.build_orders[idx].status = BuildStatus::Production;
                        }
                        msg = if shortages.is_empty() { format!("Allocated 100% FEFO stock for {}", bo.reference) } else { format!("Allocated with {} shortage(s)", shortages.len()) };
                        dirty = true;
                    }
                    if ui.small_button("Complete Output").clicked() {
                        let out_id = crate::models::next_unique_id("fg");
                        let rem = (bo.quantity - bo.completed).max(Decimal::ONE);
                        let tci = &mut self.active_company_mut().tcinventory;
                        let mut bo_tmp = tci.build_orders[idx].clone();
                        match complete_build_output(
                            &mut bo_tmp,
                            &mut tci.build_lines,
                            &mut tci.build_allocations,
                            &mut tci.stock_instances,
                            &mut tci.stock_history,
                            &tci.test_templates,
                            out_id,
                            rem,
                            format!("FG-{}", bo.reference),
                            skip_qc,
                            "admin",
                            &ts,
                        ) {
                            Ok(post) => {
                                tci.build_orders[idx] = bo_tmp;
                                msg = format!("Minted {} @ ₹{}/unit (RM ₹{}, OH ₹{})", post.output_qty, post.unit_cost, post.raw_material_cost, post.overhead_cost);
                                dirty = true;
                            }
                            Err(e) => msg = e,
                        }
                    }
                    if bo.status != BuildStatus::Complete && ui.small_button("Finish").clicked() {
                        let all_clone = self.active_company().tcinventory.build_orders.clone();
                        match finish_build(&mut self.active_company_mut().tcinventory.build_orders[idx], &all_clone) {
                            Ok(()) => { msg = format!("Finished {}", bo.reference); dirty = true; }
                            Err(e) => msg = e,
                        }
                    }
                    if ui.small_button("🗑").clicked() {
                        del_bo_idx = Some(idx);
                    }
                });
                for l in &lines {
                    let pname = part_opts.iter().find(|(id, _)| id == &l.sub_part_id).map(|(_, n)| n.as_str()).unwrap_or(&l.sub_part_id);
                    let frac = if l.required_qty > Decimal::ZERO {
                        (crate::models::dec_to_f64(l.allocated_qty) / crate::models::dec_to_f64(l.required_qty)).clamp(0.0, 1.0) as f32
                    } else {
                        1.0
                    };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("  {} ({}/{})", pname, l.allocated_qty, l.required_qty)).small());
                        ui.add(egui::ProgressBar::new(frac).desired_width(130.0));
                    });
                }
            });
        }
        if let Some(di) = del_bo_idx {
            let bid = self.active_company().tcinventory.build_orders[di].id.clone();
            let tci = &mut self.active_company_mut().tcinventory;
            tci.build_orders.remove(di);
            tci.build_lines.retain(|l| l.build_id != bid);
            tci.build_allocations.retain(|a| a.build_id != bid);
            msg = "Deleted Build Order.".into();
            dirty = true;
        }

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(msg_k, msg);
            d.insert_temp(skip_qc_k, skip_qc);
        });
    }

    /// 4. Tabbed Orders: Purchase Orders, Sales Orders, RMA Returns, Transfers & Supplier Pricing (ALL Editable).
    pub fn draw_tcinventory_orders(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let ts = chrono::Utc::now().to_rfc3339();
        let tab_k = egui::Id::new("tci_orders_tab");
        let msg_k = egui::Id::new("tci_orders_msg");
        let qty_k = egui::Id::new("tci_orders_qty");
        let recv_qty_k = egui::Id::new("tci_po_recv_qty");
        let mut tab = ui.ctx().data_mut(|d| d.get_temp::<usize>(tab_k)).unwrap_or(0usize);
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_k)).unwrap_or_default();
        let mut qty_s = ui.ctx().data_mut(|d| d.get_temp::<String>(qty_k)).unwrap_or_else(|| "10".into());
        let mut recv_s = ui.ctx().data_mut(|d| d.get_temp::<String>(recv_qty_k)).unwrap_or_else(|| "5".into());
        let mut dirty = false;

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Orders, Shipments, RMA & Pricing").size(pal.heading_font_size).strong());
            ui.add_space(8.0);
            for (i, label) in ["Purchase Orders", "Sales Orders", "RMA Returns", "Transfers", "Supplier Pricing"].iter().enumerate() {
                if ui.selectable_label(tab == i, *label).clicked() {
                    tab = i;
                }
            }
            if !msg.is_empty() {
                status_badge(ui, &pal, &msg, UiTone::Success);
            }
        });
        ui.separator();

        let part_opts: Vec<(String, String)> = self.active_company().tcinventory.parts.iter().map(|p| (p.id.clone(), format!("{} ({})", p.name, p.ipn))).collect();
        let loc_opts: Vec<(String, String)> = self.active_company().tcinventory.locations.iter().map(|l| (l.id.clone(), l.pathstring.clone())).collect();
        let si_opts: Vec<(String, String)> = self.active_company().tcinventory.stock_instances.iter().map(|i| (i.id.clone(), format!("{} (qty {})", i.id, i.quantity))).collect();

        match tab {
            // ---------------- PURCHASE ORDERS ----------------
            0 => {
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, &pal, "+ New Purchase Order").clicked() {
                        let tci = &mut self.active_company_mut().tcinventory;
                        let idx = tci.purchase_orders.len() + 1;
                        let part_id = tci.parts.first().map(|p| p.id.clone()).unwrap_or_default();
                        let loc_id = tci.locations.iter().find(|l| !l.structural).map(|l| l.id.clone()).unwrap_or_default();
                        tci.purchase_orders.push(PurchaseOrder {
                            id: crate::models::next_unique_id("po"),
                            reference: format!("PO-2026-{:03}", 100 + idx),
                            supplier_name: "New Supplier".into(),
                            status: PoStatus::Pending,
                            order_date: today.clone(),
                            target_date: today.clone(),
                            lines: vec![PurchaseOrderLine {
                                id: crate::models::next_unique_id("pol"),
                                part_id,
                                quantity: Decimal::from(10),
                                unit_price: Decimal::from(100),
                                destination_location_id: loc_id,
                                ..Default::default()
                            }],
                            ..Default::default()
                        });
                        msg = "Created editable PO.".into();
                        dirty = true;
                    }
                    ui.label(RichText::new("Receive Qty:").small());
                    ui.add(egui::TextEdit::singleline(&mut recv_s).desired_width(50.0));
                });

                let mut del_po_idx: Option<usize> = None;
                let po_len = self.active_company().tcinventory.purchase_orders.len();
                for i in 0..po_len {
                    let po_id = self.active_company().tcinventory.purchase_orders[i].id.clone();
                    let po_ref = self.active_company().tcinventory.purchase_orders[i].reference.clone();
                    ui.group(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            let po = &mut self.active_company_mut().tcinventory.purchase_orders[i];
                            ui.label(RichText::new("Ref:").small());
                            if ui.add(egui::TextEdit::singleline(&mut po.reference).desired_width(105.0)).lost_focus() { dirty = true; }
                            ui.label(RichText::new("Supplier:").small());
                            if ui.add(egui::TextEdit::singleline(&mut po.supplier_name).desired_width(155.0)).lost_focus() { dirty = true; }
                            ui.label(RichText::new("Order:").small());
                            if ui.add(egui::TextEdit::singleline(&mut po.order_date).desired_width(84.0)).lost_focus() { dirty = true; }
                            ui.label(RichText::new("Target:").small());
                            if ui.add(egui::TextEdit::singleline(&mut po.target_date).desired_width(84.0)).lost_focus() { dirty = true; }
                            egui::ComboBox::from_id_salt(("tci_po_st", &po_id))
                                .selected_text(po.status.label())
                                .width(92.0)
                                .show_ui(ui, |ui| {
                                    for st in [PoStatus::Pending, PoStatus::Placed, PoStatus::OnHold, PoStatus::Complete, PoStatus::Cancelled, PoStatus::Lost, PoStatus::Returned] {
                                        if ui.selectable_value(&mut po.status, st, st.label()).changed() { dirty = true; }
                                    }
                                });
                            if ui.small_button("+ Add Line").clicked() {
                                let part_id = part_opts.first().map(|(id, _)| id.clone()).unwrap_or_default();
                                let loc_id = loc_opts.last().map(|(id, _)| id.clone()).unwrap_or_default();
                                po.lines.push(PurchaseOrderLine {
                                    id: crate::models::next_unique_id("pol"),
                                    part_id,
                                    quantity: Decimal::from(10),
                                    unit_price: Decimal::from(100),
                                    destination_location_id: loc_id,
                                    ..Default::default()
                                });
                                dirty = true;
                            }
                            if ui.small_button("🗑").clicked() {
                                del_po_idx = Some(i);
                            }
                        });

                        let mut del_line_idx: Option<usize> = None;
                        let mut recv_req: Option<(String, String, Decimal)> = None;
                        let lines_len = self.active_company().tcinventory.purchase_orders[i].lines.len();
                        for li in 0..lines_len {
                            let line_mut = &mut self.active_company_mut().tcinventory.purchase_orders[i].lines[li];
                            ui.horizontal_wrapped(|ui| {
                                let cur_p = part_opts.iter().find(|(id, _)| id == &line_mut.part_id).map(|(_, n)| n.as_str()).unwrap_or("Part");
                                egui::ComboBox::from_id_salt(("tci_pol_part", &line_mut.id))
                                    .selected_text(cur_p)
                                    .width(150.0)
                                    .show_ui(ui, |ui| {
                                        for (pid, pname) in &part_opts {
                                            if ui.selectable_value(&mut line_mut.part_id, pid.clone(), pname).changed() { dirty = true; }
                                        }
                                    });
                                ui.label(RichText::new("Qty:").small());
                                if dec_edit(ui, &mut line_mut.quantity, 48.0) { dirty = true; }
                                ui.label(RichText::new("Rate ₹:").small());
                                if dec_edit(ui, &mut line_mut.unit_price, 62.0) { dirty = true; }
                                let cur_l = loc_opts.iter().find(|(id, _)| id == &line_mut.destination_location_id).map(|(_, n)| n.as_str()).unwrap_or("Bin");
                                egui::ComboBox::from_id_salt(("tci_pol_loc", &line_mut.id))
                                    .selected_text(cur_l)
                                    .width(120.0)
                                    .show_ui(ui, |ui| {
                                        for (lid, lname) in &loc_opts {
                                            if ui.selectable_value(&mut line_mut.destination_location_id, lid.clone(), lname).changed() { dirty = true; }
                                        }
                                    });
                                let line_total = (line_mut.quantity * line_mut.unit_price).round_dp(2);
                                ui.label(RichText::new(format!("Recv {}/{} • ₹{}", line_mut.received_qty, line_mut.quantity, line_total)).monospace().small());
                                if line_mut.received_qty < line_mut.quantity && ui.small_button("Receive").clicked() {
                                    let rq = parse_dec(&recv_s, Decimal::from(5)).max(Decimal::ONE).min(line_mut.quantity - line_mut.received_qty);
                                    recv_req = Some((line_mut.id.clone(), line_mut.destination_location_id.clone(), rq));
                                }
                                if ui.small_button("🗑").clicked() {
                                    del_line_idx = Some(li);
                                }
                            });
                        }
                        if let Some((lid, dest_l, rq)) = recv_req {
                            let nid = crate::models::next_unique_id("si");
                            let tci = &mut self.active_company_mut().tcinventory;
                            match receive_po_line(
                                &mut tci.purchase_orders[i],
                                &lid,
                                rq,
                                &dest_l,
                                format!("B-{}", po_ref),
                                None,
                                nid,
                                &mut tci.stock_instances,
                                &mut tci.stock_history,
                                "admin",
                                &ts,
                            ) {
                                Ok(id) => { msg = format!("Received {} into {}", rq, id); dirty = true; }
                                Err(e) => msg = e,
                            }
                        }
                        if let Some(dli) = del_line_idx {
                            self.active_company_mut().tcinventory.purchase_orders[i].lines.remove(dli);
                            dirty = true;
                        }
                    });
                }
                if let Some(dpi) = del_po_idx {
                    self.active_company_mut().tcinventory.purchase_orders.remove(dpi);
                    msg = "Deleted PO.".into();
                    dirty = true;
                }
            }
            // ---------------- SALES ORDERS ----------------
            1 => {
                if primary_button(ui, &pal, "+ New Sales Order").clicked() {
                    let tci = &mut self.active_company_mut().tcinventory;
                    let idx = tci.sales_orders.len() + 1;
                    let part_id = tci.parts.first().map(|p| p.id.clone()).unwrap_or_default();
                    let sid = crate::models::next_unique_id("sh");
                    tci.sales_orders.push(SalesOrder {
                        id: crate::models::next_unique_id("so"),
                        reference: format!("SO-2026-{:03}", 200 + idx),
                        customer_name: "New Customer".into(),
                        order_date: today.clone(),
                        lines: vec![SalesOrderLine {
                            id: crate::models::next_unique_id("sol"),
                            part_id,
                            quantity: Decimal::from(2),
                            unit_price: Decimal::from(1450),
                            ..Default::default()
                        }],
                        shipments: vec![SalesOrderShipment {
                            id: sid,
                            reference: format!("SHP-{:03}", idx),
                            ..Default::default()
                        }],
                        ..Default::default()
                    });
                    msg = "Created editable SO.".into();
                    dirty = true;
                }
                let mut del_so_idx: Option<usize> = None;
                let so_len = self.active_company().tcinventory.sales_orders.len();
                for i in 0..so_len {
                    let so_id = self.active_company().tcinventory.sales_orders[i].id.clone();
                    ui.group(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            let so = &mut self.active_company_mut().tcinventory.sales_orders[i];
                            ui.label(RichText::new("Ref:").small());
                            if ui.add(egui::TextEdit::singleline(&mut so.reference).desired_width(105.0)).lost_focus() { dirty = true; }
                            ui.label(RichText::new("Customer:").small());
                            if ui.add(egui::TextEdit::singleline(&mut so.customer_name).desired_width(160.0)).lost_focus() { dirty = true; }
                            ui.label(RichText::new("Date:").small());
                            if ui.add(egui::TextEdit::singleline(&mut so.order_date).desired_width(84.0)).lost_focus() { dirty = true; }
                            egui::ComboBox::from_id_salt(("tci_so_st", &so_id))
                                .selected_text(so.status.label())
                                .width(92.0)
                                .show_ui(ui, |ui| {
                                    for st in [SoStatus::Pending, SoStatus::InProgress, SoStatus::Shipped, SoStatus::Complete, SoStatus::OnHold, SoStatus::Cancelled] {
                                        if ui.selectable_value(&mut so.status, st, st.label()).changed() { dirty = true; }
                                    }
                                });
                            if ui.small_button("+ Add Line").clicked() {
                                let part_id = part_opts.first().map(|(id, _)| id.clone()).unwrap_or_default();
                                so.lines.push(SalesOrderLine {
                                    id: crate::models::next_unique_id("sol"),
                                    part_id,
                                    quantity: Decimal::ONE,
                                    unit_price: Decimal::from(500),
                                    ..Default::default()
                                });
                                dirty = true;
                            }
                            if ui.small_button("🗑").clicked() { del_so_idx = Some(i); }
                        });
                        let lines_len = self.active_company().tcinventory.sales_orders[i].lines.len();
                        for li in 0..lines_len {
                            let line_mut = &mut self.active_company_mut().tcinventory.sales_orders[i].lines[li];
                            ui.horizontal_wrapped(|ui| {
                                let cur_p = part_opts.iter().find(|(id, _)| id == &line_mut.part_id).map(|(_, n)| n.as_str()).unwrap_or("Part");
                                egui::ComboBox::from_id_salt(("tci_sol_part", &line_mut.id))
                                    .selected_text(cur_p)
                                    .width(150.0)
                                    .show_ui(ui, |ui| {
                                        for (pid, pname) in &part_opts {
                                            if ui.selectable_value(&mut line_mut.part_id, pid.clone(), pname).changed() { dirty = true; }
                                        }
                                    });
                                ui.label(RichText::new("Qty:").small());
                                if dec_edit(ui, &mut line_mut.quantity, 48.0) { dirty = true; }
                                ui.label(RichText::new("Rate ₹:").small());
                                if dec_edit(ui, &mut line_mut.unit_price, 62.0) { dirty = true; }
                                ui.label(RichText::new(format!("Shipped {}/{}", line_mut.shipped_qty, line_mut.quantity)).monospace().small());
                            });
                        }
                        let mut ship_id_req: Option<String> = None;
                        if let Some(sh) = self.active_company_mut().tcinventory.sales_orders[i].shipments.iter_mut().find(|s| s.shipment_date.is_none()) {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("Shipment:").small());
                                if ui.add(egui::TextEdit::singleline(&mut sh.reference).desired_width(85.0)).lost_focus() { dirty = true; }
                                ui.label(RichText::new("Tracking:").small());
                                if ui.add(egui::TextEdit::singleline(&mut sh.tracking_number).desired_width(135.0)).lost_focus() { dirty = true; }
                                if ui.small_button("Ship Now").clicked() {
                                    ship_id_req = Some(sh.id.clone());
                                }
                            });
                        }
                        if let Some(sh_id) = ship_id_req {
                            let tci = &mut self.active_company_mut().tcinventory;
                            if tci.sales_orders[i].allocations.is_empty() {
                                if let Some(line) = tci.sales_orders[i].lines.first().cloned() {
                                    if let Some(si) = tci.stock_instances.iter().find(|x| x.part_id == line.part_id && x.quantity >= line.quantity && x.is_in_stock()) {
                                        tci.sales_orders[i].allocations.push(SalesOrderAllocation {
                                            id: crate::models::next_unique_id("soa"),
                                            line_id: line.id,
                                            shipment_id: sh_id.clone(),
                                            stock_instance_id: si.id.clone(),
                                            quantity: line.quantity,
                                        });
                                    }
                                }
                            }
                            match complete_sales_shipment(&mut tci.sales_orders[i], &sh_id, &today, &mut tci.stock_instances, &mut tci.stock_history, "admin", &ts) {
                                Ok(inv) => { msg = format!("Shipped {} line(s).", inv.len()); dirty = true; }
                                Err(e) => msg = e,
                            }
                        }
                    });
                }
                if let Some(dsi) = del_so_idx {
                    self.active_company_mut().tcinventory.sales_orders.remove(dsi);
                    dirty = true;
                }
            }
            // ---------------- RMA RETURNS ----------------
            2 => {
                if primary_button(ui, &pal, "+ New RMA Return").clicked() {
                    let tci = &mut self.active_company_mut().tcinventory;
                    let inst_id = tci.stock_instances.first().map(|i| i.id.clone()).unwrap_or_default();
                    let idx = tci.return_orders.len() + 1;
                    tci.return_orders.push(ReturnOrder {
                        id: crate::models::next_unique_id("rma"),
                        reference: format!("RMA-{:03}", idx),
                        customer_name: "Customer".into(),
                        lines: vec![ReturnOrderLine {
                            id: crate::models::next_unique_id("rl"),
                            stock_instance_id: inst_id,
                            outcome: ReturnOutcome::Quarantine,
                            refund_amount: Decimal::from(500),
                        }],
                        ..Default::default()
                    });
                    msg = "Created editable RMA.".into();
                    dirty = true;
                }
                let mut del_r_idx: Option<usize> = None;
                let r_len = self.active_company().tcinventory.return_orders.len();
                for i in 0..r_len {
                    ui.group(|ui| {
                        let rma_complete = self.active_company().tcinventory.return_orders[i].complete;
                        ui.horizontal_wrapped(|ui| {
                            let rma = &mut self.active_company_mut().tcinventory.return_orders[i];
                            if ui.add(egui::TextEdit::singleline(&mut rma.reference).desired_width(90.0)).lost_focus() { dirty = true; }
                            if ui.add(egui::TextEdit::singleline(&mut rma.customer_name).desired_width(140.0)).lost_focus() { dirty = true; }
                            if let Some(line) = rma.lines.first_mut() {
                                let cur_si = si_opts.iter().find(|(id, _)| id == &line.stock_instance_id).map(|(_, l)| l.as_str()).unwrap_or("Stock");
                                egui::ComboBox::from_id_salt(("tci_rma_si", &line.id))
                                    .selected_text(cur_si)
                                    .width(120.0)
                                    .show_ui(ui, |ui| {
                                        for (sid, slbl) in &si_opts {
                                            if ui.selectable_value(&mut line.stock_instance_id, sid.clone(), slbl).changed() { dirty = true; }
                                        }
                                    });
                                egui::ComboBox::from_id_salt(("tci_rma_out", &line.id))
                                    .selected_text(line.outcome.label())
                                    .width(115.0)
                                    .show_ui(ui, |ui| {
                                        for o in ReturnOutcome::all() {
                                            if ui.selectable_value(&mut line.outcome, *o, o.label()).changed() { dirty = true; }
                                        }
                                    });
                                ui.label(RichText::new("Refund ₹:").small());
                                if dec_edit(ui, &mut line.refund_amount, 65.0) { dirty = true; }
                            }
                            status_badge(ui, &pal, if rma_complete { "Complete" } else { "Pending" }, if rma_complete { UiTone::Success } else { UiTone::Warning });
                            if !rma_complete && ui.small_button("Process RMA").clicked() {
                                let tci = &mut self.active_company_mut().tcinventory;
                                match complete_return_order(&mut tci.return_orders[i], &mut tci.stock_instances, &mut tci.stock_history, "admin", &ts) {
                                    Ok(ref_amt) => { msg = format!("Processed RMA (Credit ₹{}).", ref_amt); dirty = true; }
                                    Err(e) => msg = e,
                                }
                            }
                            if ui.small_button("🗑").clicked() { del_r_idx = Some(i); }
                        });
                    });
                }
                if let Some(di) = del_r_idx {
                    self.active_company_mut().tcinventory.return_orders.remove(di);
                    dirty = true;
                }
            }
            // ---------------- TRANSFERS ----------------
            3 => {
                if primary_button(ui, &pal, "+ New Transfer Order").clicked() {
                    let tci = &mut self.active_company_mut().tcinventory;
                    let inst = tci.stock_instances.first().cloned();
                    let dest = tci.locations.iter().find(|l| !l.structural).map(|l| l.id.clone()).unwrap_or_default();
                    let idx = tci.transfer_orders.len() + 1;
                    if let Some(si) = inst {
                        tci.transfer_orders.push(TransferOrder {
                            id: crate::models::next_unique_id("tr"),
                            reference: format!("TR-{:03}", idx),
                            stock_instance_id: si.id,
                            quantity: Decimal::ONE.min(si.quantity),
                            source_location_id: si.location_id,
                            destination_location_id: dest,
                            complete: false,
                        });
                        msg = "Created editable Transfer.".into();
                        dirty = true;
                    }
                }
                let mut del_tr_idx: Option<usize> = None;
                let tr_len = self.active_company().tcinventory.transfer_orders.len();
                for i in 0..tr_len {
                    ui.group(|ui| {
                        let done = self.active_company().tcinventory.transfer_orders[i].complete;
                        ui.horizontal_wrapped(|ui| {
                            let tr = &mut self.active_company_mut().tcinventory.transfer_orders[i];
                            if ui.add(egui::TextEdit::singleline(&mut tr.reference).desired_width(80.0)).lost_focus() { dirty = true; }
                            let cur_si = si_opts.iter().find(|(id, _)| id == &tr.stock_instance_id).map(|(_, l)| l.as_str()).unwrap_or("Stock");
                            egui::ComboBox::from_id_salt(("tci_tr_si", &tr.id))
                                .selected_text(cur_si)
                                .width(120.0)
                                .show_ui(ui, |ui| {
                                    for (sid, slbl) in &si_opts {
                                        if ui.selectable_value(&mut tr.stock_instance_id, sid.clone(), slbl).changed() { dirty = true; }
                                    }
                                });
                            ui.label(RichText::new("Qty:").small());
                            if dec_edit(ui, &mut tr.quantity, 46.0) { dirty = true; }
                            let cur_d = loc_opts.iter().find(|(id, _)| id == &tr.destination_location_id).map(|(_, l)| l.as_str()).unwrap_or("Dest");
                            egui::ComboBox::from_id_salt(("tci_tr_dst", &tr.id))
                                .selected_text(cur_d)
                                .width(130.0)
                                .show_ui(ui, |ui| {
                                    for (lid, llbl) in &loc_opts {
                                        if ui.selectable_value(&mut tr.destination_location_id, lid.clone(), llbl).changed() { dirty = true; }
                                    }
                                });
                            if !done && ui.small_button("Execute Transfer").clicked() {
                                let tci = &mut self.active_company_mut().tcinventory;
                                match complete_transfer_order(&mut tci.transfer_orders[i], &mut tci.stock_instances, &mut tci.stock_history, "admin", &ts) {
                                    Ok(_) => { msg = "Completed transfer.".into(); dirty = true; }
                                    Err(e) => msg = e,
                                }
                            }
                            if ui.small_button("🗑").clicked() { del_tr_idx = Some(i); }
                        });
                    });
                }
                if let Some(di) = del_tr_idx {
                    self.active_company_mut().tcinventory.transfer_orders.remove(di);
                    dirty = true;
                }
            }
            // ---------------- SUPPLIER PRICING ----------------
            _ => {
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, &pal, "+ New Supplier Part").clicked() {
                        let part_id = part_opts.first().map(|(id, _)| id.clone()).unwrap_or_default();
                        self.active_company_mut().tcinventory.supplier_parts.push(SupplierPart {
                            id: crate::models::next_unique_id("sp"),
                            part_id,
                            supplier_name: "New Vendor".into(),
                            sku: "SKU-001".into(),
                            mpn: "MPN-001".into(),
                            pack_quantity: Decimal::ONE,
                            price_breaks: vec![SupplierPriceBreak::default()],
                            ..Default::default()
                        });
                        dirty = true;
                    }
                    ui.label("Test Order Qty:");
                    ui.add(egui::TextEdit::singleline(&mut qty_s).desired_width(65.0));
                });
                let q = parse_dec(&qty_s, Decimal::from(10));
                let mut del_sp_idx: Option<usize> = None;
                let sp_len = self.active_company().tcinventory.supplier_parts.len();
                for si in 0..sp_len {
                    let resolved = resolve_supplier_unit_price(&self.active_company().tcinventory.supplier_parts[si], q)
                        .map(|p| format!("₹{}/base unit", p))
                        .unwrap_or_else(|| "—".into());
                    ui.group(|ui| {
                        let sp = &mut self.active_company_mut().tcinventory.supplier_parts[si];
                        ui.horizontal_wrapped(|ui| {
                            if ui.add(egui::TextEdit::singleline(&mut sp.supplier_name).desired_width(140.0)).lost_focus() { dirty = true; }
                            if ui.add(egui::TextEdit::singleline(&mut sp.sku).desired_width(95.0)).lost_focus() { dirty = true; }
                            ui.label(RichText::new("Pack:").small());
                            if dec_edit(ui, &mut sp.pack_quantity, 44.0) { dirty = true; }
                            status_badge(ui, &pal, &format!("Qty {} → {}", q, resolved), UiTone::Success);
                            if ui.small_button("+ Price Break").clicked() {
                                sp.price_breaks.push(SupplierPriceBreak { quantity_min: q, unit_price: Decimal::from(1000), currency: "INR".into() });
                                dirty = true;
                            }
                            if ui.small_button("🗑").clicked() { del_sp_idx = Some(si); }
                        });
                        let mut del_pb_idx: Option<usize> = None;
                        for (pbi, pb) in sp.price_breaks.iter_mut().enumerate() {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("  MOQ ≥").small());
                                if dec_edit(ui, &mut pb.quantity_min, 50.0) { dirty = true; }
                                ui.label(RichText::new("Price/Pack ₹").small());
                                if dec_edit(ui, &mut pb.unit_price, 65.0) { dirty = true; }
                                if ui.small_button("🗑").clicked() { del_pb_idx = Some(pbi); }
                            });
                        }
                        if let Some(pbi) = del_pb_idx {
                            sp.price_breaks.remove(pbi);
                            dirty = true;
                        }
                    });
                }
                if let Some(di) = del_sp_idx {
                    self.active_company_mut().tcinventory.supplier_parts.remove(di);
                    dirty = true;
                }
            }
        }

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(tab_k, tab);
            d.insert_temp(msg_k, msg);
            d.insert_temp(qty_k, qty_s);
            d.insert_temp(recv_qty_k, recv_s);
        });
    }
}
