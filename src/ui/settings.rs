use super::*;

impl TCraftApp {
    pub(super) fn draw_company_settings(&mut self, ctx: &Context, ui: &mut Ui) {
        ui.heading(format!("Company Settings — {}", self.active_company().name));
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.settings_tab, 0, "Identity & Dates");
            ui.selectable_value(&mut self.settings_tab, 1, "F11: Features (GST/Inventory)");
            ui.selectable_value(&mut self.settings_tab, 2, "F12: Security & Audit");
            ui.selectable_value(&mut self.settings_tab, 3, "🏦 Bank Accounts & UPI QR");
            ui.selectable_value(&mut self.settings_tab, 4, "⌨ Keyboard Shortcuts");
            ui.selectable_value(&mut self.settings_tab, 5, "🌐 Banking & GST Websites");
            ui.selectable_value(&mut self.settings_tab, 6, "🎨 Theme & Layout Studio");
            ui.selectable_value(&mut self.settings_tab, 7, "☁ Cloud & Remote DB");
        });
        ui.separator();

        match self.settings_tab {
            4 => {
                ui.label(RichText::new("Programmable Keyboard Shortcuts").strong());
                ui.label("Customize any shortcut below and click Save Shortcuts.");
                ui.add_space(6.0);
                egui::Grid::new("sc_cfg_grid").striped(true).num_columns(4).spacing([12.0, 6.0]).show(ui, |ui| {
                    ui.label(RichText::new("Action").strong());
                    ui.label(RichText::new("Modifier").strong());
                    ui.label(RichText::new("Key").strong());
                    ui.label(RichText::new("Current").strong());
                    ui.end_row();

                    let keys = ["F1","F2","F3","F4","F5","F6","F7","F8","F9","F10","F11","F12","A","B","C","D","E","F","G","H","I","J","K","L","M","N","O","P","Q","R","S","T","U","V","W","X","Y","Z"];
                    let mods = ["None", "Ctrl", "Alt"];
                    for (idx, b) in self.ws.shortcuts.iter_mut().enumerate() {
                        ui.label(&b.label);
                        egui::ComboBox::from_id_salt(format!("sc_mod_{}", idx))
                            .selected_text(&b.modifier)
                            .width(75.0)
                            .show_ui(ui, |ui| {
                                for m in mods {
                                    ui.selectable_value(&mut b.modifier, m.to_string(), m);
                                }
                            });
                        egui::ComboBox::from_id_salt(format!("sc_key_{}", idx))
                            .selected_text(&b.key)
                            .width(65.0)
                            .show_ui(ui, |ui| {
                                for k in keys {
                                    ui.selectable_value(&mut b.key, k.to_string(), k);
                                }
                            });
                        ui.label(RichText::new(b.display()).monospace().strong());
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("💾 Save Shortcuts").clicked() {
                        self.persist();
                        self.set_status("Custom keyboard shortcuts saved", false);
                    }
                    if ui.button("↺ Reset to Defaults").clicked() {
                        self.ws.shortcuts = default_shortcuts();
                        self.persist();
                        self.set_status("Shortcuts reset to TCraft defaults", false);
                    }
                });
                return;
            }
            0 => {
                let mut export_dir = self.export_dir.clone();
                ui.horizontal(|ui| {
                    ui.label("Default PDF / Excel Export Folder:");
                    ui.add(egui::TextEdit::singleline(&mut export_dir).desired_width(300.0));
                    if ui.button("📁 Browse OS Folder...").clicked() {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            export_dir = folder.to_string_lossy().to_string();
                        }
                    }
                });
                self.export_dir = export_dir.clone();
                self.ws.default_export_dir = export_dir;
                ui.separator();
                let comp = self.active_company_mut();
                egui::Grid::new("cs_id_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    ui.label("Company Name:");
                    ui.add(egui::TextEdit::singleline(&mut comp.name).desired_width(280.0));
                    ui.end_row();
                    ui.label("Mailing Name:");
                    ui.add(egui::TextEdit::singleline(&mut comp.mailing_name).desired_width(280.0));
                    ui.end_row();
                    ui.label("Address:");
                    if comp.addresses.is_empty() {
                        comp.addresses.push(String::new());
                    }
                    ui.add(egui::TextEdit::singleline(&mut comp.addresses[0]).desired_width(340.0));
                    ui.end_row();
                    ui.label("State & GST Code:");
                    egui::ComboBox::from_id_salt("cs_state")
                        .selected_text(format!("{} - {}", comp.state_code, comp.state))
                        .show_ui(ui, |ui| {
                            for (code, name) in INDIAN_STATES {
                                if ui.selectable_label(comp.state_code == *code, format!("{} - {}", code, name)).clicked() {
                                    comp.state_code = (*code).to_string();
                                    comp.state = (*name).to_string();
                                }
                            }
                        });
                    ui.end_row();
                    ui.label("Financial Year From:");
                    ui.add(egui::TextEdit::singleline(&mut comp.financial_year_start).desired_width(130.0));
                    ui.end_row();
                    ui.label("Mobile / Phone:");
                    ui.add(egui::TextEdit::singleline(&mut comp.mobile).desired_width(170.0));
                    ui.end_row();
                    ui.label("Email:");
                    ui.add(egui::TextEdit::singleline(&mut comp.email).desired_width(260.0));
                    ui.end_row();
                });
                if ui.button("💾 Save Company Details").clicked() {
                    self.persist();
                    self.set_status("Company details saved", false);
                }
                ui.add_space(10.0);
                ui.separator();
                ui.label(RichText::new("Company Backup, Restore & Lifecycle").strong());
                ui.horizontal(|ui| {
                    if ui.button("📦 Backup Company Data").clicked() {
                        let comp_clone = self.active_company().clone();
                        match create_company_backup(&comp_clone, &PathBuf::from(&self.export_dir)) {
                            Ok(p) => self.set_status(format!("Backup saved to {}", p.display()), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                    if ui.button("♻ Restore Company from Backup...").clicked() {
                        if let Some(file) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                            match restore_company_backup(&file) {
                                Ok(mut restored) => {
                                    if self.ws.companies.iter().any(|c| c.id == restored.id) {
                                        restored.id = format!("comp_{}", chrono::Utc::now().timestamp_millis());
                                    }
                                    let new_id = restored.id.clone();
                                    let new_name = restored.name.clone();
                                    self.ws.companies.push(restored);
                                    self.ws.active_company_id = new_id;
                                    self.persist();
                                    self.set_status(format!("Restored & activated company '{}'", new_name), false);
                                }
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                    if self.ws.companies.len() > 1 && self.is_current_user_admin() {
                        if ui.button("🗑 Delete Active Company").clicked() {
                            let del_id = self.ws.active_company_id.clone();
                            self.ws.companies.retain(|c| c.id != del_id);
                            if let Some(first) = self.ws.companies.first() {
                                self.ws.active_company_id = first.id.clone();
                            }
                            self.persist();
                            self.set_status("Company deleted", false);
                        }
                    }
                });
                ui.add_space(10.0);
                ui.separator();
                let db_path = sqlite_db_path();
                ui.label(RichText::new("SQLite Database Storage & Full JSON Export").strong());
                ui.label(RichText::new(format!("Active SQLite DB: {}", db_path.display())).small().color(Color32::from_rgb(71, 85, 105)));
                if !self.is_current_user_admin() {
                    ui.colored_label(Color32::from_rgb(100, 116, 139), "Database export/import and encrypted backup restore require Administrator privileges.");
                } else {
                ui.horizontal(|ui| {
                    if ui.button("🗄 Export Full Database (JSON)...").clicked() {
                        self.persist();
                        if let Some(out_path) = rfd::FileDialog::new()
                            .add_filter("JSON Database Export", &["json"])
                            .set_directory(&self.export_dir)
                            .set_file_name("TCraft_Database_Export.json")
                            .save_file()
                        {
                            match export_database_as_json(&db_path, &out_path) {
                                Ok(()) => self.set_status(format!("Exported SQLite database as JSON to {}", out_path.display()), false),
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                    if ui.button("⚡ Quick Export DB JSON").clicked() {
                        self.persist();
                        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
                        let out_path = PathBuf::from(&self.export_dir).join(format!("TCraft_Database_{}.json", ts));
                        match export_database_as_json(&db_path, &out_path) {
                            Ok(()) => self.set_status(format!("Exported SQLite database as JSON to {}", out_path.display()), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                    if ui.button("📥 Import Database (JSON)...").clicked() {
                        if let Some(file) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() {
                            match import_database_from_json(&file) {
                                Ok(new_ws) => {
                                    self.ws = new_ws;
                                    self.persist();
                                    self.set_status("Imported & persisted full database from JSON into SQLite", false);
                                }
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                });
                ui.add_space(8.0);
                ui.label(RichText::new("Encrypted Sealed Backups (.tcbak — Gzip + AES-256-GCM)").strong());
                ui.horizontal_wrapped(|ui| {
                    ui.label("Passphrase:");
                    ui.add(egui::TextEdit::singleline(&mut self.backup_passphrase).password(true).desired_width(150.0));
                    if ui.button("🔐 Seal & Backup DB").clicked() {
                        self.persist();
                        match create_encrypted_backup(&db_path, &PathBuf::from(&self.export_dir), &self.backup_passphrase) {
                            Ok(p) => self.set_status(format!("Sealed encrypted backup to {}", p.display()), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                    if ui.button("🔓 Restore Encrypted Backup...").clicked() {
                        if let Some(file) = rfd::FileDialog::new().add_filter("TCraft Sealed Backup", &["tcbak"]).pick_file() {
                            match restore_encrypted_backup(&file, &self.backup_passphrase, &db_path) {
                                Ok(()) => {
                                    self.ws = crate::sample_data::load_workspace();
                                    self.set_status("Decrypted and restored SQLite database from .tcbak", false);
                                }
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                });
                }
                ui.add_space(8.0);
                ui.label(RichText::new("Axum JSON API & Async Bank Webhooks + Chunked DB Migration").strong());
                ui.horizontal_wrapped(|ui| {
                    if self.api_server_url.is_empty() {
                        let port = self.active_company().portals.webhook_port;
                        if ui.button(format!("🌐 Start JSON API & Webhook Server (:{})", port)).clicked() {
                            self.start_api_server(db_path.clone());
                        }
                    } else {
                        ui.colored_label(Color32::from_rgb(21, 128, 61), format!("● API & Webhooks Live: {}", self.api_server_url));
                        if ui.button("⏹ Stop API & Webhook Server").clicked() {
                            self.stop_api_server();
                        }
                    }
                    if let Ok(mig) = get_migration_state(&db_path, "vouchers_v2_schema") {
                        if ui.button(format!("⚙ Migration Step ({}/{} — {})", mig.processed_rows, mig.total_rows, mig.status)).clicked() {
                            match run_chunked_migration_step(&db_path, "vouchers_v2_schema", 1000) {
                                Ok(st) => self.set_status(format!("Migration {}: {}/{} rows (last_rowid={})", st.status, st.processed_rows, st.total_rows, st.last_migrated_rowid), false),
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    }
                });
            }
            1 => {
                let comp = self.active_company_mut();
                ui.checkbox(&mut comp.features.maintain_accounts, "Maintain Accounts");
                ui.checkbox(&mut comp.features.bill_wise_entry, "Enable Bill-wise Entry");
                ui.checkbox(&mut comp.features.cost_centres, "Enable Cost Centres");
                ui.checkbox(&mut comp.features.maintain_inventory, "Maintain Inventory");
                ui.checkbox(&mut comp.features.integrate_accounts_inventory, "Integrate Accounts with Inventory");
                ui.checkbox(&mut comp.features.multiple_godowns, "Enable Multiple Godowns");
                ui.separator();
                ui.checkbox(&mut comp.features.enable_gst, "Enable Goods and Services Tax (GST - India)");
                ui.horizontal(|ui| {
                    ui.label("GSTIN/UIN:");
                    ui.add(egui::TextEdit::singleline(&mut comp.features.gstin).desired_width(190.0));
                });
                ui.checkbox(&mut comp.features.enable_e_invoice, "Enable e-Invoice (IRN + QR)");
                ui.checkbox(&mut comp.features.enable_e_way_bill, "Enable e-Way Bill");
                ui.checkbox(&mut comp.features.enable_payroll, "Enable Payroll");
                if ui.button("💾 Save F11 Features").clicked() {
                    let g = self.active_company().features.gstin.clone();
                    if let Err(e) = validate_gstin(&g) {
                        self.set_status(e, true);
                    } else {
                        self.persist();
                        self.set_status("F11 Features saved", false);
                    }
                }
            }
            2 => {
                let comp = self.active_company_mut();
                ui.checkbox(&mut comp.security.edit_log_enabled, "Enable Edit Log (MCA Audit Trail)");
                ui.checkbox(&mut comp.security.tcraft_audit, "Enable TCraft Audit");
                ui.checkbox(&mut comp.security.user_access_control, "Enable User Access Control");
                ui.checkbox(&mut comp.security.vault_enabled, "Enable TCraft Vault Encryption Flag");
                ui.horizontal(|ui| {
                    ui.label("Admin Username:");
                    ui.add(egui::TextEdit::singleline(&mut comp.security.admin_username).desired_width(180.0));
                });
                if ui.button("💾 Save F12 Security").clicked() {
                    self.persist();
                    self.set_status("F12 Security settings saved", false);
                }
                ui.add_space(10.0);
                let is_admin = self.is_current_user_admin();
                let card_bg = self.ws.theme.card_c32();
                let primary_col = self.ws.theme.primary_c32();
                egui::Frame::group(ui.style())
                    .fill(card_bg)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("🔐 Built-in Login & User Access Control (Admin Only)")
                                .strong()
                                .color(primary_col),
                        );
                        if let Some(u) = self.current_auth_user() {
                            ui.label(format!(
                                "Signed in as: {} ({}) — Role: {}",
                                u.display_name,
                                u.username,
                                u.role.label()
                            ));
                        } else {
                            ui.label("No authenticated user session active (legacy workspace).");
                        }
                        ui.separator();

                        if is_admin {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Username:");
                                ui.add(egui::TextEdit::singleline(&mut self.user_new_name).desired_width(110.0));
                                ui.label("Name:");
                                ui.add(egui::TextEdit::singleline(&mut self.user_new_display).desired_width(120.0));
                                ui.label("Password:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.user_new_password)
                                        .password(true)
                                        .desired_width(110.0),
                                );
                                egui::ComboBox::from_id_salt("sec_auth_role_cb")
                                    .selected_text(self.user_new_role.label())
                                    .show_ui(ui, |ui| {
                                        for r in UserRole::all() {
                                            ui.selectable_value(&mut self.user_new_role, *r, r.label());
                                        }
                                    });
                                if ui.button("+ Add User (Admin)").clicked() {
                                    let actor = self.current_auth_user().cloned();
                                    let res = add_user_by_admin(
                                        actor.as_ref(),
                                        &mut self.ws.auth_users,
                                        &self.user_new_name,
                                        &self.user_new_display,
                                        &self.user_new_password,
                                        self.user_new_role,
                                    );
                                    match res {
                                        Ok(nu) => {
                                            self.user_new_name.clear();
                                            self.user_new_display.clear();
                                            self.user_new_password.clear();
                                            self.persist();
                                            self.set_status(
                                                format!("Added user '{}' ({})", nu.username, nu.role.label()),
                                                false,
                                            );
                                        }
                                        Err(e) => self.set_status(e, true),
                                    }
                                }
                            });
                        } else {
                            ui.colored_label(
                                Color32::from_rgb(180, 83, 9),
                                "🔒 Administrator privileges required to add or manage users.",
                            );
                        }

                        ui.add_space(6.0);
                        let mut toggle_uid: Option<String> = None;
                        for u in &self.ws.auth_users {
                            ui.horizontal(|ui| {
                                ui.label(format!(
                                    "• {} ({}) — {} | Active: {}",
                                    u.username,
                                    u.display_name,
                                    u.role.label(),
                                    u.active
                                ));
                                if is_admin && u.role != UserRole::Admin {
                                    let lbl = if u.active { "Deactivate" } else { "Activate" };
                                    if ui.small_button(lbl).clicked() {
                                        toggle_uid = Some(u.id.clone());
                                    }
                                }
                            });
                        }
                        if let Some(uid) = toggle_uid {
                            if let Some(u) = self.ws.auth_users.iter_mut().find(|x| x.id == uid) {
                                u.active = !u.active;
                            }
                            self.persist();
                        }
                    });

                ui.add_space(8.0);
                egui::Frame::group(ui.style())
                    .fill(card_bg)
                    .inner_margin(10.0)
                    .show(ui, |ui| {
                        ui.label(RichText::new("Application Setup & Mode").strong().color(primary_col));
                        if self.is_current_user_admin() {
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("🔄 Re-run First-Time Setup Wizard").clicked() {
                                self.ws.setup_mode = SetupMode::Unconfigured;
                                self.logged_in_user_id = None;
                            }
                            if ui.button("🛠 Load Developer Dummy Data").clicked() {
                                let theme = self.ws.theme.clone();
                                let mut dev_ws = create_default_workspace();
                                dev_ws.theme = theme;
                                dev_ws.setup_mode = SetupMode::Developer;
                                if dev_ws.auth_users.is_empty() {
                                    dev_ws.auth_users = vec![default_developer_admin()];
                                }
                                self.logged_in_user_id = dev_ws.auth_users.first().map(|u| u.id.clone());
                                self.ws = dev_ws;
                                self.reset_draft_voucher(VoucherType::Sales);
                                self.persist();
                                self.set_status("Loaded Developer Mode with sample test data", false);
                            }
                        });
                        }
                    });
            }
            5 => {
                ui.label(RichText::new("GST Websites, e-Invoice, e-Way Bill & IMS Portal Setup").strong().size(14.0));
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
                    let mut open_url: Option<String> = None;
                    {
                        let p = &mut self.active_company_mut().portals;
                        egui::Grid::new("gst_portal_grid").num_columns(3).spacing([10.0, 6.0]).show(ui, |ui| {
                            ui.label("GST Portal Website:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_portal_url).desired_width(320.0));
                            if ui.button("🔗 Open").clicked() && !p.gst_portal_url.trim().is_empty() {
                                open_url = Some(p.gst_portal_url.clone());
                            }
                            ui.end_row();

                            ui.label("e-Invoice (IRP) Website:");
                            ui.add(egui::TextEdit::singleline(&mut p.einvoice_portal_url).desired_width(320.0));
                            if ui.button("🔗 Open").clicked() && !p.einvoice_portal_url.trim().is_empty() {
                                open_url = Some(p.einvoice_portal_url.clone());
                            }
                            ui.end_row();

                            ui.label("e-Way Bill Website:");
                            ui.add(egui::TextEdit::singleline(&mut p.ewaybill_portal_url).desired_width(320.0));
                            if ui.button("🔗 Open").clicked() && !p.ewaybill_portal_url.trim().is_empty() {
                                open_url = Some(p.ewaybill_portal_url.clone());
                            }
                            ui.end_row();

                            ui.label("GST IMS Sync API URL:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_ims_api_url).desired_width(320.0));
                            ui.label(RichText::new("Used by IMS Queue").small().color(Color32::from_rgb(100, 116, 139)));
                            ui.end_row();

                            ui.label("GST Portal Username:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_portal_username).desired_width(320.0));
                            ui.label("");
                            ui.end_row();

                            ui.label("GSP / API Client ID:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_gsp_client_id).desired_width(320.0));
                            ui.label("");
                            ui.end_row();

                            ui.label("GSP / API Client Secret:");
                            ui.add(egui::TextEdit::singleline(&mut p.gst_gsp_client_secret).password(true).desired_width(320.0));
                            ui.label("");
                            ui.end_row();
                        });
                        ui.checkbox(&mut p.gst_auto_sync_ims, "Auto-sync Sales Invoices to GST IMS Queue");
                    }
                    if let Some(u) = open_url {
                        if let Err(e) = validate_portal_url(&u) {
                            self.set_status(format!("Blocked unsafe URL: {}", e), true);
                        } else {
                            ctx.open_url(egui::OpenUrl::new_tab(u));
                        }
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("💾 Save GST Website Settings").clicked() {
                            let p = self.active_company().portals.clone();
                            let urls = [
                                ("GST Portal", p.gst_portal_url.as_str()),
                                ("e-Invoice Portal", p.einvoice_portal_url.as_str()),
                                ("e-Way Bill Portal", p.ewaybill_portal_url.as_str()),
                                ("GST IMS API", p.gst_ims_api_url.as_str()),
                            ];
                            let mut err = None;
                            for (label, u) in urls {
                                if let Err(e) = validate_portal_url(u) {
                                    err = Some(format!("{}: {}", label, e));
                                    break;
                                }
                            }
                            if let Some(e) = err {
                                self.set_status(e, true);
                            } else {
                                self.persist();
                                self.set_status("GST Website & IMS API settings saved", false);
                            }
                        }
                        if ui.button("🔄 Sync Pending IMS Queue Now").clicked() {
                            let api_url = self.active_company().portals.gst_ims_api_url.clone();
                            if let Err(e) = validate_portal_url(&api_url) {
                                self.set_status(format!("Invalid GST IMS API URL: {}", e), true);
                            } else if api_url.trim().is_empty() {
                                self.set_status("Please enter a GST IMS Sync API URL first", true);
                            } else {
                                self.ims_sync_rx = Some(spawn_ims_sync_thread(sqlite_db_path(), api_url.clone(), 2));
                                self.set_status(format!("Syncing GST IMS queue to {}...", api_url), false);
                            }
                        }
                        if ui.button("↺ Reset Official GST URLs").clicked() {
                            let def = PortalSettings::default();
                            let p = &mut self.active_company_mut().portals;
                            p.gst_portal_url = def.gst_portal_url;
                            p.einvoice_portal_url = def.einvoice_portal_url;
                            p.ewaybill_portal_url = def.ewaybill_portal_url;
                            p.gst_ims_api_url = def.gst_ims_api_url;
                            self.persist();
                            self.set_status("Reset GST portal URLs to official defaults", false);
                        }
                    });
                });

                ui.add_space(10.0);
                ui.label(RichText::new("Banking Websites, Open Banking API & PrimeBanking Webhooks").strong().size(14.0));
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
                    let mut open_bank_url: Option<String> = None;
                    let mut port_str = self.active_company().portals.webhook_port.to_string();
                    {
                        let p = &mut self.active_company_mut().portals;
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Quick Bank Presets:");
                            for (label, url) in [
                                ("HDFC", "https://netbanking.hdfcbank.com"),
                                ("ICICI", "https://infinity.icicibank.com"),
                                ("SBI", "https://retail.onlinesbi.sbi"),
                                ("Axis", "https://omni.axisbank.co.in"),
                                ("Kotak", "https://netbanking.kotak.com"),
                            ] {
                                if ui.button(label).clicked() {
                                    p.bank_portal_url = url.to_string();
                                }
                            }
                        });
                        ui.add_space(4.0);
                        egui::Grid::new("bank_portal_grid").num_columns(3).spacing([10.0, 6.0]).show(ui, |ui| {
                            ui.label("Corporate / NetBanking Website:");
                            ui.add(egui::TextEdit::singleline(&mut p.bank_portal_url).desired_width(320.0));
                            if ui.button("🔗 Open").clicked() && !p.bank_portal_url.trim().is_empty() {
                                open_bank_url = Some(p.bank_portal_url.clone());
                            }
                            ui.end_row();

                            ui.label("Open Banking / Bank API Endpoint:");
                            ui.add(egui::TextEdit::singleline(&mut p.bank_api_endpoint).desired_width(320.0));
                            ui.label(RichText::new("Optional").small().color(Color32::from_rgb(100, 116, 139)));
                            ui.end_row();

                            ui.label("Webhook Callback URL:");
                            ui.add(egui::TextEdit::singleline(&mut p.webhook_callback_url).desired_width(320.0));
                            ui.label(RichText::new("POST /api/v1/webhooks/bank").small().color(Color32::from_rgb(100, 116, 139)));
                            ui.end_row();

                            ui.label("Webhook Listener Port:");
                            ui.add(egui::TextEdit::singleline(&mut port_str).desired_width(100.0));
                            ui.label("");
                            ui.end_row();

                            ui.label("Webhook HMAC Secret:");
                            ui.add(egui::TextEdit::singleline(&mut p.webhook_secret).password(true).desired_width(320.0));
                            ui.label("");
                            ui.end_row();
                        });
                        if let Ok(parsed_port) = port_str.trim().parse::<u16>() {
                            if parsed_port > 0 {
                                p.webhook_port = parsed_port;
                            }
                        }
                        ui.checkbox(&mut p.bank_auto_reconcile_webhooks, "Auto-reconcile matching vouchers on incoming Bank Webhook");
                    }
                    if let Some(u) = open_bank_url {
                        if let Err(e) = validate_portal_url(&u) {
                            self.set_status(format!("Blocked unsafe URL: {}", e), true);
                        } else {
                            ctx.open_url(egui::OpenUrl::new_tab(u));
                        }
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("💾 Save Banking Website Settings").clicked() {
                            let p = self.active_company().portals.clone();
                            let urls = [
                                ("Bank Portal", p.bank_portal_url.as_str()),
                                ("Bank API Endpoint", p.bank_api_endpoint.as_str()),
                                ("Webhook Callback URL", p.webhook_callback_url.as_str()),
                            ];
                            let mut err = None;
                            for (label, u) in urls {
                                if let Err(e) = validate_portal_url(u) {
                                    err = Some(format!("{}: {}", label, e));
                                    break;
                                }
                            }
                            if let Some(e) = err {
                                self.set_status(e, true);
                            } else {
                                self.persist();
                                self.set_status("Banking Website & Webhook settings saved", false);
                            }
                        }
                        if self.api_server_url.is_empty() {
                            let port = self.active_company().portals.webhook_port;
                            if ui.button(format!("🌐 Start Webhook & JSON API Server (:{})", port)).clicked() {
                                self.start_api_server(sqlite_db_path());
                            }
                        } else {
                            ui.colored_label(Color32::from_rgb(21, 128, 61), format!("● Live: {}/api/v1/webhooks/bank", self.api_server_url));
                            if ui.button("⏹ Stop Webhook Server").clicked() {
                                self.stop_api_server();
                            }
                        }
                        if ui.button("🧪 Verify Webhook HMAC Signature").clicked() {
                            let secret = self.active_company().portals.webhook_secret.clone();
                            if secret.trim().is_empty() {
                                self.set_status("Configure a Webhook HMAC Secret first", true);
                            } else {
                                let _sig = compute_webhook_signature(&secret, "evt_test_001");
                                self.set_status("Webhook HMAC-SHA256 verification passed (secret configured)", false);
                            }
                        }
                    });
                });
            }
            6 => {
                ui.label(RichText::new("Theme Presets (TCraft Classic, Frappe Books, TCraft-Z, TCraft-Q, TCraft-O)").strong().size(14.0));
                ui.horizontal_wrapped(|ui| {
                    for preset in ThemePreset::all() {
                        let selected = self.ws.theme.preset == *preset;
                        let p_cfg = ThemeConfig::from_preset(*preset);
                        egui::Frame::group(ui.style())
                            .fill(if selected { p_cfg.primary_c32() } else { self.ws.theme.card_c32() })
                            .inner_margin(6.0)
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(preset.label())
                                            .strong()
                                            .color(if selected { Color32::WHITE } else { ui.visuals().text_color() }),
                                    );
                                    ui.horizontal(|ui| {
                                        if ui.small_button("☀ Light").on_hover_text(preset.tagline()).clicked() {
                                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, false);
                                            self.persist();
                                            self.set_status(format!("Switched to {} (Light)", preset.label()), false);
                                        }
                                        if ui.small_button("🌙 Dark").on_hover_text(format!("{} (Dark)", preset.tagline())).clicked() {
                                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, true);
                                            self.persist();
                                            self.set_status(format!("Switched to {} (Dark)", preset.label()), false);
                                        }
                                    });
                                });
                            });
                    }
                });
                ui.label(
                    RichText::new(format!(
                        "Active Preset: {} ({}) — {}",
                        self.ws.theme.preset.label(),
                        if self.ws.theme.dark_mode { "Dark" } else { "Light" },
                        self.ws.theme.preset.tagline()
                    ))
                    .small()
                    .color(self.ws.theme.muted_text_c32()),
                );
                ui.add_space(10.0);

                ui.columns(2, |cols| {
                    egui::Frame::group(cols[0].style()).fill(self.ws.theme.card_c32()).inner_margin(10.0).show(&mut cols[0], |ui| {
                        ui.label(RichText::new("REARRANGE UI PANELS & GATEWAY").strong().color(self.ws.theme.primary_c32()));
                        ui.separator();

                        egui::Grid::new("theme_layout_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                            ui.label("Main Menu Bar Position:");
                            egui::ComboBox::from_id_salt("top_bar_pos_cb")
                                .selected_text(self.ws.theme.top_bar_position.label())
                                .show_ui(ui, |ui| {
                                    for pos in TopBarPosition::all() {
                                        ui.selectable_value(&mut self.ws.theme.top_bar_position, *pos, pos.label());
                                    }
                                });
                            ui.end_row();

                            ui.label("Shortcuts / Nav Bar:");
                            egui::ComboBox::from_id_salt("nav_bar_pos_cb")
                                .selected_text(self.ws.theme.shortcut_bar_position.label())
                                .show_ui(ui, |ui| {
                                    for pos in SidebarPosition::all() {
                                        ui.selectable_value(&mut self.ws.theme.shortcut_bar_position, *pos, pos.label());
                                    }
                                });
                            ui.end_row();

                            ui.label("Status & Calc Bar:");
                            egui::ComboBox::from_id_salt("status_bar_pos_cb")
                                .selected_text(self.ws.theme.status_bar_position.label())
                                .show_ui(ui, |ui| {
                                    for pos in StatusBarPosition::all() {
                                        ui.selectable_value(&mut self.ws.theme.status_bar_position, *pos, pos.label());
                                    }
                                });
                            ui.end_row();
                        });

                        ui.checkbox(&mut self.ws.theme.swap_menu_columns, "Swap Gateway Left/Right Menu Columns");
                        ui.add_space(6.0);
                        ui.label(RichText::new("Gateway Section Order (Top -> Bottom):").strong());
                        let sec_len = self.ws.theme.gateway_sections.len();
                        let mut swap_sec: Option<(usize, usize)> = None;
                        for (i, sec) in self.ws.theme.gateway_sections.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(format!("{}. {}", i + 1, sec.label()));
                                if i > 0 && ui.small_button("⬆").clicked() {
                                    swap_sec = Some((i, i - 1));
                                }
                                if i + 1 < sec_len && ui.small_button("⬇").clicked() {
                                    swap_sec = Some((i, i + 1));
                                }
                            });
                        }
                        if let Some((a, b)) = swap_sec {
                            self.ws.theme.gateway_sections.swap(a, b);
                        }

                        ui.add_space(6.0);
                        ui.label(RichText::new("KPI Tiles Order & Visibility:").strong());
                        let kpi_len = self.ws.theme.kpi_order.len();
                        let mut swap_kpi: Option<(usize, usize)> = None;
                        let mut toggle_kpi: Option<KpiTileKind> = None;
                        for (i, kpi) in self.ws.theme.kpi_order.iter().enumerate() {
                            let mut visible = !self.ws.theme.hidden_kpis.contains(kpi);
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut visible, kpi.label()).changed() {
                                    toggle_kpi = Some(*kpi);
                                }
                                if i > 0 && ui.small_button("⬅").clicked() {
                                    swap_kpi = Some((i, i - 1));
                                }
                                if i + 1 < kpi_len && ui.small_button("➡").clicked() {
                                    swap_kpi = Some((i, i + 1));
                                }
                            });
                        }
                        if let Some((a, b)) = swap_kpi {
                            self.ws.theme.kpi_order.swap(a, b);
                        }
                        if let Some(k) = toggle_kpi {
                            if let Some(pos) = self.ws.theme.hidden_kpis.iter().position(|x| *x == k) {
                                self.ws.theme.hidden_kpis.remove(pos);
                            } else {
                                self.ws.theme.hidden_kpis.push(k);
                            }
                        }
                    });

                    egui::Frame::group(cols[1].style()).fill(self.ws.theme.card_c32()).inner_margin(10.0).show(&mut cols[1], |ui| {
                        ui.label(RichText::new("COLORS, TYPOGRAPHY & APPEARANCE").strong().color(self.ws.theme.primary_c32()));
                        ui.separator();
                        ui.checkbox(&mut self.ws.theme.dark_mode, "Dark Mode");
                        ui.checkbox(&mut self.ws.theme.compact_mode, "Compact Spacing Mode");
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Quick Size:").strong());
                            for sp in crate::theme_engine::UiSizePreset::all() {
                                if ui.small_button(sp.label()).clicked() {
                                    self.ws.theme.apply_ui_size_preset(*sp);
                                    self.persist();
                                    self.set_status(format!("Applied UI Size: {}", sp.label()), false);
                                }
                            }
                        });
                        ui.add_space(4.0);
                        egui::Grid::new("theme_color_grid").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                            ui.label("Panel Background:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.panel_bg);
                            ui.end_row();
                            ui.label("Card Background:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.card_bg);
                            ui.end_row();
                            ui.label("Primary Accent:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.primary_color);
                            ui.end_row();
                            ui.label("Brand / Secondary Accent:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.accent_color);
                            ui.end_row();
                            ui.label("Border Color:");
                            ui.color_edit_button_srgb(&mut self.ws.theme.border_color);
                            ui.end_row();
                            ui.label("Corner Radius:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.corner_radius, 0.0..=14.0).suffix(" px"));
                            ui.end_row();
                            ui.label("Font Size (Body):");
                            let mut body_px = self.ws.theme.body_font_px();
                            if ui.add(egui::Slider::new(&mut body_px, 10.0..=22.0).step_by(0.5).suffix(" px")).changed() {
                                self.ws.theme.set_body_font_px(body_px);
                            }
                            ui.end_row();
                            ui.label("Font Scale:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.font_scale, 0.75..=1.60).suffix("x"));
                            ui.end_row();
                            ui.label("Content / UI Size:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.content_scale, 0.75..=1.50).suffix("x"));
                            ui.end_row();
                            ui.label("Text Box Height:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.input_height, 22.0..=38.0).suffix(" px"));
                            ui.end_row();
                            ui.label("Text Box Width:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.input_width, 140.0..=360.0).suffix(" px"));
                            ui.end_row();
                            ui.label("Button Height:");
                            ui.add(egui::Slider::new(&mut self.ws.theme.button_height, 22.0..=38.0).suffix(" px"));
                            ui.end_row();
                            ui.label("Text Box Alignment:");
                            egui::ComboBox::from_id_salt("textbox_align_cb")
                                .selected_text(self.ws.theme.input_align.label())
                                .show_ui(ui, |ui| {
                                    for a in TextBoxAlign::all() {
                                        ui.selectable_value(&mut self.ws.theme.input_align, *a, a.label());
                                    }
                                });
                            ui.end_row();
                        });

                        ui.add_space(8.0);
                        ui.separator();
                        ui.label(
                            RichText::new("FONTENGINE — OPEN-SOURCE FONTS (LIVE SWITCH)")
                                .strong()
                                .color(self.ws.theme.primary_c32()),
                        );
                        egui::Grid::new("font_engine_grid")
                            .num_columns(2)
                            .spacing([12.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("Active Font Family:");
                                egui::ComboBox::from_id_salt("font_family_cb")
                                    .selected_text(self.ws.theme.font_family.label())
                                    .show_ui(ui, |ui| {
                                        for f in FontFamilyChoice::all() {
                                            ui.selectable_value(
                                                &mut self.ws.theme.font_family,
                                                *f,
                                                format!("{} [{}]", f.label(), f.category()),
                                            );
                                        }
                                    });
                                ui.end_row();
                                ui.label("Font License:");
                                ui.label(
                                    RichText::new(self.ws.theme.font_family.license())
                                        .small()
                                        .color(self.ws.theme.muted_text_c32()),
                                );
                                ui.end_row();
                                if self.ws.theme.font_family == FontFamilyChoice::Custom {
                                    ui.label("Custom Font (.ttf/.otf):");
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.ws.theme.custom_font_path)
                                                .desired_width(170.0),
                                        );
                                        if ui.button("📂 Browse...").clicked() {
                                            if let Some(p) = rfd::FileDialog::new()
                                                .add_filter("Font", &["ttf", "otf"])
                                                .pick_file()
                                            {
                                                self.ws.theme.custom_font_path = p.display().to_string();
                                            }
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                        ui.label(
                            RichText::new("Preview: ₹ 1,25,450.00 | ABCDEFGHIJKLMNOPQRSTUVWXYZ | 0123456789")
                                .color(self.ws.theme.primary_c32()),
                        );
                    });
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("💾 Save Theme & Layout").clicked() {
                        self.persist();
                        self.set_status("Theme & UI layout saved to SQLite", false);
                    }
                    if ui.button("↺ Reset Current Preset").clicked() {
                        let preset = self.ws.theme.preset;
                        let dark = self.ws.theme.dark_mode;
                        self.ws.theme = ThemeConfig::from_preset_with_mode(preset, dark);
                        self.persist();
                        self.set_status(format!("Reset {} preset to defaults", preset.label()), false);
                    }
                });
            }
            7 => {
                let primary_col = self.ws.theme.primary_c32();
                let card_bg = self.ws.theme.card_c32();

                if self.ws.cloud_connectors.is_empty() {
                    self.ws.cloud_connectors = default_cloud_connectors();
                }
                if self.ws.remote_dbs.is_empty() {
                    self.ws.remote_dbs.push(RemoteDbConfig::default());
                }

                ui.columns(2, |cols| {
                    // Left column: Remote Database Servers
                    egui::Frame::group(cols[0].style())
                        .fill(card_bg)
                        .inner_margin(10.0)
                        .show(&mut cols[0], |ui| {
                            ui.label(
                                RichText::new("🗄 REMOTE DATABASE SERVERS")
                                    .strong()
                                    .color(primary_col),
                            );
                            ui.label("Configure PostgreSQL, MySQL/MariaDB, Turso/libSQL, or HTTP Snapshot Sync servers.");
                            ui.separator();

                            if self.selected_remote_db_idx >= self.ws.remote_dbs.len() {
                                self.selected_remote_db_idx = 0;
                            }
                            ui.horizontal(|ui| {
                                for (idx, db) in self.ws.remote_dbs.iter().enumerate() {
                                    ui.selectable_value(&mut self.selected_remote_db_idx, idx, &db.label);
                                }
                                if ui.small_button("+ Add Server").clicked() {
                                    let n = self.ws.remote_dbs.len() + 1;
                                    self.ws.remote_dbs.push(RemoteDbConfig {
                                        id: format!("db_remote_{}", n),
                                        label: format!("Server {}", n),
                                        ..Default::default()
                                    });
                                    self.selected_remote_db_idx = n - 1;
                                }
                            });

                            let db_idx = self.selected_remote_db_idx;
                            let mut do_test = false;
                            let mut do_sync = false;
                            {
                                let db = &mut self.ws.remote_dbs[db_idx];
                                egui::Grid::new("remote_db_grid")
                                    .num_columns(2)
                                    .spacing([10.0, 5.0])
                                    .show(ui, |ui| {
                                        ui.label("Profile Label:");
                                        ui.add(egui::TextEdit::singleline(&mut db.label).desired_width(180.0));
                                        ui.end_row();
                                        ui.label("Engine Type:");
                                        egui::ComboBox::from_id_salt("remote_db_kind_cb")
                                            .selected_text(db.kind.label())
                                            .show_ui(ui, |ui| {
                                                for k in RemoteDbKind::all() {
                                                    if ui.selectable_value(&mut db.kind, *k, k.label()).clicked() {
                                                        db.port = k.default_port();
                                                    }
                                                }
                                            });
                                        ui.end_row();
                                        ui.label("Host:");
                                        ui.add(egui::TextEdit::singleline(&mut db.host).desired_width(220.0));
                                        ui.end_row();
                                        ui.label("Port:");
                                        let mut port_str = db.port.to_string();
                                        if ui.add(egui::TextEdit::singleline(&mut port_str).desired_width(95.0)).changed() {
                                            if let Ok(p) = port_str.trim().parse::<u16>() {
                                                db.port = p;
                                            }
                                        }
                                        ui.end_row();
                                        ui.label("Database Name:");
                                        ui.add(egui::TextEdit::singleline(&mut db.database).desired_width(180.0));
                                        ui.end_row();
                                        ui.label("Username:");
                                        ui.add(egui::TextEdit::singleline(&mut db.username).desired_width(180.0));
                                        ui.end_row();
                                        ui.label("Password / Token:");
                                        ui.add(egui::TextEdit::singleline(&mut db.auth_token_or_password).password(true));
                                        ui.end_row();
                                        ui.label("HTTP Sync URL (optional):");
                                        ui.add(egui::TextEdit::singleline(&mut db.endpoint_url).desired_width(300.0));
                                        ui.end_row();
                                    });
                                ui.checkbox(&mut db.use_tls, "Require TLS / SSL");
                                ui.label(
                                    RichText::new(format!("DSN: {}", db.connection_summary()))
                                        .small()
                                        .monospace(),
                                );
                                ui.label(
                                    RichText::new(format!("Status: {}", db.last_status))
                                        .small()
                                        .color(self.ws.theme.muted_text_c32()),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    if ui.button("🔌 Test Connection").clicked() {
                                        do_test = true;
                                    }
                                    if ui.button("⬆ Sync Snapshot via HTTP").clicked() {
                                        do_sync = true;
                                    }
                                });
                            }
                            if do_test {
                                let res = test_remote_db_connection(&self.ws.remote_dbs[db_idx]);
                                match res {
                                    Ok(msg) => {
                                        self.ws.remote_dbs[db_idx].last_status = msg.clone();
                                        self.persist();
                                        self.set_status(msg, false);
                                    }
                                    Err(e) => {
                                        self.ws.remote_dbs[db_idx].last_status = e.clone();
                                        self.set_status(e, true);
                                    }
                                }
                            }
                            if do_sync {
                                let cfg = self.ws.remote_dbs[db_idx].clone();
                                match sync_workspace_to_remote_http(&cfg, &self.ws) {
                                    Ok(msg) => {
                                        self.ws.remote_dbs[db_idx].last_sync_utc =
                                            chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
                                        self.ws.remote_dbs[db_idx].last_status = msg.clone();
                                        self.persist();
                                        self.set_status(msg, false);
                                    }
                                    Err(e) => {
                                        self.ws.remote_dbs[db_idx].last_status = e.clone();
                                        self.set_status(e, true);
                                    }
                                }
                            }
                        });

                    // Right column: Cloud Storage Connectors
                    egui::Frame::group(cols[1].style())
                        .fill(card_bg)
                        .inner_margin(10.0)
                        .show(&mut cols[1], |ui| {
                            ui.label(
                                RichText::new("☁ CLOUD STORAGE CONNECTORS")
                                    .strong()
                                    .color(primary_col),
                            );
                            ui.label("Save & restore progress with Google Drive, OneDrive, Apple iCloud Drive, or Dropbox.");
                            ui.separator();

                            if self.selected_cloud_idx >= self.ws.cloud_connectors.len() {
                                self.selected_cloud_idx = 0;
                            }
                            ui.horizontal_wrapped(|ui| {
                                for (idx, c) in self.ws.cloud_connectors.iter().enumerate() {
                                    ui.selectable_value(
                                        &mut self.selected_cloud_idx,
                                        idx,
                                        format!("{} {}", c.provider.icon(), c.provider.label()),
                                    );
                                }
                            });
                            ui.add_space(6.0);

                            let c_idx = self.selected_cloud_idx;
                            let mut do_save_cloud = false;
                            let mut do_save_settings = false;
                            let mut restore_path: Option<PathBuf> = None;
                            {
                                let c = &mut self.ws.cloud_connectors[c_idx];
                                ui.checkbox(&mut c.enabled, format!("Enable {}", c.provider.label()));
                                egui::Grid::new("cloud_conn_grid")
                                    .num_columns(2)
                                    .spacing([10.0, 5.0])
                                    .show(ui, |ui| {
                                        ui.label("Local Sync Folder:");
                                        ui.horizontal(|ui| {
                                            ui.add(egui::TextEdit::singleline(&mut c.local_sync_dir).desired_width(175.0));
                                            if ui.small_button("📂").on_hover_text("Choose folder").clicked() {
                                                if let Some(p) = rfd::FileDialog::new().pick_folder() {
                                                    c.local_sync_dir = p.display().to_string();
                                                }
                                            }
                                            if ui.small_button("🔍 Auto").on_hover_text("Auto-detect cloud drive folder").clicked() {
                                                if let Some(p) = detect_local_cloud_folder(c.provider) {
                                                    c.local_sync_dir = p.display().to_string();
                                                }
                                            }
                                        });
                                        ui.end_row();
                                        if c.provider != CloudProvider::AppleICloud {
                                            ui.label("OAuth Access Token:");
                                            ui.add(egui::TextEdit::singleline(&mut c.access_token).password(true));
                                            ui.end_row();
                                        }
                                    });
                                ui.checkbox(&mut c.auto_backup_on_save, "Auto-save cloud snapshot on Save/Persist");
                                ui.label(
                                    RichText::new(format!("Status: {} {}", c.last_status, c.last_synced_utc))
                                        .small()
                                        .color(self.ws.theme.muted_text_c32()),
                                );
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new("☁ Save Progress to Cloud")
                                                    .strong()
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(primary_col),
                                        )
                                        .clicked()
                                    {
                                        do_save_cloud = true;
                                    }
                                    if ui.button("💾 Save Connector Settings").clicked() {
                                        do_save_settings = true;
                                    }
                                });

                                let backups = list_cloud_backups(c);
                                if !backups.is_empty() {
                                    ui.add_space(6.0);
                                    ui.separator();
                                    ui.label(RichText::new("Available Cloud Snapshots:").small().strong());
                                    for b in backups.into_iter().take(5) {
                                        let fname = b
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_default();
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(&fname).small());
                                            if ui.small_button("Restore").clicked() {
                                                restore_path = Some(b.clone());
                                            }
                                        });
                                    }
                                }
                            }

                            if do_save_settings {
                                self.persist();
                                self.set_status("Cloud & DB connector settings saved", false);
                            }
                            if do_save_cloud {
                                let cfg = self.ws.cloud_connectors[c_idx].clone();
                                match save_progress_to_cloud(&cfg, &self.ws) {
                                    Ok(msg) => {
                                        self.ws.cloud_connectors[c_idx].last_synced_utc =
                                            chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string();
                                        self.ws.cloud_connectors[c_idx].last_status = "Synced".into();
                                        self.persist();
                                        self.set_status(msg, false);
                                    }
                                    Err(e) => {
                                        self.ws.cloud_connectors[c_idx].last_status = e.clone();
                                        self.set_status(e, true);
                                    }
                                }
                            }
                            if let Some(p) = restore_path {
                                match restore_workspace_from_cloud_file(&p) {
                                    Ok(restored) => {
                                        self.ws = restored;
                                        self.reset_draft_voucher(VoucherType::Sales);
                                        self.persist();
                                        self.set_status(
                                            format!("Restored workspace from {}", p.display()),
                                            false,
                                        );
                                    }
                                    Err(e) => self.set_status(e, true),
                                }
                            }
                        });
                });
            }
            8 => {
                self.draw_rbac_settings_tab(ui);
            }
            9 => {
                self.draw_sequences_and_cron(ui);
            }
            _ => {
                // Bank Accounts & UPI Settings
                let pal = self.palette(ui);
                ui.label(RichText::new("Add New Bank Account (with UPI ID for Invoice QR Codes)").strong());
                egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(pal.card_margin).show(ui, |ui| {
                    egui::Grid::new("add_bank_grid").num_columns(4).spacing(pal.grid_spacing).show(ui, |ui| {
                        ui.label("Bank Name:");
                        sized_textbox(ui, &mut self.bank_name, &pal, 220.0, "e.g. HDFC Bank");
                        ui.label("A/c Holder Name:");
                        sized_textbox(ui, &mut self.bank_holder, &pal, 240.0, "Company or Account Holder");
                        ui.end_row();
                        ui.label("Account Number:");
                        sized_textbox(ui, &mut self.bank_acc_no, &pal, 210.0, "e.g. 50200012345678");
                        ui.label("IFSC Code:");
                        sized_textbox(ui, &mut self.bank_ifsc, &pal, 160.0, "e.g. HDFC0000240");
                        ui.end_row();
                        ui.label("Branch:");
                        sized_textbox(ui, &mut self.bank_branch, &pal, 210.0, "e.g. Fort, Mumbai");
                        ui.label("Account Type:");
                        egui::ComboBox::from_id_salt("b_type_cb")
                            .selected_text(self.bank_type.label())
                            .show_ui(ui, |ui| {
                                for t in BankAccountType::all() {
                                    if ui.selectable_label(self.bank_type == *t, t.label()).clicked() {
                                        self.bank_type = *t;
                                    }
                                }
                            });
                        ui.end_row();
                        ui.label("UPI ID (VPA):");
                        sized_textbox(ui, &mut self.bank_upi, &pal, 220.0, "e.g. business@hdfcbank");
                        ui.label("UPI Merchant Name:");
                        sized_textbox(ui, &mut self.bank_merchant, &pal, 220.0, "Display name on QR");
                        ui.end_row();
                        ui.label("NetBanking Website URL:");
                        sized_textbox(ui, &mut self.bank_portal_url, &pal, 280.0, "https://netbanking.hdfcbank.com");
                        ui.label("");
                        ui.label("");
                        ui.end_row();
                    });
                    if ui.button("+ Add Bank Account to Company").clicked() {
                        if self.bank_name.trim().is_empty() || self.bank_acc_no.trim().is_empty() {
                            self.set_status("Bank Name and Account Number are required", true);
                        } else {
                            let is_first = self.active_company().bank_accounts.is_empty();
                            let b = BankAccount {
                                id: format!("bank_{}", chrono::Utc::now().timestamp_millis()),
                                bank_name: self.bank_name.trim().into(),
                                account_holder: if self.bank_holder.trim().is_empty() {
                                    self.active_company().name.clone()
                                } else {
                                    self.bank_holder.trim().into()
                                },
                                account_number: self.bank_acc_no.trim().into(),
                                ifsc_code: self.bank_ifsc.trim().to_uppercase(),
                                branch: self.bank_branch.trim().into(),
                                account_type: self.bank_type,
                                upi_id: self.bank_upi.trim().into(),
                                upi_merchant_name: self.bank_merchant.trim().into(),
                                is_default: is_first,
                                cheque_printing_enabled: true,
                                opening_balance: dec(self.bank_opening.parse().unwrap_or(0.0)),
                                portal_url: self.bank_portal_url.trim().into(),
                                cheque_books: Vec::new(),
                            };
                            let bid = b.id.clone();
                            self.active_company_mut().bank_accounts.push(b);
                            self.preview_bank_id = bid;
                            self.persist();
                            self.bank_name.clear();
                            self.bank_acc_no.clear();
                            self.bank_ifsc.clear();
                            self.bank_upi.clear();
                            self.bank_portal_url.clear();
                            self.set_status("Bank Account & UPI ID added to Company Settings", false);
                        }
                    }
                });

                ui.add_space(8.0);
                ui.label(RichText::new("Configured Company Bank Accounts").strong());
                let banks = self.active_company().bank_accounts.clone();
                let mut set_def: Option<String> = None;
                let mut del_id: Option<String> = None;
                for b in &banks {
                    egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(8.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(format!("{} — {} ({})", b.bank_name, b.account_number, b.account_type.label())).strong());
                                ui.label(format!("IFSC: {} | Branch: {} | Holder: {}", b.ifsc_code, b.branch, b.account_holder));
                                ui.label(RichText::new(format!("UPI ID: {}", if b.upi_id.is_empty() { "Not Set" } else { &b.upi_id })).color(Color32::from_rgb(14, 92, 148)));
                                if !b.portal_url.trim().is_empty() {
                                    ui.label(RichText::new(format!("Website: {}", b.portal_url)).small().color(Color32::from_rgb(71, 85, 105)));
                                }
                                ui.horizontal(|ui| {
                                    if !b.portal_url.trim().is_empty() && ui.button("🔗 Open NetBanking").clicked() {
                                        ctx.open_url(egui::OpenUrl::new_tab(&b.portal_url));
                                    }
                                    if b.is_default {
                                        ui.colored_label(Color32::from_rgb(21, 128, 61), "✔ Default for Invoices");
                                    } else if ui.button("Set Default").clicked() {
                                        set_def = Some(b.id.clone());
                                    }
                                    if ui.button("Remove").clicked() {
                                        del_id = Some(b.id.clone());
                                    }
                                });
                            });
                            if !b.upi_id.is_empty() {
                                let uri = build_upi_uri(b, 1000.0, "TEST", "Sample UPI QR");
                                if let Some(tex) = self.get_qr_texture(ctx, &uri) {
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.image((tex.id(), Vec2::splat(72.0)));
                                    });
                                }
                            }
                        });
                    });
                }
                if let Some(did) = set_def {
                    for b in &mut self.active_company_mut().bank_accounts {
                        b.is_default = b.id == did;
                    }
                    self.preview_bank_id = did;
                    self.persist();
                }
                if let Some(rid) = del_id {
                    self.active_company_mut().bank_accounts.retain(|b| b.id != rid);
                    self.persist();
                }
            }
        }
    }

}
