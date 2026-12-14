//! Phase 4 CRM, Sales, Loyalty, Subscriptions & POS Restaurant Screens:
//! CrmPipeline, SalesQuotations, PricelistsAndLoyalty, PosRestaurant.

use super::TCraftApp;
use crate::models::{next_unique_id, Decimal, DrCr, Voucher, VoucherLedgerEntry, VoucherType};
use crate::ui_engine::{
    data_table, drag_decimal, empty_state_card, kanban_board, kpi_card, primary_button,
    status_badge, KanbanAction, KanbanCard, KanbanColumn, TableColumn, UiPalette, UiTone,
};
use eframe::egui::{self, Context, RichText, Ui};
use tcraft_crm::{
    find_duplicate_leads, merge_leads, stage_totals, weighted_revenue_forecast, CrmLead, LeadKind,
};
use tcraft_pos::{
    enqueue_offline_order, merge_idempotent_pos_orders, route_items_to_kots, split_bill_by_seat,
    CustomerDisplay, EscPosPrinter, KotItem, PosSyncStatus, SimulatedPosHardware, TableStatus,
    WeighingScale,
};
use tcraft_sales::{
    apply_loyalty_code, compute_down_payment, recompute_sales_order_margins,
    resolve_pricelist_price, sales_order_subtotal, InvoicingPolicy, SalesOrder, SalesOrderLine,
    SalesOrderState,
};

