use super::*;

impl TCraftApp {
    pub(super) fn draw_masters(&mut self, ui: &mut Ui) {
        ui.heading("Masters Management (Chart of Accounts, Inventory & Statutory)");
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.master_tab, 0, "Ledgers");
            ui.selectable_value(&mut self.master_tab, 1, "Stock Items (HSN/GST)");
            ui.selectable_value(&mut self.master_tab, 2, "Groups & Cost Centres");
            ui.selectable_value(&mut self.master_tab, 3, "Employees (Payroll)");
        });
        ui.separator();

        let comp = self.active_company().clone();
        match self.master_tab {
            0 => {
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(8.0).show(ui, |ui| {
                    ui.label(RichText::new("Create New Ledger").strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Name:");
                        let r_ln = ui.add(egui::TextEdit::singleline(&mut self.new_ledger_name).desired_width(220.0));
                        if self.tab_first_input_focus_pending {
                            r_ln.request_focus();
                            self.tab_first_input_focus_pending = false;
                        }
                        ui.label("Under Group:");
                        egui::ComboBox::from_id_salt("ml_grp")
                            .selected_text(&self.new_ledger_group)
                            .show_ui(ui, |ui| {
                                for g in &comp.groups {
                                    if ui.selectable_label(self.new_ledger_group == g.name, &g.name).clicked() {
                                        self.new_ledger_group = g.name.clone();
                                    }
                                }
                            });
                        ui.label("GSTIN:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_ledger_gstin).desired_width(185.0));
                        ui.label("State:");
                        egui::ComboBox::from_id_salt("ml_st")
                            .selected_text(format!(
                                "{}-{}",
                                INDIAN_STATES[self.new_ledger_state_idx].0,
                                INDIAN_STATES[self.new_ledger_state_idx].1
                            ))
                            .show_ui(ui, |ui| {
                                for (i, (c, n)) in INDIAN_STATES.iter().enumerate() {
                                    if ui.selectable_label(self.new_ledger_state_idx == i, format!("{}-{}", c, n)).clicked() {
                                        self.new_ledger_state_idx = i;
                                    }
                                }
                            });
                        ui.label("Op. Bal:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_ledger_opening).desired_width(110.0));
                        if ui.button(self.new_ledger_drcr.label()).clicked() {
                            self.new_ledger_drcr = match self.new_ledger_drcr {
                                DrCr::Dr => DrCr::Cr,
                                DrCr::Cr => DrCr::Dr,
                            };
                        }
                        ui.checkbox(&mut self.new_ledger_billwise, "Bill-by-Bill");
                        if ui.button("+ Create Ledger").clicked() {
                            if let Err(e) = validate_gstin(&self.new_ledger_gstin) {
                                self.set_status(e, true);
                            } else if !self.new_ledger_name.trim().is_empty() {
                                let (sc, sn) = INDIAN_STATES[self.new_ledger_state_idx];
                                let op: f64 = self.new_ledger_opening.trim().parse().unwrap_or(0.0);
                                let l = Ledger {
                                    id: format!("l_{}", chrono::Utc::now().timestamp_millis()),
                                    name: self.new_ledger_name.trim().into(),
                                    group: self.new_ledger_group.clone(),
                                    opening_balance: dec(op),
                                    opening_drcr: self.new_ledger_drcr,
                                    gstin: self.new_ledger_gstin.trim().to_uppercase(),
                                    state: sn.into(),
                                    state_code: sc.into(),
                                    pan: String::new(),
                                    address: self.new_ledger_addr.clone(),
                                    phone: String::new(),
                                    email: String::new(),
                                    credit_limit: Decimal::ZERO,
                                    gst_rate: Decimal::ZERO,
                                    is_bank_ledger: self.new_ledger_group == "Bank Accounts",
                                    maintain_bill_by_bill: self.new_ledger_billwise,
                                    default_credit_days: if self.new_ledger_billwise { 30 } else { 0 },
                                };
                                self.active_company_mut().ledgers.push(l);
                                self.persist();
                                self.new_ledger_name.clear();
                                self.new_ledger_gstin.clear();
                                self.set_status("Ledger created", false);
                            }
                        }
                    });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("📤 Export Ledgers to TCraft XML").clicked() {
                        let xml = export_ledgers_to_xml(&comp);
                        let p = PathBuf::from(&self.export_dir).join("TCraft_Ledgers.xml");
                        match std::fs::write(&p, xml) {
                            Ok(()) => self.set_status(format!("Exported TCraft XML to {}", p.display()), false),
                            Err(e) => self.set_status(e.to_string(), true),
                        }
                    }
                    if ui.button("📥 Import Ledgers from TCraft XML...").clicked() {
                        if let Some(file) = rfd::FileDialog::new().add_filter("XML", &["xml"]).pick_file() {
                            match std::fs::read_to_string(&file) {
                                Ok(xml) => match import_ledgers_from_xml(self.active_company_mut(), &xml) {
                                    Ok(cnt) => {
                                        self.persist();
                                        self.set_status(format!("Imported {} ledgers from TCraft XML", cnt), false);
                                    }
                                    Err(e) => self.set_status(e, true),
                                },
                                Err(e) => self.set_status(e.to_string(), true),
                            }
                        }
                    }
                });
                ui.add_space(6.0);
                let mut open_stmt_id: Option<String> = None;
                egui::Grid::new("ledgers_tbl").striped(true).num_columns(6).spacing([14.0, 5.0]).show(ui, |ui| {
                    ui.label(RichText::new("Ledger Name").strong());
                    ui.label(RichText::new("Group").strong());
                    ui.label(RichText::new("GSTIN").strong());
                    ui.label(RichText::new("State").strong());
                    ui.label(RichText::new("Closing Balance").strong());
                    ui.label(RichText::new("Action").strong());
                    ui.end_row();
                    for l in &comp.ledgers {
                        let (bal, dc) = ledger_closing_balance(&comp, l);
                        ui.label(&l.name);
                        ui.label(&l.group);
                        ui.label(if l.gstin.is_empty() { "-" } else { &l.gstin });
                        ui.label(format!("{} ({})", l.state, l.state_code));
                        ui.label(format!("₹ {:.2} {}", bal, dc.label()));
                        if ui.small_button("📑 Statement").clicked() {
                            open_stmt_id = Some(l.id.clone());
                        }
                        ui.end_row();
                    }
                });
                if let Some(lid) = open_stmt_id {
                    self.stmt_ledger_id = lid;
                    self.navigate(Screen::LedgerStatement);
                }
            }
            1 => {
                let card_bg = self.ws.theme.card_c32();
                let primary_col = self.ws.theme.primary_c32();
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(8.0).show(ui, |ui| {
                    ui.label(RichText::new("Create New Stock Item").strong().color(primary_col));
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Name:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_name).desired_width(190.0));
                        ui.label("Barcode / SKU:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_barcode).desired_width(155.0).hint_text("e.g. 8901719134845"));
                        let lookup_busy = self.off_barcode_rx.is_some();
                        if ui
                            .add_enabled(
                                !lookup_busy,
                                egui::Button::new(if lookup_busy {
                                    "⏳ Looking up..."
                                } else {
                                    "🔍 Barcode Lookup (OFF)"
                                })
                                .small(),
                            )
                            .clicked()
                        {
                            let query = if !self.new_item_barcode.trim().is_empty() {
                                self.new_item_barcode.clone()
                            } else {
                                self.new_item_name.clone()
                            };
                            self.start_off_barcode_lookup(&query, OffBarcodeTarget::NewStockItem);
                        }
                        ui.label("HSN/SAC:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_hsn).desired_width(110.0));
                        if ui.small_button("🔍 HSN/SAC Lookup").clicked() {
                            self.hsn_lookup_for_edit = false;
                            self.hsn_lookup_query.clear();
                            self.show_hsn_lookup = true;
                            self.hsn_lookup_focus_pending = true;
                        }
                        ui.label("GST %:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_gst).desired_width(70.0));
                        ui.label("Selling Rate:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_rate).desired_width(105.0));
                        ui.label("Op. Qty:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_item_qty).desired_width(80.0));
                        if ui.button("+ Create Stock Item").clicked() && !self.new_item_name.trim().is_empty() {
                            let gst: f64 = self.new_item_gst.parse().unwrap_or(18.0);
                            let rate: f64 = self.new_item_rate.parse().unwrap_or(0.0);
                            let qty: f64 = self.new_item_qty.parse().unwrap_or(0.0);
                            let item = StockItem {
                                id: format!("item_{}", chrono::Utc::now().timestamp_millis()),
                                name: self.new_item_name.trim().into(),
                                group: "Electronics".into(),
                                category: "Standard".into(),
                                unit: self.new_item_unit.clone(),
                                godown: self.new_item_godown.clone(),
                                hsn_sac: self.new_item_hsn.trim().into(),
                                taxability: Taxability::Taxable,
                                gst_rate: dec(gst),
                                cess_rate: Decimal::ZERO,
                                opening_qty: dec(qty),
                                opening_rate: dec(rate * 0.8),
                                standard_selling_price: dec(rate),
                                is_service: false,
                                barcode: self.new_item_barcode.trim().into(),
                            };
                            self.active_company_mut().stock_items.push(item);
                            self.persist();
                            self.new_item_name.clear();
                            self.new_item_barcode.clear();
                            self.set_status("Stock Item created", false);
                        }
                    });
                });

                if let Some(eid) = self.editing_item_id.clone() {
                    ui.add_space(6.0);
                    egui::Frame::group(ui.style()).fill(card_bg).inner_margin(8.0).show(ui, |ui| {
                        ui.label(RichText::new("Update Stock Item (HSN/SAC & Barcode)").strong().color(primary_col));
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Name:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_name).desired_width(190.0));
                            ui.label("Barcode:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_barcode).desired_width(155.0));
                            let lookup_busy = self.off_barcode_rx.is_some();
                            if ui
                                .add_enabled(!lookup_busy, egui::Button::new("🔍 Barcode Lookup (OFF)").small())
                                .clicked()
                            {
                                let query = if !self.edit_item_barcode.trim().is_empty() {
                                    self.edit_item_barcode.clone()
                                } else {
                                    self.edit_item_name.clone()
                                };
                                self.start_off_barcode_lookup(&query, OffBarcodeTarget::EditStockItem);
                            }
                            ui.label("HSN/SAC:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_hsn).desired_width(110.0));
                            if ui.small_button("🔍 HSN/SAC Lookup").clicked() {
                                self.hsn_lookup_for_edit = true;
                                self.hsn_lookup_query.clear();
                                self.show_hsn_lookup = true;
                                self.hsn_lookup_focus_pending = true;
                            }
                            ui.label("GST %:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_gst).desired_width(70.0));
                            ui.label("Unit:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_unit).desired_width(75.0));
                            ui.label("Rate:");
                            ui.add(egui::TextEdit::singleline(&mut self.edit_item_rate).desired_width(105.0));
                            ui.checkbox(&mut self.edit_item_is_service, "Service (SAC)");
                            if ui.button("✔ Save Changes").clicked() {
                                let gst: f64 = self.edit_item_gst.parse().unwrap_or(18.0);
                                let rate: f64 = self.edit_item_rate.parse().unwrap_or(0.0);
                                let new_name = self.edit_item_name.trim().to_string();
                                let new_hsn = self.edit_item_hsn.trim().to_string();
                                let new_unit = self.edit_item_unit.trim().to_string();
                                let new_bc = self.edit_item_barcode.trim().to_string();
                                let is_svc = self.edit_item_is_service;
                                if let Some(it) = self
                                    .active_company_mut()
                                    .stock_items
                                    .iter_mut()
                                    .find(|x| x.id == eid)
                                {
                                    if !new_name.is_empty() {
                                        it.name = new_name;
                                    }
                                    it.hsn_sac = new_hsn;
                                    it.gst_rate = dec(gst);
                                    if !new_unit.is_empty() {
                                        it.unit = new_unit;
                                    }
                                    it.standard_selling_price = dec(rate);
                                    it.barcode = new_bc;
                                    it.is_service = is_svc;
                                }
                                self.editing_item_id = None;
                                self.persist();
                                self.set_status("Stock Item updated", false);
                            }
                            if ui.button("Cancel").clicked() {
                                self.editing_item_id = None;
                            }
                        });
                    });
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let syncing = self.off_sync_rx.is_some();
                    if ui
                        .add_enabled(
                            !syncing,
                            egui::Button::new(if syncing {
                                "⏳ Syncing Popular Indian Groceries..."
                            } else {
                                "🌐 Sync Popular Indian Groceries (Open Food Facts)"
                            }),
                        )
                        .clicked()
                    {
                        self.start_off_indian_sync();
                    }
                    ui.label(
                        RichText::new(format!("({} stock items in catalog)", comp.stock_items.len()))
                            .small()
                            .weak(),
                    );
                });
                ui.add_space(6.0);
                let mut start_edit: Option<StockItem> = None;
                egui::Grid::new("items_tbl").striped(true).num_columns(8).spacing([12.0, 5.0]).show(ui, |ui| {
                    ui.label(RichText::new("Item Name").strong());
                    ui.label(RichText::new("Barcode / SKU").strong());
                    ui.label(RichText::new("HSN/SAC").strong());
                    ui.label(RichText::new("GST %").strong());
                    ui.label(RichText::new("Unit").strong());
                    ui.label(RichText::new("Godown").strong());
                    ui.label(RichText::new("Selling Price").strong());
                    ui.label(RichText::new("Action").strong());
                    ui.end_row();
                    for it in &comp.stock_items {
                        ui.label(&it.name);
                        ui.label(if it.barcode.is_empty() { "-" } else { &it.barcode });
                        ui.label(&it.hsn_sac);
                        ui.label(format!("{:.0}%", it.gst_rate));
                        ui.label(&it.unit);
                        ui.label(&it.godown);
                        ui.label(format!("₹ {:.2}", it.standard_selling_price));
                        if ui.small_button("✏ Edit").clicked() {
                            start_edit = Some(it.clone());
                        }
                        ui.end_row();
                    }
                });
                if let Some(it) = start_edit {
                    self.editing_item_id = Some(it.id);
                    self.edit_item_name = it.name;
                    self.edit_item_hsn = it.hsn_sac;
                    self.edit_item_gst = format!("{:.0}", it.gst_rate);
                    self.edit_item_rate = format!("{:.2}", it.standard_selling_price);
                    self.edit_item_unit = it.unit;
                    self.edit_item_barcode = it.barcode;
                    self.edit_item_is_service = it.is_service;
                }
            }
            2 => {
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(8.0).show(ui, |ui| {
                    ui.label(RichText::new("Create Custom Account Group").strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Group Name:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_group_name).desired_width(200.0));
                        ui.label("Under Parent:");
                        egui::ComboBox::from_id_salt("ng_parent")
                            .selected_text(&self.new_group_parent)
                            .show_ui(ui, |ui| {
                                for g in &comp.groups {
                                    if ui.selectable_label(self.new_group_parent == g.name, &g.name).clicked() {
                                        self.new_group_parent = g.name.clone();
                                    }
                                }
                            });
                        if ui.button("+ Create Group").clicked() && !self.new_group_name.trim().is_empty() {
                            let name = self.new_group_name.trim().to_string();
                            let exists = comp.groups.iter().any(|g| g.name.eq_ignore_ascii_case(&name));
                            if exists {
                                self.set_status("Account Group already exists", true);
                            } else {
                                let parent_info = comp.groups.iter().find(|g| g.name == self.new_group_parent);
                                let nature = parent_info.map(|p| p.nature).unwrap_or(GroupNature::Expenses);
                                let is_gp = parent_info.map(|p| p.is_gross_profit).unwrap_or(false);
                                let parent_name = self.new_group_parent.clone();
                                self.active_company_mut().groups.push(AccountGroup {
                                    name,
                                    parent: parent_name,
                                    nature,
                                    is_gross_profit: is_gp,
                                });
                                self.persist();
                                self.new_group_name.clear();
                                self.set_status("Custom Account Group created", false);
                            }
                        }
                    });
                    ui.separator();
                    ui.label(RichText::new("Create Unit of Measure (UOM)").strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Symbol:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_uom_symbol).desired_width(70.0));
                        ui.label("Formal Name:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_uom_formal).desired_width(120.0));
                        ui.label("UQC:");
                        ui.add(egui::TextEdit::singleline(&mut self.new_uom_uqc).desired_width(100.0));
                        if ui.button("+ Create Unit").clicked() && !self.new_uom_symbol.trim().is_empty() {
                            let sym = self.new_uom_symbol.trim().to_uppercase();
                            let formal = if self.new_uom_formal.trim().is_empty() { sym.clone() } else { self.new_uom_formal.trim().to_string() };
                            let uqc = if self.new_uom_uqc.trim().is_empty() { sym.clone() } else { self.new_uom_uqc.trim().to_uppercase() };
                            self.active_company_mut().units.push(UnitOfMeasure {
                                symbol: sym,
                                formal_name: formal,
                                uqc,
                                decimal_places: 2,
                            });
                            self.persist();
                            self.new_uom_symbol.clear();
                            self.new_uom_formal.clear();
                            self.new_uom_uqc.clear();
                            self.set_status("Unit of Measure created", false);
                        }
                    });
                });
                ui.add_space(6.0);
                ui.label(RichText::new(format!("{} Primary & Custom Account Groups", comp.groups.len())).strong());
                egui::Grid::new("grp_tbl").striped(true).num_columns(3).spacing([16.0, 4.0]).show(ui, |ui| {
                    ui.label(RichText::new("Group Name").strong());
                    ui.label(RichText::new("Parent").strong());
                    ui.label(RichText::new("Nature").strong());
                    ui.end_row();
                    for g in &comp.groups {
                        ui.label(&g.name);
                        ui.label(&g.parent);
                        ui.label(format!("{:?}", g.nature));
                        ui.end_row();
                    }
                });
            }
            8 => {
                self.draw_rbac_settings_tab(ui);
            }
            9 => {
                self.draw_sequences_and_cron(ui);
            }
            _ => {
                self.draw_payroll_inner(ui);
            }
        }
    }

}
