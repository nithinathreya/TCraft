//! Phase 3 Procurement & Purchasing Screens:
//! PurchaseRfqs, PurchaseAgreements, ThreeWayMatch.

use super::TCraftApp;
use crate::models::{next_unique_id, Decimal, DrCr, Voucher, VoucherLedgerEntry, VoucherType};
use crate::ui_engine::{
    data_table, drag_decimal, empty_state_card, kpi_card, primary_button, status_badge,
    TableColumn, UiPalette, UiTone,
};
use eframe::egui::{self, Context, RichText, Ui};
use tcraft_purchase::{
    can_approve_vendor_bill_payment, choose_lowest_tender_lines, compute_three_way_match,
    compute_vendor_analytics, lookup_vendor_price, po_total_with_tax, MatchStatus, PoState,
    PurchaseOrder, PurchaseOrderLine,
};

impl TCraftApp {
    pub fn draw_purchase_rfqs(&mut self, _ctx: &Context, ui: &mut Ui) {
        let mut dirty = false;
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let sel_po_key = egui::Id::new("pur_sel_po");
        let msg_key = egui::Id::new("pur_po_msg");

        let mut sel_po_id = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(sel_po_key))
            .unwrap_or_else(|| "po_seed_1".to_string());
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Purchase RFQs & Orders").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New RFQ").clicked() {
                let comp = self.active_company_mut();
                let id = next_unique_id("po");
                let num = format!("PO/26-27/{:03}", comp.purchase_orders.len() + 1);
                let auto_price = lookup_vendor_price(
                    &comp.vendor_pricelists,
                    "ptn_vendor_1",
                    "prod_1",
                    Decimal::from(10),
                    "2026-12-12",
                )
                .map(|vp| vp.price)
                .unwrap_or(Decimal::from(4500));

                comp.purchase_orders.push(PurchaseOrder {
                    id: id.clone(),
                    number: num,
                    state: PoState::Rfq,
                    vendor_id: "ptn_vendor_1".to_string(),
                    vendor_name: "Tata Steel Downstream Ltd.".to_string(),
                    date_order: "2026-12-12".to_string(),
                    expected_date: "2026-12-18".to_string(),
                    lines: vec![PurchaseOrderLine {
                        id: next_unique_id("pol"),
                        product_id: "prod_1".to_string(),
                        product_name: "Industrial Steel Sheet".to_string(),
                        qty_ordered: Decimal::from(10),
                        qty_received: Decimal::ZERO,
                        qty_billed: Decimal::ZERO,
                        unit_price: auto_price,
                        tax_rate_pct: Decimal::from(18),
                    }],
                    delivery_picking_ids: Vec::new(),
                    vendor_bill_ids: Vec::new(),
                    dropship_customer_addr: None,
                    agreement_id: None,
                    match_override_by: None,
                });
                sel_po_id = id;
                msg = format!("Created RFQ with vendor pricelist rate ₹{}.", auto_price);
                dirty = true;
            }
        });

        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }

        let pos = self.active_company().purchase_orders.clone();
        ui.horizontal_wrapped(|ui| {
            for po in &pos {
                if ui.selectable_label(sel_po_id == po.id, format!("{} ({})", po.number, po.state.label())).clicked() {
                    sel_po_id = po.id.clone();
                }
            }
        });

        ui.separator();
        if let Some(po_idx) = self.active_company().purchase_orders.iter().position(|p| p.id == sel_po_id) {
            let mut send_rfq = false;
            let mut confirm_po = false;
            let mut create_bill = false;
            let mut delete_po = false;

            let po = &self.active_company().purchase_orders[po_idx];
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{} — {}", po.number, po.vendor_name)).size(16.0).strong());
                ui.add_space(10.0);
                for st in [PoState::Rfq, PoState::Sent, PoState::PurchaseOrder, PoState::Done] {
                    let tone = if po.state == st { UiTone::Primary } else { UiTone::Neutral };
                    status_badge(ui, &pal, st.label(), tone);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_badge(ui, &pal, &format!("Vendor Bills ({})", po.vendor_bill_ids.len()), UiTone::Neutral);
                    status_badge(ui, &pal, &format!("Receipts ({})", po.delivery_picking_ids.len()), UiTone::Neutral);
                });
            });

            ui.add_space(6.0);
            ui.group(|ui| {
                let po_mut = &mut self.active_company_mut().purchase_orders[po_idx];
                ui.horizontal_wrapped(|ui| {
                    ui.label("Vendor:");
                    if ui.add(egui::TextEdit::singleline(&mut po_mut.vendor_name).desired_width(220.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("Order Date:");
                    if ui.add(egui::TextEdit::singleline(&mut po_mut.date_order).desired_width(100.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("Expected:");
                    if ui.add(egui::TextEdit::singleline(&mut po_mut.expected_date).desired_width(100.0)).lost_focus() {
                        dirty = true;
                    }
                });
                let mut del_line_idx: Option<usize> = None;
                for (l_idx, line) in po_mut.lines.iter_mut().enumerate() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::TextEdit::singleline(&mut line.product_name).desired_width(170.0)).lost_focus() {
                            dirty = true;
                        }
                        ui.label("Ord:");
                        if drag_decimal(ui, &mut line.qty_ordered, 1.0, 1.0..=10_000.0, "").changed() {
                            dirty = true;
                        }
                        ui.label("Recv:");
                        if drag_decimal(ui, &mut line.qty_received, 1.0, 0.0..=10_000.0, "").changed() {
                            dirty = true;
                        }
                        ui.label("Billed:");
                        if drag_decimal(ui, &mut line.qty_billed, 1.0, 0.0..=10_000.0, "").changed() {
                            dirty = true;
                        }
                        ui.label("Unit ₹:");
                        if drag_decimal(ui, &mut line.unit_price, 10.0, 0.0..=1_000_000.0, "").changed() {
                            dirty = true;
                        }
                        ui.label("Tax %:");
                        if drag_decimal(ui, &mut line.tax_rate_pct, 1.0, 0.0..=28.0, "").changed() {
                            dirty = true;
                        }
                        if ui.button("🗑").on_hover_text("Remove line").clicked() {
                            del_line_idx = Some(l_idx);
                        }
                    });
                }
                if let Some(dl) = del_line_idx {
                    po_mut.lines.remove(dl);
                    dirty = true;
                }
                if ui.button("+ Add PO Line").clicked() {
                    po_mut.lines.push(PurchaseOrderLine {
                        id: next_unique_id("pol"),
                        product_id: "prod_new".to_string(),
                        product_name: "New Item".to_string(),
                        qty_ordered: Decimal::ONE,
                        qty_received: Decimal::ZERO,
                        qty_billed: Decimal::ZERO,
                        unit_price: Decimal::from(1000),
                        tax_rate_pct: Decimal::from(18),
                    });
                    dirty = true;
                }
            });

            let total = po_total_with_tax(&self.active_company().purchase_orders[po_idx]);
            let po_state = self.active_company().purchase_orders[po_idx].state;
            ui.horizontal_wrapped(|ui| {
                if po_state == PoState::Rfq && ui.button("Send RFQ Email").clicked() {
                    send_rfq = true;
                }
                if matches!(po_state, PoState::Rfq | PoState::Sent) && primary_button(ui, &pal, "Confirm Order").clicked() {
                    confirm_po = true;
                }
                if matches!(po_state, PoState::PurchaseOrder | PoState::Done) && ui.button("Create Vendor Bill").clicked() {
                    create_bill = true;
                }
                if ui.button("🗑 Delete PO").clicked() {
                    delete_po = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("Total (incl. GST): ₹{}", total)).strong());
                });
            });

            if send_rfq {
                self.active_company_mut().purchase_orders[po_idx].state = PoState::Sent;
                msg = "RFQ marked as Sent to vendor.".to_string();
                dirty = true;
            }
            if confirm_po {
                self.active_company_mut().purchase_orders[po_idx].state = PoState::PurchaseOrder;
                msg = "Purchase Order confirmed.".to_string();
                dirty = true;
            }
            if delete_po {
                self.active_company_mut().purchase_orders.remove(po_idx);
                sel_po_id = self
                    .active_company()
                    .purchase_orders
                    .first()
                    .map(|p| p.id.clone())
                    .unwrap_or_default();
                msg = "Purchase Order deleted.".to_string();
                dirty = true;
            }
            if create_bill {
                dirty = true;
                let comp = self.active_company_mut();
                let pur_id = crate::accounting::ensure_ledger_id(comp, "GST Purchases", "Purchase Accounts", DrCr::Dr);
                let cred_id = crate::accounting::ensure_ledger_id(comp, &comp.purchase_orders[po_idx].vendor_name.clone(), "Sundry Creditors", DrCr::Cr);
                let vid = next_unique_id("v_bill");
                let mut v = Voucher::new_empty(VoucherType::Purchase, "2026-12-12");
                v.id = vid.clone();
                v.voucher_number = format!("BILL/{:04}", comp.vouchers.len() + 1);
                v.narration = format!("Vendor Bill for {}", comp.purchase_orders[po_idx].number);
                v.grand_total = total;
                v.entries = vec![
                    VoucherLedgerEntry { ledger_id: pur_id, drcr: DrCr::Dr, amount: total, cost_centre: String::new() },
                    VoucherLedgerEntry { ledger_id: cred_id, drcr: DrCr::Cr, amount: total, cost_centre: String::new() },
                ];
                comp.vouchers.push(v);
                comp.purchase_orders[po_idx].vendor_bill_ids.push(vid);
                for l in &mut comp.purchase_orders[po_idx].lines {
                    l.qty_billed = l.qty_ordered;
                }
                msg = format!("Created Vendor Bill for ₹{}", total);
            }
        }

        // Vendor Performance Analytics
        ui.separator();
        ui.label(RichText::new("Vendor Performance Analytics").strong());
        let comp = self.active_company();
        for m in compute_vendor_analytics(&comp.purchase_orders, &comp.vendor_pricelists) {
            ui.label(format!(
                "• {} — Orders: {} | On-Time: {}% | Avg Price Variance: {}%",
                m.vendor_name, m.total_orders, m.on_time_pct, m.avg_price_variance_pct
            ));
        }

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_po_key, sel_po_id);
            d.insert_temp(msg_key, msg);
        });
    }

    pub fn draw_purchase_agreements(&mut self, _ctx: &Context, ui: &mut Ui) {
        let mut dirty = false;
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Purchase Agreements & Call for Tenders").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New Agreement").clicked() {
                let comp = self.active_company_mut();
                let num = format!("TND/{:03}", comp.purchase_agreements.len() + 1);
                comp.purchase_agreements.push(tcraft_purchase::PurchaseAgreement {
                    id: next_unique_id("ag"),
                    number: num,
                    kind: tcraft_purchase::AgreementKind::CallForTender,
                    title: "New Vendor Tender".into(),
                    valid_until: "2027-03-31".into(),
                    state: "Open".into(),
                    lines: vec![tcraft_purchase::TenderQuoteLine {
                        vendor_id: "ptn_vendor_1".into(),
                        vendor_name: "Vendor A".into(),
                        product_id: "prod_1".into(),
                        product_name: "Industrial Steel Sheet".into(),
                        unit_price: Decimal::from(4400),
                        lead_time_days: 5,
                        chosen: false,
                    }],
                });
                dirty = true;
            }
        });
        ui.add_space(6.0);

        let ag_len = self.active_company().purchase_agreements.len();
        if ag_len == 0 {
            empty_state_card(ui, &pal, "No Purchase Agreements", "Create a Call for Tender or Blanket Order to compare vendor quotes.", "");
            return;
        }

        let mut del_ag_idx: Option<usize> = None;
        for ag_idx in 0..ag_len {
            let mut auto_pick = false;
            let ag = self.active_company().purchase_agreements[ag_idx].clone();
            ui.group(|ui| {
                let ag_mut = &mut self.active_company_mut().purchase_agreements[ag_idx];
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&ag_mut.number).strong());
                    if ui.add(egui::TextEdit::singleline(&mut ag_mut.title).desired_width(180.0)).lost_focus() {
                        dirty = true;
                    }
                    status_badge(ui, &pal, ag_mut.kind.label(), UiTone::Primary);
                    ui.label("Valid Until:");
                    if ui.add(egui::TextEdit::singleline(&mut ag_mut.valid_until).desired_width(98.0)).lost_focus() {
                        dirty = true;
                    }
                    if ui.button("Auto-Select Lowest Quotes").clicked() {
                        auto_pick = true;
                    }
                    if ui.button("+ Add Quote").clicked() {
                        ag_mut.lines.push(tcraft_purchase::TenderQuoteLine {
                            vendor_id: "ptn_vendor_new".into(),
                            vendor_name: "Vendor B".into(),
                            product_id: "prod_1".into(),
                            product_name: "Industrial Steel Sheet".into(),
                            unit_price: Decimal::from(4500),
                            lead_time_days: 7,
                            chosen: false,
                        });
                        dirty = true;
                    }
                    if ui.button("🗑").on_hover_text("Delete agreement").clicked() {
                        del_ag_idx = Some(ag_idx);
                    }
                });
                ui.separator();
                let min_price = ag.lines.iter().map(|l| l.unit_price).min().unwrap_or(Decimal::ZERO);
                let mut del_q_idx: Option<usize> = None;
                for (l_idx, line) in ag_mut.lines.iter_mut().enumerate() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::TextEdit::singleline(&mut line.product_name).desired_width(150.0)).lost_focus() {
                            dirty = true;
                        }
                        if ui.add(egui::TextEdit::singleline(&mut line.vendor_name).desired_width(140.0)).lost_focus() {
                            dirty = true;
                        }
                        ui.label("Lead (d):");
                        if ui.add(egui::DragValue::new(&mut line.lead_time_days).range(0..=365)).changed() {
                            dirty = true;
                        }
                        ui.label("₹:");
                        if drag_decimal(ui, &mut line.unit_price, 25.0, 0.0..=10_000_000.0, "").changed() {
                            dirty = true;
                        }
                        let tone = if line.unit_price == min_price { UiTone::Success } else { UiTone::Neutral };
                        status_badge(ui, &pal, if line.unit_price == min_price { "Lowest" } else { "Quote" }, tone);
                        if ui.checkbox(&mut line.chosen, "Choose").changed() {
                            dirty = true;
                        }
                        if ui.button("🗑").on_hover_text("Remove quote").clicked() {
                            del_q_idx = Some(l_idx);
                        }
                    });
                }
                if let Some(dq) = del_q_idx {
                    ag_mut.lines.remove(dq);
                    dirty = true;
                }
            });
            if auto_pick {
                choose_lowest_tender_lines(&mut self.active_company_mut().purchase_agreements[ag_idx]);
                dirty = true;
            }
        }
        if let Some(da) = del_ag_idx {
            self.active_company_mut().purchase_agreements.remove(da);
            dirty = true;
        }
        if dirty {
            self.persist();
        }
    }

    pub fn draw_three_way_match(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let msg_key = egui::Id::new("pur_3wm_msg");
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        ui.heading(RichText::new("3-Way Matching Exception Queue").size(pal.heading_font_size).strong());
        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Primary);
        }
        ui.add_space(6.0);

        let pos = self.active_company().purchase_orders.clone();
        let rows = compute_three_way_match(&pos);
        let mismatch_cnt = rows.iter().filter(|r| r.status != MatchStatus::Matched).count();

        ui.horizontal_wrapped(|ui| {
            kpi_card(ui, &pal, "Total PO Lines", &rows.len().to_string(), None, UiTone::Primary);
            kpi_card(
                ui,
                &pal,
                "Mismatches",
                &mismatch_cnt.to_string(),
                Some("Ordered vs Received vs Billed"),
                if mismatch_cnt > 0 { UiTone::Danger } else { UiTone::Success },
            );
        });
        ui.add_space(8.0);

        if rows.is_empty() {
            empty_state_card(ui, &pal, "No Confirmed POs", "Confirm a Purchase Order to track 3-Way Matching.", "");
        } else {
            let cols = vec![
                TableColumn { header: "PO #", numeric: false, width: 100.0 },
                TableColumn { header: "Vendor", numeric: false, width: 160.0 },
                TableColumn { header: "Product", numeric: false, width: 150.0 },
                TableColumn { header: "Ordered", numeric: true, width: 75.0 },
                TableColumn { header: "Received", numeric: true, width: 75.0 },
                TableColumn { header: "Billed", numeric: true, width: 75.0 },
                TableColumn { header: "Status", numeric: false, width: 120.0 },
            ];
            let tbl_rows: Vec<Vec<String>> = rows
                .iter()
                .map(|r| {
                    vec![
                        r.po_number.clone(),
                        r.vendor_name.clone(),
                        r.product_name.clone(),
                        r.ordered_qty.to_string(),
                        r.received_qty.to_string(),
                        r.billed_qty.to_string(),
                        if r.override_approved_by.is_some() {
                            format!("{} (Override)", r.status.label())
                        } else {
                            r.status.label().to_string()
                        },
                    ]
                })
                .collect();
            let mut sel = None;
            data_table(ui, &pal, "three_way_match_tbl", &cols, &tbl_rows, &mut sel, None);

            ui.add_space(6.0);
            let reason_key = egui::Id::new("pur_3wm_override_reason");
            let mut override_reason = ui.ctx().data_mut(|d| d.get_temp::<String>(reason_key)).unwrap_or_else(|| "Shortage credit note pending".into());
            ui.horizontal(|ui| {
                ui.label("Override Audit Reason:");
                ui.add(egui::TextEdit::singleline(&mut override_reason).desired_width(240.0));
            });
            for (idx, po) in pos.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&po.number).strong());
                    match can_approve_vendor_bill_payment(po) {
                        Ok(()) => status_badge(ui, &pal, "Payment Approved", UiTone::Success),
                        Err(reason) => {
                            status_badge(ui, &pal, &reason, UiTone::Danger);
                            if primary_button(ui, &pal, "Approve Override (Admin)").clicked() {
                                match tcraft_purchase::approve_three_way_match_override(
                                    &mut self.active_company_mut().purchase_orders[idx],
                                    "Admin",
                                    "Admin",
                                    &override_reason,
                                ) {
                                    Ok(audit) => {
                                        msg = audit;
                                        self.persist();
                                    }
                                    Err(err) => msg = err,
                                }
                            }
                        }
                    }
                });
            }
            ui.ctx().data_mut(|d| d.insert_temp(reason_key, override_reason));
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(msg_key, msg);
        });
    }
}