impl TCraftApp {
    pub fn draw_crm_pipeline(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let list_mode_key = egui::Id::new("crm_list_mode");
        let new_title_key = egui::Id::new("crm_new_title");
        let new_partner_key = egui::Id::new("crm_new_partner");
        let new_rev_key = egui::Id::new("crm_new_rev");
        let msg_key = egui::Id::new("crm_msg");

        let mut list_mode = ui.ctx().data_mut(|d| d.get_temp::<bool>(list_mode_key)).unwrap_or(false);
        let mut new_title = ui.ctx().data_mut(|d| d.get_temp::<String>(new_title_key)).unwrap_or_default();
        let mut new_partner = ui.ctx().data_mut(|d| d.get_temp::<String>(new_partner_key)).unwrap_or_default();
        let mut new_rev = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(new_rev_key)).unwrap_or(Decimal::from(50000));
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        let comp = self.active_company().clone();
        let forecast = weighted_revenue_forecast(&comp.crm_leads);
        let total_pipeline: Decimal = comp
            .crm_leads
            .iter()
            .filter(|l| l.lost_reason.is_none())
            .map(|l| l.expected_revenue)
            .sum();
        let dupes = find_duplicate_leads(&comp.crm_leads);

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("CRM Pipeline & Weighted Forecast").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            ui.checkbox(&mut list_mode, "List / Forecast View");
            if !dupes.is_empty() && ui.button(format!("Merge {} Duplicate(s)", dupes.len())).clicked() {
                if let Some((i, j)) = dupes.first().copied() {
                    if merge_leads(&mut self.active_company_mut().crm_leads, i, j).is_ok() {
                        msg = "Merged duplicate lead successfully.".to_string();
                        self.persist();
                    }
                }
            }
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            kpi_card(ui, &pal, "Active Opportunities", &comp.crm_leads.len().to_string(), None, UiTone::Primary);
            kpi_card(ui, &pal, "Total Pipeline", &format!("₹{}", total_pipeline), None, UiTone::Neutral);
            kpi_card(ui, &pal, "Weighted Forecast", &format!("₹{}", forecast), Some("Expected × Prob %"), UiTone::Success);
        });

        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }

        // Quick "+ New Opportunity" inline bar
        ui.add_space(6.0);
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("+ New Opportunity:").strong());
                ui.add(egui::TextEdit::singleline(&mut new_title).hint_text("Deal Title"));
                ui.add(egui::TextEdit::singleline(&mut new_partner).hint_text("Customer / Company"));
                drag_decimal(ui, &mut new_rev, 500.0, 0.0..=50_000_000.0, " ₹");
                if primary_button(ui, &pal, "Add to Pipeline").clicked() {
                    let comp_mut = self.active_company_mut();
                    let deal_title = if new_title.trim().is_empty() {
                        format!("New Opportunity #{}", comp_mut.crm_leads.len() + 1)
                    } else {
                        new_title.trim().to_string()
                    };
                    let first_stage = comp_mut.crm_stages.first().map(|s| s.id.clone()).unwrap_or_else(|| "st_new".into());
                    let prob = comp_mut.crm_stages.first().map(|s| s.probability_pct).unwrap_or(Decimal::from(15));
                    comp_mut.crm_leads.push(CrmLead {
                        id: next_unique_id("lead"),
                        kind: LeadKind::Opportunity,
                        title: deal_title,
                        partner_id: None,
                        partner_name: if new_partner.trim().is_empty() { "Prospect".into() } else { new_partner.trim().to_string() },
                        email: String::new(),
                        phone: String::new(),
                        expected_revenue: new_rev,
                        probability: prob,
                        stage_id: first_stage,
                        team_id: "tm_direct".into(),
                        assignee_name: "Aarav Mehta".into(),
                        source: "Direct".into(),
                        lost_reason: None,
                        score: 70,
                        has_overdue_activity: false,
                    });
                    msg = format!("Added opportunity '{}'", new_title.trim());
                    new_title.clear();
                    new_partner.clear();
                    self.persist();
                }
            });
        });

        ui.add_space(6.0);
        let comp = self.active_company().clone();
        if list_mode {
            let cols = vec![
                TableColumn { header: "Opportunity", numeric: false, width: 190.0 },
                TableColumn { header: "Partner", numeric: false, width: 150.0 },
                TableColumn { header: "Stage", numeric: false, width: 100.0 },
                TableColumn { header: "Expected ₹", numeric: true, width: 100.0 },
                TableColumn { header: "Prob %", numeric: true, width: 65.0 },
                TableColumn { header: "Assignee", numeric: false, width: 110.0 },
            ];
            let rows: Vec<Vec<String>> = comp
                .crm_leads
                .iter()
                .map(|l| {
                    let st_name = comp
                        .crm_stages
                        .iter()
                        .find(|s| s.id == l.stage_id)
                        .map(|s| s.name.clone())
                        .unwrap_or_else(|| l.stage_id.clone());
                    vec![
                        l.title.clone(),
                        l.partner_name.clone(),
                        st_name,
                        format!("₹{}", l.expected_revenue),
                        format!("{}%", l.probability),
                        l.assignee_name.clone(),
                    ]
                })
                .collect();
            let mut sel = None;
            data_table(ui, &pal, "crm_list_tbl", &cols, &rows, &mut sel, None);
        } else {
            let totals = stage_totals(&comp.crm_stages, &comp.crm_leads);
            let total_labels: Vec<String> = totals
                .iter()
                .map(|(_, sum, cnt)| format!("₹{} ({})", sum, cnt))
                .collect();

            let card_data: Vec<(String, String, String, String, String, UiTone)> = comp
                .crm_leads
                .iter()
                .filter(|l| l.lost_reason.is_none())
                .map(|l| {
                    let tone = if l.has_overdue_activity { UiTone::Warning } else { UiTone::Success };
                    (
                        l.id.clone(),
                        l.stage_id.clone(),
                        l.title.clone(),
                        format!("{} • {}", l.partner_name, l.assignee_name),
                        format!("₹{} ({}%)", l.expected_revenue, l.probability),
                        tone,
                    )
                })
                .collect();

            let columns: Vec<KanbanColumn<'_>> = comp
                .crm_stages
                .iter()
                .enumerate()
                .map(|(idx, st)| {
                    let cards = card_data
                        .iter()
                        .filter(|c| c.1 == st.id)
                        .map(|c| KanbanCard {
                            id: &c.0,
                            title: &c.2,
                            subtitle: &c.3,
                            value_label: &c.4,
                            badge: Some((
                                if c.5 == UiTone::Warning { "● Overdue" } else { "● Active" },
                                c.5,
                            )),
                        })
                        .collect();
                    KanbanColumn {
                        id: &st.id,
                        title: &st.name,
                        total_label: &total_labels[idx],
                        cards,
                    }
                })
                .collect();

            if let Some(KanbanAction::MoveCard { card_id, delta_col }) =
                kanban_board(ui, &pal, "crm_kanban", &columns)
            {
                let comp_mut = self.active_company_mut();
                if let Some(lead) = comp_mut.crm_leads.iter_mut().find(|l| l.id == card_id) {
                    if let Some(cur_idx) = comp_mut.crm_stages.iter().position(|s| s.id == lead.stage_id) {
                        let next_idx = (cur_idx as i32 + delta_col)
                            .clamp(0, (comp_mut.crm_stages.len() as i32) - 1) as usize;
                        lead.stage_id = comp_mut.crm_stages[next_idx].id.clone();
                        lead.probability = comp_mut.crm_stages[next_idx].probability_pct;
                    }
                }
                self.persist();
            }

            // Inline editor moved outside Kanban branch so it's visible in both views
        }

        // Inline editor for all active CRM leads (visible in both Kanban & List views, persisted on blur/change/delete)
        let mut del_lead_id: Option<String> = None;
        let mut lead_dirty = false;
        ui.add_space(6.0);
        ui.collapsing("Edit / Delete CRM Leads", |ui| {
            let comp_mut = self.active_company_mut();
            for lead in &mut comp_mut.crm_leads {
                ui.horizontal_wrapped(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut lead.title).desired_width(180.0)).lost_focus() {
                        lead_dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut lead.partner_name).desired_width(135.0)).lost_focus() {
                        lead_dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut lead.assignee_name).desired_width(110.0)).lost_focus() {
                        lead_dirty = true;
                    }
                    ui.label("₹");
                    if drag_decimal(ui, &mut lead.expected_revenue, 1000.0, 0.0..=100_000_000.0, "").changed() {
                        lead_dirty = true;
                    }
                    ui.label("%");
                    if drag_decimal(ui, &mut lead.probability, 5.0, 0.0..=100.0, "").changed() {
                        lead_dirty = true;
                    }
                    if ui.button("🗑").on_hover_text("Delete lead").clicked() {
                        del_lead_id = Some(lead.id.clone());
                    }
                });
            }
        });
        if let Some(lid) = del_lead_id {
            self.active_company_mut().crm_leads.retain(|l| l.id != lid);
            lead_dirty = true;
        }
        if lead_dirty {
            self.persist();
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(list_mode_key, list_mode);
            d.insert_temp(new_title_key, new_title);
            d.insert_temp(new_partner_key, new_partner);
            d.insert_temp(new_rev_key, new_rev);
            d.insert_temp(msg_key, msg);
        });
    }

    pub fn draw_sales_quotations(&mut self, _ctx: &Context, ui: &mut Ui) {
        let mut dirty = false;
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let sel_so_key = egui::Id::new("so_selected_id");
        let tab_key = egui::Id::new("so_active_tab");
        let coupon_key = egui::Id::new("so_coupon_code");
        let msg_key = egui::Id::new("so_status_msg");

        let mut sel_so_id = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(sel_so_key))
            .unwrap_or_else(|| "so_seed_1".to_string());
        let mut active_tab = ui.ctx().data_mut(|d| d.get_temp::<usize>(tab_key)).unwrap_or(0);
        let mut coupon_code = ui.ctx().data_mut(|d| d.get_temp::<String>(coupon_key)).unwrap_or_default();
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        let erp_tokens = tcraft_erp_ui::ErpDesignTokens::from_host(
            self.ws.theme.dark_mode,
            self.ws.theme.content_scale,
        );
        let (to_confirm, to_deliver, to_invoice, first_confirm, first_deliver, first_invoice) = {
            let comp = self.active_company();
            let mut c_cnt = 0u32;
            let mut d_cnt = 0u32;
            let mut i_cnt = 0u32;
            let mut f_c = None;
            let mut f_d = None;
            let mut f_i = None;
            for so in &comp.sales_orders {
                if matches!(so.state, SalesOrderState::Draft | SalesOrderState::Sent) {
                    c_cnt += 1;
                    if f_c.is_none() {
                        f_c = Some(so.id.clone());
                    }
                }
                if so.state == SalesOrderState::Confirmed
                    && so.lines.iter().any(|l| l.qty_delivered < l.qty_ordered)
                {
                    d_cnt += 1;
                    if f_d.is_none() {
                        f_d = Some(so.id.clone());
                    }
                }
                if so.state == SalesOrderState::Confirmed
                    && so.lines.iter().any(|l| l.qty_invoiced < l.qty_ordered)
                {
                    i_cnt += 1;
                    if f_i.is_none() {
                        f_i = Some(so.id.clone());
                    }
                }
            }
            (c_cnt, d_cnt, i_cnt, f_c, f_d, f_i)
        };
        if let Some(clicked_kpi) = tcraft_erp_ui::erp_pastel_kpi_strip(
            ui,
            &erp_tokens,
            &[
                (to_confirm, "To Confirm", erp_tokens.kpi_peach),
                (to_deliver, "To Deliver", erp_tokens.kpi_lavender),
                (to_invoice, "To Invoice", erp_tokens.kpi_cyan),
            ],
        ) {
            let target = match clicked_kpi {
                0 => first_confirm,
                1 => first_deliver,
                _ => first_invoice,
            };
            if let Some(id) = target {
                sel_so_id = id;
                ui.ctx().data_mut(|d| d.insert_temp(sel_so_key, sel_so_id.clone()));
            }
        }
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Sales Quotations & Orders").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New Quotation").clicked() {
                let comp = self.active_company_mut();
                let id = next_unique_id("so");
                let num = format!("SO/26-27/{:03}", comp.sales_orders.len() + 1);
                let mut so = SalesOrder {
                    id: id.clone(),
                    number: num,
                    state: SalesOrderState::Draft,
                    partner_id: None,
                    partner_name: "New Customer".to_string(),
                    pricelist_id: "pl_inr_std".to_string(),
                    invoicing_policy: InvoicingPolicy::Ordered,
                    validity_date: "2026-12-31".to_string(),
                    date_order: "2026-12-12".to_string(),
                    lines: vec![SalesOrderLine {
                        id: next_unique_id("sol"),
                        product_id: "prod_1".to_string(),
                        product_name: "Industrial Steel Sheet".to_string(),
                        qty_ordered: Decimal::from(5),
                        qty_delivered: Decimal::ZERO,
                        qty_invoiced: Decimal::ZERO,
                        unit_price: Decimal::from(5800),
                        cost_price: Decimal::from(4500),
                        discount_pct: Decimal::ZERO,
                        tax_rate_pct: Decimal::from(18),
                    }],
                    optional_lines: Vec::new(),
                    margin_amount: Decimal::ZERO,
                    margin_pct: Decimal::ZERO,
                    down_payment_pct: Decimal::from(20),
                    down_payment_amount: Decimal::ZERO,
                    portal_token: format!("tok_{}", id),
                    portal_signed_by: None,
                    portal_signed_at: None,
                    delivery_picking_ids: Vec::new(),
                    invoice_voucher_ids: Vec::new(),
                    applied_coupon: None,
                };
                recompute_sales_order_margins(&mut so);
                comp.sales_orders.push(so);
                sel_so_id = id;
                dirty = true;
            }
        });

        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }

        // Order list selector
        let orders = self.active_company().sales_orders.clone();
        ui.horizontal_wrapped(|ui| {
            for o in &orders {
                if ui.selectable_label(sel_so_id == o.id, format!("{} ({})", o.number, o.state.label())).clicked() {
                    sel_so_id = o.id.clone();
                }
            }
        });

        ui.separator();
        if let Some(idx) = self.active_company().sales_orders.iter().position(|o| o.id == sel_so_id) {
            let mut apply_coupon = false;
            let mut confirm_order = false;
            let mut create_down_payment = false;
            let mut delete_so = false;

            let so = &self.active_company().sales_orders[idx];
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&so.number).size(16.0).strong());
                status_badge(ui, &pal, so.state.label(), if so.state == SalesOrderState::Confirmed { UiTone::Success } else { UiTone::Primary });
                ui.add_space(16.0);
                // Smart buttons
                status_badge(ui, &pal, &format!("Deliveries ({})", so.delivery_picking_ids.len()), UiTone::Neutral);
                status_badge(ui, &pal, &format!("Invoices ({})", so.invoice_voucher_ids.len()), UiTone::Neutral);
                if ui.button("Preview Customer Portal Link").clicked() {
                    msg = format!("Portal URL: http://127.0.0.1:8080/portal/quote/{}", so.portal_token);
                }
            });

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for (t_idx, lbl) in ["Order Lines", "Optional Products", "Other Info"].iter().enumerate() {
                    if ui.selectable_label(active_tab == t_idx, *lbl).clicked() {
                        active_tab = t_idx;
                    }
                }
            });

            ui.group(|ui| {
                let so_mut = &mut self.active_company_mut().sales_orders[idx];
                ui.horizontal_wrapped(|ui| {
                    ui.label("Customer:");
                    if ui.add(egui::TextEdit::singleline(&mut so_mut.partner_name).desired_width(220.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("Valid Until:");
                    if ui.add(egui::TextEdit::singleline(&mut so_mut.validity_date).desired_width(105.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("Pricelist:");
                    if ui.add(egui::TextEdit::singleline(&mut so_mut.pricelist_id).desired_width(115.0)).lost_focus() {
                        dirty = true;
                    }
                    if ui.button("🗑 Delete Quotation").clicked() {
                        delete_so = true;
                    }
                });
                ui.separator();
                match active_tab {
                    0 => {
                        let mut del_line_idx: Option<usize> = None;
                        for (l_idx, line) in so_mut.lines.iter_mut().enumerate() {
                            ui.horizontal_wrapped(|ui| {
                                if ui.add(egui::TextEdit::singleline(&mut line.product_name).desired_width(190.0)).lost_focus() {
                                    dirty = true;
                                }
                                ui.label("Qty:");
                                if drag_decimal(ui, &mut line.qty_ordered, 1.0, 1.0..=10_000.0, "").changed() {
                                    dirty = true;
                                }
                                ui.label("Unit ₹:");
                                if drag_decimal(ui, &mut line.unit_price, 100.0, 0.0..=10_000_000.0, "").changed() {
                                    dirty = true;
                                }
                                ui.label("Disc %:");
                                if drag_decimal(ui, &mut line.discount_pct, 1.0, 0.0..=100.0, "").changed() {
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
                            so_mut.lines.remove(dl);
                            dirty = true;
                        }
                        if ui.button("+ Add Line").clicked() {
                            so_mut.lines.push(SalesOrderLine {
                                id: next_unique_id("sol"),
                                product_id: "prod_new".to_string(),
                                product_name: "New Product / Service".to_string(),
                                qty_ordered: Decimal::ONE,
                                qty_delivered: Decimal::ZERO,
                                qty_invoiced: Decimal::ZERO,
                                unit_price: Decimal::from(1000),
                                cost_price: Decimal::from(700),
                                discount_pct: Decimal::ZERO,
                                tax_rate_pct: Decimal::from(18),
                            });
                            dirty = true;
                        }
                        recompute_sales_order_margins(so_mut);
                    }
                    1 => {
                        if so_mut.optional_lines.is_empty() {
                            empty_state_card(ui, &pal, "No Optional Upsells", "Add optional add-on products customers can toggle on the portal.", "");
                        }
                    }
                    _ => {
                        ui.label(format!("Pricelist: {}", so_mut.pricelist_id));
                        ui.label(format!("Invoicing Policy: {}", so_mut.invoicing_policy.label()));
                        ui.label(format!("Order Date: {}", so_mut.date_order));
                        ui.label(format!("Valid Until: {}", so_mut.validity_date));
                        ui.label(format!("Portal Token: {}", so_mut.portal_token));
                    }
                }
            });

            let so_ro = &self.active_company().sales_orders[idx];
            let sub = sales_order_subtotal(so_ro);
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut coupon_code).hint_text("Promo Code (e.g. TCRAFT10)"));
                if ui.button("Apply Coupon / Loyalty").clicked() && !coupon_code.trim().is_empty() {
                    apply_coupon = true;
                }
                if so_ro.state == SalesOrderState::Draft && primary_button(ui, &pal, "Confirm Order").clicked() {
                    confirm_order = true;
                }
                if ui.button("Create 20% Down-Payment Invoice").clicked() {
                    create_down_payment = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_badge(
                        ui,
                        &pal,
                        &format!("Margin: ₹{} ({}%)", so_ro.margin_amount, so_ro.margin_pct),
                        UiTone::Success,
                    );
                    ui.label(RichText::new(format!("Subtotal: ₹{}", sub)).strong());
                });
            });

            if apply_coupon {
                let progs = self.active_company().loyalty_programs.clone();
                let so_mut = &mut self.active_company_mut().sales_orders[idx];
                match apply_loyalty_code(so_mut, &progs, &coupon_code) {
                    Ok(disc) => {
                        msg = format!("Applied coupon '{}': -₹{}", coupon_code.trim(), disc);
                        dirty = true;
                    }
                    Err(e) => msg = e,
                }
                coupon_code.clear();
            }
            if confirm_order {
                self.active_company_mut().sales_orders[idx].state = SalesOrderState::Confirmed;
                msg = "Sales Order confirmed!".to_string();
                dirty = true;
            }
            if delete_so {
                self.active_company_mut().sales_orders.remove(idx);
                sel_so_id = self
                    .active_company()
                    .sales_orders
                    .first()
                    .map(|o| o.id.clone())
                    .unwrap_or_default();
                msg = "Sales Quotation deleted.".to_string();
                dirty = true;
            }
            if create_down_payment {
                dirty = true;
                let comp = self.active_company_mut();
                let dp = compute_down_payment(&comp.sales_orders[idx], Decimal::from(20), None);
                let deb_id = crate::accounting::ensure_ledger_id(comp, &comp.sales_orders[idx].partner_name.clone(), "Sundry Debtors", DrCr::Dr);
                let adv_id = crate::accounting::ensure_ledger_id(comp, "Customer Advances", "Current Liabilities", DrCr::Cr);
                let vid = next_unique_id("v_dp");
                let mut v = Voucher::new_empty(VoucherType::Sales, "2026-12-12");
                v.id = vid.clone();
                v.voucher_number = format!("DP/{:04}", comp.vouchers.len() + 1);
                v.narration = format!("20% Down Payment for {}", comp.sales_orders[idx].number);
                v.grand_total = dp;
                v.entries = vec![
                    VoucherLedgerEntry {
                        ledger_id: deb_id,
                        drcr: DrCr::Dr,
                        amount: dp,
                        cost_centre: String::new(),
                    },
                    VoucherLedgerEntry {
                        ledger_id: adv_id,
                        drcr: DrCr::Cr,
                        amount: dp,
                        cost_centre: String::new(),
                    },
                ];
                comp.vouchers.push(v);
                comp.sales_orders[idx].down_payment_amount = dp;
                comp.sales_orders[idx].invoice_voucher_ids.push(vid);
                msg = format!("Created Down-Payment Invoice for ₹{}", dp);
            }
        }

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_so_key, sel_so_id);
            d.insert_temp(tab_key, active_tab);
            d.insert_temp(coupon_key, coupon_code);
            d.insert_temp(msg_key, msg);
        });
    }

    pub fn draw_pricelists_and_loyalty(&mut self, _ctx: &Context, ui: &mut Ui) {
        let mut dirty = false;
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("Pricelists, Loyalty & Subscriptions").size(pal.heading_font_size).strong());
        ui.add_space(6.0);

        let qty_key = egui::Id::new("pl_test_qty");
        let base_key = egui::Id::new("pl_test_base");
        let mut test_qty = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(qty_key)).unwrap_or(Decimal::from(12));
        let mut test_base = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(base_key)).unwrap_or(Decimal::from(5800));

        if !self.active_company().pricelists.is_empty() {
            ui.group(|ui| {
                let pl = &mut self.active_company_mut().pricelists[0];
                ui.horizontal(|ui| {
                    ui.label("Pricelist:");
                    if ui.add(egui::TextEdit::singleline(&mut pl.name).desired_width(200.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label(format!("({})", pl.currency));
                    if ui.button("+ Add Rule").clicked() {
                        pl.rules.push(tcraft_sales::PricelistRule {
                            id: next_unique_id("plr"),
                            pricelist_id: pl.id.clone(),
                            name: "New Discount Rule".into(),
                            product_id: None,
                            category: None,
                            min_qty: Decimal::ONE,
                            valid_from: None,
                            valid_to: None,
                            mode: tcraft_sales::PricelistComputeMode::PercentDiscount,
                            value: Decimal::from(5),
                        });
                        dirty = true;
                    }
                });
                let mut del_rule: Option<usize> = None;
                for (r_idx, r) in pl.rules.iter_mut().enumerate() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::TextEdit::singleline(&mut r.name).desired_width(170.0)).lost_focus() {
                            dirty = true;
                        }
                        ui.label("Min Qty:");
                        if drag_decimal(ui, &mut r.min_qty, 1.0, 1.0..=10_000.0, "").changed() {
                            dirty = true;
                        }
                        ui.label(format!("Mode: {:?} | Value:", r.mode));
                        if drag_decimal(ui, &mut r.value, 1.0, 0.0..=1_000_000.0, "").changed() {
                            dirty = true;
                        }
                        if ui.button("🗑").on_hover_text("Delete rule").clicked() {
                            del_rule = Some(r_idx);
                        }
                    });
                }
                if let Some(dr) = del_rule {
                    pl.rules.remove(dr);
                    dirty = true;
                }
                ui.separator();
                ui.label(RichText::new("Test Price Calculator").strong());
                ui.horizontal_wrapped(|ui| {
                    ui.label("Base Price ₹:");
                    drag_decimal(ui, &mut test_base, 50.0, 0.0..=1_000_000.0, "");
                    ui.label("Qty:");
                    drag_decimal(ui, &mut test_qty, 1.0, 1.0..=10_000.0, "");
                    let calc = resolve_pricelist_price(
                        pl,
                        "prod_1",
                        "Goods",
                        test_base,
                        Decimal::from(4500),
                        test_qty,
                        "2026-12-12",
                    );
                    status_badge(
                        ui,
                        &pal,
                        &format!(
                            "Resolved: ₹{} ({})",
                            calc.unit_price,
                            calc.matched_rule_name.as_deref().unwrap_or("Base Price")
                        ),
                        UiTone::Success,
                    );
                });
            });
        }

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.label(RichText::new("Active Loyalty & Promo Programs").strong());
            let mut del_lp: Option<usize> = None;
            let lp_len = self.active_company().loyalty_programs.len();
            for idx in 0..lp_len {
                let lp = &mut self.active_company_mut().loyalty_programs[idx];
                ui.horizontal_wrapped(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut lp.name).desired_width(180.0)).lost_focus() {
                        dirty = true;
                    }
                    if let Some(r) = lp.rules.first_mut() {
                        ui.label("Min ₹:");
                        if drag_decimal(ui, &mut r.min_amount, 100.0, 0.0..=10_000_000.0, "").changed() {
                            dirty = true;
                        }
                        if let Some(code) = &r.promo_code {
                            ui.label(format!("Code: {}", code));
                        }
                    }
                    if ui.button("🗑").on_hover_text("Delete program").clicked() {
                        del_lp = Some(idx);
                    }
                });
            }
            if let Some(dl) = del_lp {
                self.active_company_mut().loyalty_programs.remove(dl);
                dirty = true;
            }
        });

        ui.add_space(8.0);
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Subscriptions (MRR / ARR)").strong());
                if ui.button("+ Add Subscription").clicked() {
                    self.active_company_mut().subscription_plans.push(tcraft_sales::SubscriptionPlan {
                        id: next_unique_id("sub"),
                        name: "Annual Maintenance Plan".into(),
                        partner_name: "New Subscriber".into(),
                        interval_months: 1,
                        mrr: Decimal::from(5000),
                        arr: Decimal::from(60000),
                        next_invoice_date: "2027-01-01".into(),
                        state: "Active".into(),
                        proration_enabled: true,
                    });
                    dirty = true;
                }
            });
            let mut del_sub: Option<usize> = None;
            let sub_len = self.active_company().subscription_plans.len();
            for idx in 0..sub_len {
                let sub = &mut self.active_company_mut().subscription_plans[idx];
                ui.horizontal_wrapped(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut sub.name).desired_width(170.0)).lost_focus() {
                        dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut sub.partner_name).desired_width(140.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("MRR ₹:");
                    if drag_decimal(ui, &mut sub.mrr, 500.0, 0.0..=10_000_000.0, "").changed() {
                        sub.arr = sub.mrr * Decimal::from(12);
                        dirty = true;
                    }
                    ui.label("Next:");
                    if ui.add(egui::TextEdit::singleline(&mut sub.next_invoice_date).desired_width(95.0)).lost_focus() {
                        dirty = true;
                    }
                    status_badge(ui, &pal, &sub.state, UiTone::Success);
                    if ui.button("🗑").on_hover_text("Delete subscription").clicked() {
                        del_sub = Some(idx);
                    }
                });
            }
            if let Some(ds) = del_sub {
                self.active_company_mut().subscription_plans.remove(ds);
                dirty = true;
            }
        });

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(qty_key, test_qty);
            d.insert_temp(base_key, test_base);
        });
    }

    pub fn draw_pos_restaurant(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let sel_tbl_key = egui::Id::new("pos_sel_tbl");
        let tip_key = egui::Id::new("pos_tip_amt");
        let split_open_key = egui::Id::new("pos_split_open");
        let msg_key = egui::Id::new("pos_rest_msg");

        let mut sel_tbl = ui.ctx().data_mut(|d| d.get_temp::<String>(sel_tbl_key)).unwrap_or_else(|| "T-02".to_string());
        let mut tip_amt = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(tip_key)).unwrap_or(Decimal::from(50));
        let mut split_open = ui.ctx().data_mut(|d| d.get_temp::<bool>(split_open_key)).unwrap_or(false);
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        let pending_cnt = self
            .active_company()
            .pos_offline_queue
            .iter()
            .filter(|o| o.status == PosSyncStatus::Pending)
            .count();

        let hw = SimulatedPosHardware {
            printer_online: true,
            scale_online: true,
            display_online: true,
            mock_weight_kg: Decimal::new(125, 2),
        };

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("POS Restaurant Floor, KOT & Offline Sync").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if pending_cnt == 0 {
                status_badge(ui, &pal, "Synced", UiTone::Success);
            } else {
                status_badge(ui, &pal, &format!("Offline: {} queued", pending_cnt), UiTone::Warning);
                if ui.button("Sync Now").clicked() {
                    let comp = self.active_company_mut();
                    let mut synced_list = Vec::new();
                    for ord in &mut comp.pos_offline_queue {
                        if merge_idempotent_pos_orders(&mut synced_list, ord.clone()) {
                            ord.status = PosSyncStatus::Synced;
                        }
                    }
                    msg = format!("Idempotently synced {} queued POS order(s).", synced_list.len());
                    self.persist();
                }
            }
            if ui.button("Queue Offline Order").clicked() {
                enqueue_offline_order(
                    &mut self.active_company_mut().pos_offline_queue,
                    "TERM-1",
                    "2026-12-12T12:00:00Z",
                    &sel_tbl,
                    Decimal::from(680),
                    "{}".into(),
                );
                msg = "Queued offline POS order in local outbox.".to_string();
                self.persist();
            }
        });

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            status_badge(ui, &pal, if EscPosPrinter::is_connected(&hw) { "ESC/POS Printer: Ready" } else { "Printer: Offline" }, UiTone::Success);
            status_badge(ui, &pal, &format!("Scale: {} kg", hw.read_weight_kg().unwrap_or(Decimal::ZERO)), UiTone::Primary);
            status_badge(ui, &pal, if CustomerDisplay::is_connected(&hw) { "Customer Display: Online" } else { "Display: Offline" }, UiTone::Success);
        });

        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Primary);
        }

        ui.add_space(8.0);
        let floors = self.active_company().pos_floors.clone();
        for fl in &floors {
            ui.group(|ui| {
                ui.label(RichText::new(&fl.name).strong());
                ui.horizontal_wrapped(|ui| {
                    for t in &fl.tables {
                        let tone = match t.status {
                            TableStatus::Free => UiTone::Success,
                            TableStatus::Occupied => UiTone::Warning,
                            TableStatus::BillPrinted => UiTone::Primary,
                        };
                        ui.group(|ui| {
                            ui.label(RichText::new(format!("{} ({} seats)", t.name, t.seats)).strong());
                            status_badge(ui, &pal, t.status.label(), tone);
                            if ui.selectable_label(sel_tbl == t.name, "Select Table").clicked() {
                                sel_tbl = t.name.clone();
                            }
                            if ui.small_button("Cycle Status").clicked() {
                                let next_st = match t.status {
                                    TableStatus::Free => TableStatus::Occupied,
                                    TableStatus::Occupied => TableStatus::BillPrinted,
                                    TableStatus::BillPrinted => TableStatus::Free,
                                };
                                for f_mut in &mut self.active_company_mut().pos_floors {
                                    if let Some(t_mut) = f_mut.tables.iter_mut().find(|x| x.name == t.name) {
                                        t_mut.status = next_st;
                                    }
                                }
                                self.persist();
                            }
                        });
                    }
                });
            });
        }

        let sample_items = vec![
            KotItem {
                product_name: "Paneer Tikka Platter".into(),
                qty: Decimal::from(2),
                unit_price: Decimal::from(280),
                category: "Kitchen".into(),
                seat_no: 1,
                notes: "".into(),
            },
            KotItem {
                product_name: "Mint Mojito".into(),
                qty: Decimal::ONE,
                unit_price: Decimal::from(140),
                category: "Bar / Drinks".into(),
                seat_no: 2,
                notes: "No sugar".into(),
            },
        ];

        ui.add_space(6.0);
        let tcp_host_k = egui::Id::new("pos_tcp_host");
        let mut tcp_host = ui.ctx().data_mut(|d| d.get_temp::<String>(tcp_host_k)).unwrap_or_else(|| "127.0.0.1".into());
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Selected Table: {} | Tip ₹:", sel_tbl));
            drag_decimal(ui, &mut tip_amt, 10.0, 0.0..=5000.0, "");
            if primary_button(ui, &pal, "Send KOT (Kitchen / Bar)").clicked() {
                let prev_items: Vec<KotItem> = self
                    .active_company()
                    .pos_kots
                    .iter()
                    .filter(|k| k.table_name == sel_tbl)
                    .flat_map(|k| k.items.clone())
                    .collect();
                let delta = tcraft_pos::diff_cart_for_kot(&sample_items, &prev_items);
                if delta.is_empty() {
                    msg = format!("All current items for {} already sent to KOT.", sel_tbl);
                } else {
                    let kots = route_items_to_kots(&sel_tbl, &delta, "2026-12-12 12:15");
                    let count = kots.len();
                    self.active_company_mut().pos_kots.extend(kots);
                    msg = format!("Dispatched {} delta KOT ticket(s) for {}!", count, sel_tbl);
                    self.persist();
                }
            }
            if ui.button("Split Bill by Seat").clicked() {
                split_open = !split_open;
            }
            ui.label("ESC/POS TCP:");
            ui.add(egui::TextEdit::singleline(&mut tcp_host).desired_width(110.0));
            if ui.button("Kick Drawer (9100)").clicked() {
                use tcraft_pos::EscPosPrinter;
                let printer = tcraft_pos::TcpEscPosPrinter { host: tcp_host.clone(), port: 9100 };
                match printer.kick_cash_drawer() {
                    Ok(()) => msg = format!("Cash drawer kicked via TCP {}:9100", tcp_host),
                    Err(e) => msg = e,
                }
            }
        });
        ui.ctx().data_mut(|d| d.insert_temp(tcp_host_k, tcp_host));

        if split_open {
            ui.group(|ui| {
                ui.label(RichText::new(format!("Split Bill Preview — {} (incl. ₹{} Tip)", sel_tbl, tip_amt)).strong());
                for (seat, amt) in split_bill_by_seat(&sample_items, tip_amt) {
                    ui.label(format!("• Seat {}: ₹{}", seat, amt));
                }
            });
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_tbl_key, sel_tbl);
            d.insert_temp(tip_key, tip_amt);
            d.insert_temp(split_open_key, split_open);
            d.insert_temp(msg_key, msg);
        });
    }
}
