//! Phase 0 Core Platform Screens: Partners, Product Catalog, Activity Inbox, Sequences & Cron, RBAC Matrix.

use super::TCraftApp;
use crate::models::{dec, Decimal, UserRole};
use crate::ui_engine::{
    chatter_drawer, data_table, empty_state_card, kpi_card, primary_button, status_badge,
    TableColumn, UiPalette, UiTone,
};
use eframe::egui::{self, Context, RichText, Ui};

impl TCraftApp {
    pub fn draw_partners(&mut self, ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Unified Partner Directory (Customers, Vendors & Contacts)").size(pal.heading_font_size).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(if self.show_chatter { "Hide Chatter (Ctrl+Shift+C)" } else { "💬 Chatter (Ctrl+Shift+C)" }).clicked() {
                    self.show_chatter = !self.show_chatter;
                }
                if primary_button(ui, &pal, "+ New Partner").clicked() {
                    self.selected_partner_id = None;
                    self.partner_name_draft.clear();
                    self.partner_gstin_draft.clear();
                    self.partner_email_draft.clear();
                    self.partner_phone_draft.clear();
                }
            });
        });
        ui.separator();

        let comp = self.active_company().clone();
        let cust_count = comp.partners.iter().filter(|p| p.is_customer).count();
        let vend_count = comp.partners.iter().filter(|p| p.is_vendor).count();
        ui.horizontal(|ui| {
            kpi_card(ui, &pal, "Total Partners", &comp.partners.len().to_string(), None, UiTone::Primary);
            kpi_card(ui, &pal, "Customers", &cust_count.to_string(), None, UiTone::Success);
            kpi_card(ui, &pal, "Vendors", &vend_count.to_string(), None, UiTone::Warning);
        });
        ui.add_space(8.0);

        ui.columns(2, |cols| {
            // Left: Searchable Partner Table
            cols[0].horizontal(|ui| {
                ui.label("Search:");
                ui.add(egui::TextEdit::singleline(&mut self.partner_search).desired_width(220.0).hint_text("Filter by name, GSTIN, email..."));
            });
            let q = self.partner_search.trim().to_lowercase();
            let filtered: Vec<&tcraft_core::Partner> = comp
                .partners
                .iter()
                .filter(|p| {
                    q.is_empty()
                        || p.name.to_lowercase().contains(&q)
                        || p.gstin.to_lowercase().contains(&q)
                        || p.email.to_lowercase().contains(&q)
                })
                .collect();

            if filtered.is_empty() {
                if empty_state_card(
                    &mut cols[0],
                    &pal,
                    "No Partners Found",
                    "Create a unified Customer/Vendor partner record with GSTIN, addresses, and credit limit.",
                    "+ Add Sample Partner",
                ) {
                    let id = format!("prt_{}", chrono::Utc::now().timestamp_millis());
                    self.active_company_mut().partners.push(tcraft_core::Partner {
                        id: id.clone(),
                        partner_type: tcraft_core::PartnerType::Company,
                        parent_id: None,
                        name: "Acme India Pvt Ltd".into(),
                        legal_name: "Acme India Private Limited".into(),
                        gstin: "29AABCA1234F1Z5".into(),
                        pan: "AABCA1234F".into(),
                        email: "accounts@acme.in".into(),
                        phone: "+91 80 4000 1234".into(),
                        mobile: "+91 98450 11223".into(),
                        addresses: Vec::new(),
                        tags: vec!["B2B".into()],
                        is_customer: true,
                        is_vendor: true,
                        is_employee: false,
                        credit_limit: dec(500_000.0),
                        linked_ledger_id: None,
                    });
                    self.selected_partner_id = Some(id);
                    self.persist();
                    self.set_status("Sample Partner created", false);
                }
            } else {
                let table_cols = [
                    TableColumn { header: "Name", numeric: false, width: 170.0 },
                    TableColumn { header: "GSTIN", numeric: false, width: 130.0 },
                    TableColumn { header: "Role", numeric: false, width: 90.0 },
                    TableColumn { header: "Credit Limit", numeric: true, width: 95.0 },
                ];
                let rows: Vec<Vec<String>> = filtered
                    .iter()
                    .map(|p| {
                        let role = match (p.is_customer, p.is_vendor) {
                            (true, true) => "Cust & Vend",
                            (true, false) => "Customer",
                            (false, true) => "Vendor",
                            _ => "Contact",
                        };
                        vec![
                            p.name.clone(),
                            if p.gstin.is_empty() { "-".into() } else { p.gstin.clone() },
                            role.into(),
                            format!("{:.2}", p.credit_limit),
                        ]
                    })
                    .collect();
                if let Some(sel) = data_table(
                    &mut cols[0],
                    &pal,
                    "partners_tbl",
                    &table_cols,
                    &rows,
                    &mut self.partner_selected_row,
                    None,
                ) {
                    if let Some(p) = filtered.get(sel) {
                        self.selected_partner_id = Some(p.id.clone());
                        self.partner_name_draft = p.name.clone();
                        self.partner_gstin_draft = p.gstin.clone();
                        self.partner_email_draft = p.email.clone();
                        self.partner_phone_draft = p.phone.clone();
                    }
                }
            }

            // Right: Tabbed Partner Form
            egui::Frame::group(cols[1].style()).fill(pal.card).inner_margin(pal.card_margin).show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.partner_detail_tab, 0, "General");
                    ui.selectable_value(&mut self.partner_detail_tab, 1, "Addresses");
                    ui.selectable_value(&mut self.partner_detail_tab, 2, "Accounting");
                });
                ui.separator();
                match self.partner_detail_tab {
                    0 => {
                        egui::Grid::new("prt_gen_grid").num_columns(2).spacing(pal.grid_spacing).show(ui, |ui| {
                            ui.label("Partner Name:");
                            ui.add(egui::TextEdit::singleline(&mut self.partner_name_draft).desired_width(220.0));
                            ui.end_row();
                            ui.label("GSTIN:");
                            ui.add(egui::TextEdit::singleline(&mut self.partner_gstin_draft).desired_width(180.0));
                            ui.end_row();
                            ui.label("Email:");
                            ui.add(egui::TextEdit::singleline(&mut self.partner_email_draft).desired_width(220.0));
                            ui.end_row();
                            ui.label("Phone:");
                            ui.add(egui::TextEdit::singleline(&mut self.partner_phone_draft).desired_width(180.0));
                            ui.end_row();
                            ui.label("Flags:");
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut self.partner_is_cust_draft, "Customer");
                                ui.checkbox(&mut self.partner_is_vend_draft, "Vendor");
                            });
                            ui.end_row();
                        });
                        ui.add_space(8.0);
                        if primary_button(ui, &pal, "💾 Save Partner").clicked() && !self.partner_name_draft.trim().is_empty() {
                            let name = self.partner_name_draft.trim().to_string();
                            let gstin = self.partner_gstin_draft.trim().to_uppercase();
                            let email = self.partner_email_draft.trim().to_string();
                            let phone = self.partner_phone_draft.trim().to_string();
                            let is_c = self.partner_is_cust_draft;
                            let is_v = self.partner_is_vend_draft;
                            if let Some(pid) = self.selected_partner_id.clone() {
                                if let Some(p) = self.active_company_mut().partners.iter_mut().find(|x| x.id == pid) {
                                    p.name = name;
                                    p.gstin = gstin;
                                    p.email = email;
                                    p.phone = phone;
                                    p.is_customer = is_c;
                                    p.is_vendor = is_v;
                                }
                            } else {
                                let pid = format!("prt_{}", chrono::Utc::now().timestamp_millis());
                                self.active_company_mut().partners.push(tcraft_core::Partner {
                                    id: pid.clone(),
                                    partner_type: tcraft_core::PartnerType::Company,
                                    parent_id: None,
                                    name: name.clone(),
                                    legal_name: name,
                                    gstin,
                                    pan: String::new(),
                                    email,
                                    phone,
                                    mobile: String::new(),
                                    addresses: Vec::new(),
                                    tags: Vec::new(),
                                    is_customer: is_c,
                                    is_vendor: is_v,
                                    is_employee: false,
                                    credit_limit: Decimal::ZERO,
                                    linked_ledger_id: None,
                                });
                                self.selected_partner_id = Some(pid);
                            }
                            self.persist();
                            self.set_status("Partner saved", false);
                        }
                    }
                    1 => {
                        if let Some(pid) = self.selected_partner_id.clone() {
                            if let Some(p) = comp.partners.iter().find(|x| x.id == pid) {
                                for a in &p.addresses {
                                    ui.label(format!("• [{}] {}, {}, {} ({})", a.label, a.line1, a.city, a.state, a.pin_code));
                                }
                            }
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut self.partner_addr_draft).desired_width(220.0).hint_text("Address line, city..."));
                                if ui.button("+ Add Address").clicked() {
                                    let line1 = if self.partner_addr_draft.trim().is_empty() {
                                        "New Address".to_string()
                                    } else {
                                        self.partner_addr_draft.trim().to_string()
                                    };
                                    let st = self.active_company().state.clone();
                                    let sc = self.active_company().state_code.clone();
                                    if let Some(p) = self.active_company_mut().partners.iter_mut().find(|x| x.id == pid) {
                                        p.addresses.push(tcraft_core::PartnerAddress {
                                            id: format!("addr_{}", chrono::Utc::now().timestamp_millis()),
                                            label: "Office".into(),
                                            line1,
                                            city: String::new(),
                                            state: st,
                                            state_code: sc,
                                            pin_code: String::new(),
                                            country: "India".into(),
                                            is_default: p.addresses.is_empty(),
                                        });
                                    }
                                    self.partner_addr_draft.clear();
                                    self.persist();
                                }
                            });
                        } else {
                            ui.label("Select or save a Partner first to manage addresses.");
                        }
                    }
                    _ => {
                        ui.label("Linked Ledger & Credit Control");
                        if let Some(pid) = &self.selected_partner_id {
                            if let Some(p) = comp.partners.iter().find(|x| &x.id == pid) {
                                ui.label(format!("Credit Limit: ₹ {:.2}", p.credit_limit));
                                ui.label(format!("Linked Ledger: {}", p.linked_ledger_id.as_deref().unwrap_or("Auto / None")));
                            }
                        }
                    }
                }
            });
        });

        let entity_id = self.selected_partner_id.clone().unwrap_or_else(|| "global".into());
        let (post_note, sched_sum, done_id) = chatter_drawer(
            ctx,
            &pal,
            &mut self.show_chatter,
            "Partner",
            &entity_id,
            &comp.chatter_messages,
            &comp.scheduled_activities,
            &mut self.chatter_note_draft,
            &mut self.chatter_activity_draft,
        );
        self.apply_chatter_actions("Partner", &entity_id, post_note, sched_sum, done_id);
    }

    pub fn apply_chatter_actions(
        &mut self,
        entity_type: &str,
        entity_id: &str,
        post_note: Option<String>,
        sched_sum: Option<String>,
        done_id: Option<String>,
    ) {
        let mut changed = false;
        let author = self.login_username.clone();
        if let Some(body) = post_note {
            self.active_company_mut().chatter_messages.push(tcraft_core::ChatterMessage {
                id: format!("msg_{}", chrono::Utc::now().timestamp_millis()),
                entity_type: entity_type.to_string(),
                entity_id: entity_id.to_string(),
                kind: tcraft_core::ChatterKind::Note,
                author: author.clone(),
                body,
                field_diffs_json: String::new(),
                created_at: chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string(),
            });
            changed = true;
        }
        if let Some(summary) = sched_sum {
            let due = self.active_date.clone();
            self.active_company_mut().scheduled_activities.push(tcraft_core::ScheduledActivity {
                id: format!("act_{}", chrono::Utc::now().timestamp_millis()),
                entity_type: entity_type.to_string(),
                entity_id: entity_id.to_string(),
                activity_type: tcraft_core::ActivityType::Todo,
                summary,
                due_date: due,
                assignee_id: author,
                state: tcraft_core::ActivityState::Today,
            });
            changed = true;
        }
        if let Some(id) = done_id {
            if let Some(a) = self.active_company_mut().scheduled_activities.iter_mut().find(|x| x.id == id) {
                a.state = tcraft_core::ActivityState::Done;
                changed = true;
            }
        }
        if changed {
            self.persist();
        }
    }

    pub fn draw_product_catalog(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("Product Templates, Variants, UoM & Packaging").size(pal.heading_font_size).strong());
        ui.separator();

        let comp = self.active_company().clone();
        ui.horizontal(|ui| {
            kpi_card(ui, &pal, "Templates", &comp.product_templates.len().to_string(), None, UiTone::Primary);
            kpi_card(ui, &pal, "Variants", &comp.product_variants.len().to_string(), None, UiTone::Success);
            kpi_card(ui, &pal, "Packagings", &comp.product_packagings.len().to_string(), None, UiTone::Neutral);
        });
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.product_catalog_tab, 0, "Variants Matrix");
            ui.selectable_value(&mut self.product_catalog_tab, 1, "Packaging & Barcodes");
            ui.selectable_value(&mut self.product_catalog_tab, 2, "UoM Conversions");
        });
        ui.separator();

        match self.product_catalog_tab {
            0 => {
                egui::Frame::group(ui.style()).fill(pal.card).inner_margin(pal.card_margin).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("SKU:"); ui.add(egui::TextEdit::singleline(&mut self.prod_sku_draft).desired_width(110.0));
                        ui.label("Attr Combo:"); ui.add(egui::TextEdit::singleline(&mut self.prod_combo_draft).desired_width(150.0).hint_text("Size: L, Color: Blue"));
                        ui.label("Barcode:"); ui.add(egui::TextEdit::singleline(&mut self.prod_bc_draft).desired_width(130.0));
                        ui.label("Sale ₹:"); ui.add(egui::TextEdit::singleline(&mut self.prod_price_draft).desired_width(90.0));
                        if primary_button(ui, &pal, "+ Add Variant").clicked() {
                            let price = dec(self.prod_price_draft.trim().parse::<f64>().unwrap_or(0.0));
                            let sku = if self.prod_sku_draft.trim().is_empty() {
                                format!("SKU-{}", self.active_company().product_variants.len() + 1)
                            } else {
                                self.prod_sku_draft.trim().to_string()
                            };
                            let barcode = self.prod_bc_draft.trim().to_string();
                            let attr_combo = self.prod_combo_draft.trim().to_string();
                            self.active_company_mut().product_variants.push(tcraft_core::ProductVariant {
                                id: format!("pv_{}", chrono::Utc::now().timestamp_millis()),
                                template_id: "tpl_default".into(),
                                sku,
                                barcode,
                                attr_combo,
                                cost_price: price * dec(0.75),
                                sale_price: price,
                                kind: tcraft_core::ProductKind::Goods,
                            });
                            self.prod_sku_draft.clear();
                            self.prod_bc_draft.clear();
                            self.persist();
                            self.set_status("Product variant added", false);
                        }
                    });
                });
                ui.add_space(6.0);
                if comp.product_variants.is_empty() {
                    empty_state_card(ui, &pal, "No Product Variants", "Add SKU variants with attribute combinations and barcodes above.", "");
                } else {
                    let cols = [
                        TableColumn { header: "SKU", numeric: false, width: 130.0 },
                        TableColumn { header: "Attributes", numeric: false, width: 180.0 },
                        TableColumn { header: "Barcode", numeric: false, width: 130.0 },
                        TableColumn { header: "Sale Price", numeric: true, width: 100.0 },
                    ];
                    let rows: Vec<Vec<String>> = comp
                        .product_variants
                        .iter()
                        .map(|v| vec![v.sku.clone(), v.attr_combo.clone(), v.barcode.clone(), format!("{:.2}", v.sale_price)])
                        .collect();
                    data_table(ui, &pal, "pv_tbl", &cols, &rows, &mut self.product_selected_row, None);
                }
            }
            1 => {
                for pk in &comp.product_packagings {
                    ui.label(format!("• {} — Qty/Pack: {} | Barcode: {}", pk.name, pk.qty_per_pack, pk.barcode));
                }
                if comp.product_packagings.is_empty() {
                    ui.label(RichText::new("No packagings configured yet.").color(pal.muted));
                }
            }
            _ => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("From:"); ui.add(egui::TextEdit::singleline(&mut self.uom_from_draft).desired_width(80.0));
                    ui.label("To:"); ui.add(egui::TextEdit::singleline(&mut self.uom_to_draft).desired_width(80.0));
                    ui.label("Factor:"); ui.add(egui::TextEdit::singleline(&mut self.uom_factor_draft).desired_width(80.0));
                    if ui.button("+ Add UoM Conversion").clicked() {
                        let factor = dec(self.uom_factor_draft.trim().parse::<f64>().unwrap_or(1.0));
                        let from_uom = if self.uom_from_draft.trim().is_empty() {
                            "BOX".to_string()
                        } else {
                            self.uom_from_draft.trim().to_uppercase()
                        };
                        let to_uom = if self.uom_to_draft.trim().is_empty() {
                            "PCS".to_string()
                        } else {
                            self.uom_to_draft.trim().to_uppercase()
                        };
                        self.active_company_mut().uom_conversions.push(tcraft_core::UomConversion {
                            id: format!("uom_{}", chrono::Utc::now().timestamp_millis()),
                            category_id: "uom_cat_unit".into(),
                            from_uom,
                            to_uom,
                            factor,
                        });
                        self.persist();
                    }
                });
                for uc in &comp.uom_conversions {
                    ui.label(format!("• 1 {} = {} {}", uc.from_uom, uc.factor, uc.to_uom));
                }
                ui.add_space(6.0);
                let uom_test_qty_k = egui::Id::new("core_uom_test_qty");
                let uom_test_res_k = egui::Id::new("core_uom_test_res");
                let mut test_qty = ui.ctx().data_mut(|d| d.get_temp::<String>(uom_test_qty_k)).unwrap_or_else(|| "2".into());
                let mut test_res = ui.ctx().data_mut(|d| d.get_temp::<(bool, String)>(uom_test_res_k)).unwrap_or_default();
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("UoM Converter Test:").strong());
                    ui.add(egui::TextEdit::singleline(&mut test_qty).desired_width(55.0));
                    if ui.button("Convert (convert_qty)").clicked() {
                        let q = dec(test_qty.trim().parse::<f64>().unwrap_or(1.0));
                        let cats = vec![
                            tcraft_core::UomCategory { id: "uom_cat_unit".into(), name: "Units".into(), base_uom: "PCS".into() },
                            tcraft_core::UomCategory { id: "uom_cat_wt".into(), name: "Weight".into(), base_uom: "G".into() },
                        ];
                        match tcraft_core::convert_qty(q, &self.uom_from_draft.trim().to_uppercase(), &self.uom_to_draft.trim().to_uppercase(), &cats, &comp.uom_conversions) {
                            Ok(v) => test_res = (true, format!("{} {} = {} {}", q, self.uom_from_draft.trim(), v, self.uom_to_draft.trim())),
                            Err(e) => test_res = (false, e.to_string()),
                        }
                    }
                    if !test_res.1.is_empty() {
                        status_badge(ui, &pal, &test_res.1, if test_res.0 { UiTone::Success } else { UiTone::Danger });
                    }
                });
                ui.ctx().data_mut(|d| {
                    d.insert_temp(uom_test_qty_k, test_qty);
                    d.insert_temp(uom_test_res_k, test_res);
                });
            }
        }
    }

    pub fn draw_activity_inbox(&mut self, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("Unified Activity Inbox").size(pal.heading_font_size).strong());
        ui.separator();

        egui::Frame::group(ui.style()).fill(pal.card).inner_margin(pal.card_margin).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label("Summary:");
                ui.add(egui::TextEdit::singleline(&mut self.chatter_activity_draft).desired_width(240.0).hint_text("Follow up on payment..."));
                if primary_button(ui, &pal, "+ Schedule To-Do").clicked() {
                    let s = if self.chatter_activity_draft.trim().is_empty() {
                        "Follow-up To-Do".to_string()
                    } else {
                        self.chatter_activity_draft.trim().to_string()
                    };
                    self.chatter_activity_draft.clear();
                    self.apply_chatter_actions("Company", "inbox", None, Some(s), None);
                }
            });
        });
        ui.add_space(8.0);

        let comp = self.active_company().clone();
        if comp.scheduled_activities.is_empty() {
            empty_state_card(ui, &pal, "Inbox Clear", "No scheduled calls, emails, or to-dos pending.", "");
            return;
        }
        let mut mark_done: Option<String> = None;
        for act in &comp.scheduled_activities {
            egui::Frame::group(ui.style()).fill(pal.card).inner_margin(8.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    let tone = match act.state {
                        tcraft_core::ActivityState::Overdue => UiTone::Danger,
                        tcraft_core::ActivityState::Today => UiTone::Warning,
                        tcraft_core::ActivityState::Done => UiTone::Success,
                        _ => UiTone::Primary,
                    };
                    status_badge(ui, &pal, act.state.label(), tone);
                    ui.label(RichText::new(&act.summary).strong());
                    ui.label(RichText::new(format!("({} · Due {})", act.entity_type, act.due_date)).small().color(pal.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if act.state != tcraft_core::ActivityState::Done && ui.small_button("✔ Mark Done").clicked() {
                            mark_done = Some(act.id.clone());
                        }
                    });
                });
            });
        }
        if let Some(id) = mark_done {
            self.apply_chatter_actions("Company", "inbox", None, None, Some(id));
        }
    }

    pub fn draw_sequences_and_cron(&mut self, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("Document Sequences & Cron Scheduler").size(pal.heading_font_size).strong());
        ui.separator();

        let comp = self.active_company().clone();
        ui.label(RichText::new("Document Sequences (ir.sequence)").strong().color(pal.primary));
        egui::Grid::new("seq_grid").striped(true).num_columns(5).spacing([14.0, 6.0]).show(ui, |ui| {
            ui.label(RichText::new("Code").strong());
            ui.label(RichText::new("Name").strong());
            ui.label(RichText::new("Format").strong());
            ui.label(RichText::new("Next #").strong());
            ui.label(RichText::new("Reset").strong());
            ui.end_row();
            for s in &comp.sequences {
                ui.label(&s.code);
                ui.label(&s.name);
                ui.label(format!("{}{:0width$}{}", s.prefix, s.next_number, s.suffix, width = s.padding as usize));
                ui.label(s.next_number.to_string());
                ui.label(s.reset_policy.label());
                ui.end_row();
            }
        });

        ui.add_space(12.0);
        ui.label(RichText::new("Scheduled Cron Jobs (ir.cron)").strong().color(pal.primary));
        let mut run_job_id: Option<String> = None;
        for job in &comp.cron_jobs {
            egui::Frame::group(ui.style()).fill(pal.card).inner_margin(8.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    status_badge(
                        ui,
                        &pal,
                        if job.enabled { "Enabled" } else { "Paused" },
                        if job.enabled { UiTone::Success } else { UiTone::Neutral },
                    );
                    ui.label(RichText::new(&job.name).strong());
                    ui.label(RichText::new(format!("[{}] · {}", job.cron_expr, job.last_status)).small().color(pal.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("▶ Run Now").clicked() {
                            run_job_id = Some(job.id.clone());
                        }
                    });
                });
            });
        }
        if let Some(jid) = run_job_id {
            let now = chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
            if let Some(j) = self.active_company_mut().cron_jobs.iter_mut().find(|x| x.id == jid) {
                j.last_run_at = Some(now);
                j.last_status = "OK".into();
            }
            self.persist();
            self.set_status("Cron job executed", false);
        }

        ui.add_space(12.0);
        let seq_date_k = egui::Id::new("core_seq_preview_date");
        let seq_prev_k = egui::Id::new("core_seq_preview_out");
        let totp_code_k = egui::Id::new("core_totp_code");
        let totp_res_k = egui::Id::new("core_totp_res");
        let mut seq_date = ui.ctx().data_mut(|d| d.get_temp::<String>(seq_date_k)).unwrap_or_else(|| "2026-04-01".into());
        let mut seq_prev = ui.ctx().data_mut(|d| d.get_temp::<String>(seq_prev_k)).unwrap_or_default();
        let mut totp_code = ui.ctx().data_mut(|d| d.get_temp::<String>(totp_code_k)).unwrap_or_default();
        let mut totp_res = ui.ctx().data_mut(|d| d.get_temp::<(bool, String)>(totp_res_k)).unwrap_or_default();

        egui::Frame::group(ui.style()).fill(pal.card).inner_margin(10.0).show(ui, |ui| {
            ui.label(RichText::new("Sequence Period Reset & TOTP MFA Tester").strong().color(pal.primary));
            ui.horizontal_wrapped(|ui| {
                ui.label("Doc Date:");
                ui.add(egui::TextEdit::singleline(&mut seq_date).desired_width(95.0));
                if ui.button("Preview Next # (FY Reset)").clicked() {
                    if let Some(mut s) = comp.sequences.first().cloned() {
                        let mut last_key = String::new();
                        let next_no = s.next_number_for_date(&seq_date, &mut last_key);
                        seq_prev = format!("Period {} -> {}", if last_key.is_empty() { "Never".into() } else { last_key }, next_no);
                    }
                }
                if !seq_prev.is_empty() {
                    status_badge(ui, &pal, &seq_prev, UiTone::Primary);
                }
            });
            ui.horizontal_wrapped(|ui| {
                let secret = b"TCRAFT_MFA_SECRET";
                let now_unix = chrono::Utc::now().timestamp().max(0) as u64;
                ui.label("TOTP 6-digit Code:");
                ui.add(egui::TextEdit::singleline(&mut totp_code).desired_width(80.0));
                if ui.button("Generate Current").clicked() {
                    totp_code = tcraft_core::generate_totp_code(secret, now_unix);
                }
                if ui.button("Verify (+/-1 Window)").clicked() {
                    let ok = tcraft_core::verify_totp_code(secret, &totp_code, now_unix, 1);
                    totp_res = (ok, if ok { "TOTP Valid".into() } else { "TOTP Invalid".into() });
                }
                if !totp_res.1.is_empty() {
                    status_badge(ui, &pal, &totp_res.1, if totp_res.0 { UiTone::Success } else { UiTone::Danger });
                }
            });
        });

        ui.add_space(6.0);
        ui.collapsing("ERP XML Summary & Trial Balance Validator", |ui| {
            let xml_k = egui::Id::new("erp_xml_buf");
            let mut xml_buf = ui.ctx().data_mut(|d| d.get_temp::<String>(xml_k)).unwrap_or_else(|| {
                "<ENVELOPE><GROUP NAME=\"Debtors\"/><LEDGER NAME=\"Acme\"/><VOUCHER VCHTYPE=\"Sales\"><AMOUNT>-100.00</AMOUNT><AMOUNT>100.00</AMOUNT></VOUCHER></ENVELOPE>".to_string()
            });
            ui.add(egui::TextEdit::multiline(&mut xml_buf).desired_rows(3).desired_width(f32::INFINITY));
            let sum = tcraft_acct_parity::parse_erp_xml_summary(&xml_buf);
            status_badge(
                ui,
                &pal,
                &format!(
                    "Groups: {} | Ledgers: {} | Stock: {} | Vouchers: {} | Dr ₹{} / Cr ₹{} ({})",
                    sum.groups_count,
                    sum.ledgers_count,
                    sum.stock_items_count,
                    sum.vouchers_count,
                    sum.total_debit,
                    sum.total_credit,
                    if sum.balanced { "Balanced" } else { "Unbalanced" }
                ),
                if sum.balanced { UiTone::Success } else { UiTone::Danger },
            );
            ui.ctx().data_mut(|d| d.insert_temp(xml_k, xml_buf));
        });

        ui.ctx().data_mut(|d| {
            d.insert_temp(seq_date_k, seq_date);
            d.insert_temp(seq_prev_k, seq_prev);
            d.insert_temp(totp_code_k, totp_code);
            d.insert_temp(totp_res_k, totp_res);
        });
    }

    pub fn draw_rbac_settings_tab(&mut self, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.label(RichText::new("Granular Model Permissions & Record Rules").strong().color(pal.primary));
        if self.active_company().model_permissions.is_empty() && ui.button("Initialize Default RBAC Matrix").clicked() {
            for role in UserRole::all() {
                for model in ["Voucher", "Ledger", "Partner", "StockItem", "Employee"] {
                    let is_admin = *role == UserRole::Admin;
                    let is_acct = *role == UserRole::Accountant;
                    self.active_company_mut().model_permissions.push(tcraft_core::ModelPermission {
                        id: format!("perm_{:?}_{}", role, model),
                        role: format!("{:?}", role),
                        model: model.into(),
                        can_read: true,
                        can_create: is_admin || is_acct,
                        can_write: is_admin || is_acct,
                        can_delete: is_admin,
                        can_post: is_admin || is_acct,
                    });
                }
            }
            self.persist();
        }
        let perms = &mut self.active_company_mut().model_permissions;
        let mut changed = false;
        egui::Grid::new("rbac_matrix_grid").striped(true).num_columns(7).spacing([10.0, 4.0]).show(ui, |ui| {
            for h in ["Role", "Model", "Read", "Create", "Write", "Delete", "Post"] {
                ui.label(RichText::new(h).strong());
            }
            ui.end_row();
            for p in perms.iter_mut() {
                ui.label(&p.role);
                ui.label(&p.model);
                changed |= ui.checkbox(&mut p.can_read, "").changed();
                changed |= ui.checkbox(&mut p.can_create, "").changed();
                changed |= ui.checkbox(&mut p.can_write, "").changed();
                changed |= ui.checkbox(&mut p.can_delete, "").changed();
                changed |= ui.checkbox(&mut p.can_post, "").changed();
                ui.end_row();
            }
        });
        if changed {
            self.persist();
        }

        ui.add_space(10.0);
        ui.separator();
        ui.label(RichText::new("User MFA Enrollment & Password Reset Tokens").strong());
        let reset_tok_k = egui::Id::new("rbac_reset_tok");
        let new_pwd_k = egui::Id::new("rbac_new_pwd");
        let auth_msg_k = egui::Id::new("rbac_auth_msg");
        let mut reset_tok = ui.ctx().data_mut(|d| d.get_temp::<String>(reset_tok_k)).unwrap_or_default();
        let mut new_pwd = ui.ctx().data_mut(|d| d.get_temp::<String>(new_pwd_k)).unwrap_or_default();
        let mut auth_msg = ui.ctx().data_mut(|d| d.get_temp::<String>(auth_msg_k)).unwrap_or_default();

        if let Some(u) = self.ws.auth_users.first_mut() {
            let now_unix = chrono::Utc::now().timestamp();
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("User: {} (MFA: {})", u.username, if u.mfa_enabled { "Enabled" } else { "Off" }));
                if ui.button("Enable MFA & Generate Recovery Codes").clicked() {
                    let (secret, codes) = crate::auth::enable_user_mfa(u);
                    auth_msg = format!("MFA enabled. Secret: {}... | Recovery: {}", &secret[..8], codes.join(", "));
                    changed = true;
                }
                if ui.button("Issue 15m Reset Token").clicked() {
                    reset_tok = crate::auth::issue_password_reset_token(u, now_unix);
                    auth_msg = format!("Issued reset token (valid 15m): {}", reset_tok);
                    changed = true;
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Token:");
                ui.add(egui::TextEdit::singleline(&mut reset_tok).desired_width(180.0));
                ui.label("New Password:");
                ui.add(egui::TextEdit::singleline(&mut new_pwd).password(true).desired_width(140.0));
                if ui.button("Apply Reset").clicked() {
                    match crate::auth::reset_password_with_token(u, &reset_tok, &new_pwd, now_unix) {
                        Ok(()) => {
                            auth_msg = "Password updated using reset token.".into();
                            reset_tok.clear();
                            new_pwd.clear();
                            changed = true;
                        }
                        Err(e) => auth_msg = format!("Reset failed: {}", e),
                    }
                }
            });
            if !auth_msg.is_empty() {
                status_badge(ui, &pal, &auth_msg, UiTone::Primary);
            }
        }
        if changed {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(reset_tok_k, reset_tok);
            d.insert_temp(new_pwd_k, new_pwd);
            d.insert_temp(auth_msg_k, auth_msg);
        });
    }

    pub fn draw_erp_settings_screen(&mut self, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let tab_key = egui::Id::new("erp_settings_active_tab");
        let mut active_tab = ui
            .ctx()
            .data_mut(|d| d.get_temp::<usize>(tab_key))
            .unwrap_or(0usize);

        let smtp_ready = self.active_company().smtp_config.is_ready();
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("ERP Settings").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if ui
                .selectable_label(active_tab == 0, RichText::new("📧 Email & SMTP Setup").strong())
                .clicked()
            {
                active_tab = 0;
            }
            if ui
                .selectable_label(
                    active_tab == 1,
                    RichText::new("🛡 RBAC, MFA & Record Rules").strong(),
                )
                .clicked()
            {
                active_tab = 1;
            }
            ui.add_space(8.0);
            if smtp_ready {
                status_badge(ui, &pal, "SMTP Ready", UiTone::Success);
            } else {
                status_badge(ui, &pal, "SMTP Not Configured", UiTone::Warning);
            }
        });
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(6.0);

        match active_tab {
            0 => self.draw_smtp_settings_tab(ui),
            _ => self.draw_rbac_settings_tab(ui),
        }

        ui.ctx().data_mut(|d| d.insert_temp(tab_key, active_tab));
    }

    pub fn draw_smtp_settings_tab(&mut self, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let show_pwd_k = egui::Id::new("smtp_show_pwd");
        let msg_k = egui::Id::new("smtp_status_msg");
        let msg_tone_k = egui::Id::new("smtp_status_tone_ok");

        let mut show_pwd = ui.ctx().data_mut(|d| d.get_temp::<bool>(show_pwd_k)).unwrap_or(false);
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_k)).unwrap_or_default();
        let mut msg_ok = ui.ctx().data_mut(|d| d.get_temp::<bool>(msg_tone_k)).unwrap_or(true);
        let mut dirty = false;

        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Outgoing Email (SMTP) Configuration")
                    .strong()
                    .color(pal.primary),
            );
            ui.add_space(10.0);
            let enabled_changed = ui
                .checkbox(&mut self.active_company_mut().smtp_config.enabled, "Enable SMTP Sending")
                .changed();
            if enabled_changed {
                dirty = true;
            }
        });
        ui.label(
            RichText::new(
                "Configure your outgoing mail server once per company to power Marketing Email Campaigns, invoices, and notifications.",
            )
            .small()
            .color(pal.muted),
        );
        ui.add_space(8.0);

        // One-Click Provider Presets
        ui.group(|ui| {
            ui.label(RichText::new("Quick Provider Presets").strong());
            ui.add_space(4.0);
            let cur_preset = self.active_company().smtp_config.preset;
            ui.horizontal_wrapped(|ui| {
                for preset in tcraft_marketing::SmtpProviderPreset::all() {
                    let selected = cur_preset == *preset;
                    if ui.selectable_label(selected, preset.label()).clicked() {
                        self.active_company_mut().smtp_config.apply_preset(*preset);
                        msg = format!(
                            "Applied {} preset ({}:{}).",
                            preset.label(),
                            self.active_company().smtp_config.host,
                            self.active_company().smtp_config.port
                        );
                        msg_ok = true;
                        dirty = true;
                    }
                }
            });
            ui.add_space(4.0);
            let tip = self.active_company().smtp_config.preset.setup_tip();
            ui.label(RichText::new(format!("ℹ {}", tip)).small().color(pal.muted));
        });

        ui.add_space(8.0);

        // Server & Auth Form
        ui.columns(2, |cols| {
            cols[0].group(|ui| {
                ui.label(RichText::new("Server & Security").strong());
                ui.add_space(4.0);
                let cfg = &mut self.active_company_mut().smtp_config;
                egui::Grid::new("smtp_server_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("SMTP Host:");
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut cfg.host)
                                    .hint_text("smtp.gmail.com")
                                    .desired_width(220.0),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        ui.end_row();

                        ui.label("Port:");
                        let mut port_val = cfg.port as i32;
                        if ui
                            .add(egui::DragValue::new(&mut port_val).range(1..=65535))
                            .changed()
                        {
                            cfg.port = port_val.clamp(1, 65535) as u16;
                            dirty = true;
                        }
                        ui.end_row();

                        ui.label("Encryption:");
                        egui::ComboBox::from_id_salt("smtp_security_combo")
                            .selected_text(cfg.security.label())
                            .width(180.0)
                            .show_ui(ui, |ui| {
                                for sec in tcraft_marketing::SmtpSecurity::all() {
                                    if ui
                                        .selectable_value(&mut cfg.security, *sec, sec.label())
                                        .changed()
                                    {
                                        dirty = true;
                                    }
                                }
                            });
                        ui.end_row();

                        ui.label("Daily Limit:");
                        let mut limit_val = cfg.daily_limit as i32;
                        if ui
                            .add(egui::DragValue::new(&mut limit_val).range(1..=100_000).suffix(" emails"))
                            .changed()
                        {
                            cfg.daily_limit = limit_val.max(1) as u32;
                            dirty = true;
                        }
                        ui.end_row();

                        ui.label("Timeout (sec):");
                        let mut to_val = cfg.timeout_secs as i32;
                        if ui
                            .add(egui::DragValue::new(&mut to_val).range(2..=30).suffix(" s"))
                            .changed()
                        {
                            cfg.timeout_secs = to_val.clamp(2, 30) as u64;
                            dirty = true;
                        }
                        ui.end_row();
                    });
            });

            cols[1].group(|ui| {
                ui.label(RichText::new("Authentication & Sender Identity").strong());
                ui.add_space(4.0);
                let cfg = &mut self.active_company_mut().smtp_config;
                egui::Grid::new("smtp_auth_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("Username / Email:");
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut cfg.username)
                                    .hint_text("you@gmail.com")
                                    .desired_width(220.0),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        ui.end_row();

                        ui.label("Password / App Key:");
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut cfg.password)
                                        .password(!show_pwd)
                                        .hint_text("16-char app password")
                                        .desired_width(175.0),
                                )
                                .changed()
                            {
                                dirty = true;
                            }
                            if ui.small_button(if show_pwd { "Hide" } else { "Show" }).clicked() {
                                show_pwd = !show_pwd;
                            }
                        });
                        ui.end_row();

                        ui.label("From Name:");
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut cfg.from_name)
                                    .hint_text("Company Sales Team")
                                    .desired_width(220.0),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        ui.end_row();

                        ui.label("From Email:");
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut cfg.from_email)
                                    .hint_text("sales@yourcompany.com")
                                    .desired_width(220.0),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        ui.end_row();

                        ui.label("Reply-To:");
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut cfg.reply_to)
                                    .hint_text("support@yourcompany.com")
                                    .desired_width(220.0),
                            )
                            .changed()
                        {
                            dirty = true;
                        }
                        ui.end_row();
                    });
            });
        });

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            if primary_button(ui, &pal, "Save SMTP Settings").clicked() {
                match tcraft_marketing::validate_smtp_config(&self.active_company().smtp_config) {
                    Ok(()) => {
                        dirty = true;
                        msg = "SMTP settings saved.".to_string();
                        msg_ok = true;
                    }
                    Err(e) => {
                        msg = format!("Validation issue: {}", e);
                        msg_ok = false;
                    }
                }
            }
            if ui.button("Validate Config").clicked() {
                match tcraft_marketing::validate_smtp_config(&self.active_company().smtp_config) {
                    Ok(()) => {
                        msg = "SMTP configuration looks valid.".to_string();
                        msg_ok = true;
                    }
                    Err(e) => {
                        msg = e;
                        msg_ok = false;
                    }
                }
            }
            if ui.button("Test Login (TLS + Auth)").clicked() {
                let snapshot = self.active_company().smtp_config.clone();
                let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
                match tcraft_marketing::test_smtp_auth(&snapshot) {
                    Ok(ok_msg) => {
                        self.active_company_mut().smtp_config.last_test_status = ok_msg.clone();
                        self.active_company_mut().smtp_config.last_tested_at = Some(now);
                        msg = ok_msg;
                        msg_ok = true;
                    }
                    Err(err_msg) => {
                        self.active_company_mut().smtp_config.last_test_status = err_msg.clone();
                        self.active_company_mut().smtp_config.last_tested_at = Some(now);
                        msg = err_msg;
                        msg_ok = false;
                    }
                }
                dirty = true;
            }
            if ui.button("Test Connection (TCP/EHLO)").clicked() {
                let snapshot = self.active_company().smtp_config.clone();
                let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
                match tcraft_marketing::test_smtp_handshake(&snapshot) {
                    Ok(ok_msg) => {
                        self.active_company_mut().smtp_config.last_test_status = ok_msg.clone();
                        self.active_company_mut().smtp_config.last_tested_at = Some(now);
                        msg = ok_msg;
                        msg_ok = true;
                    }
                    Err(err_msg) => {
                        self.active_company_mut().smtp_config.last_test_status = err_msg.clone();
                        self.active_company_mut().smtp_config.last_tested_at = Some(now);
                        msg = err_msg;
                        msg_ok = false;
                    }
                }
                dirty = true;
            }
            if ui.button("Clear Credentials").clicked() {
                let cfg = &mut self.active_company_mut().smtp_config;
                cfg.username.clear();
                cfg.password.clear();
                cfg.enabled = false;
                cfg.last_test_status.clear();
                cfg.last_tested_at = None;
                msg = "Cleared SMTP credentials and disabled sending.".to_string();
                msg_ok = true;
                dirty = true;
            }
        });

        if !msg.is_empty() {
            ui.add_space(6.0);
            status_badge(
                ui,
                &pal,
                &msg,
                if msg_ok { UiTone::Success } else { UiTone::Danger },
            );
        }
        if let Some(ts) = self.active_company().smtp_config.last_tested_at.clone() {
            let st = self.active_company().smtp_config.last_test_status.clone();
            if !st.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("Last test ({}): {}", ts, st))
                        .small()
                        .color(pal.muted),
                );
            }
        }

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(show_pwd_k, show_pwd);
            d.insert_temp(msg_k, msg);
            d.insert_temp(msg_tone_k, msg_ok);
        });
    }
}
