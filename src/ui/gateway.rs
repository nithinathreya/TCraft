use super::*;

impl TCraftApp {
    pub(super) fn draw_erp_module_navbar(
        &mut self,
        ui: &mut Ui,
        tokens: &tcraft_erp_ui::ErpDesignTokens,
        current: Screen,
    ) {
        let (module_title, nav_items): (&str, Vec<(&str, Screen)>) = match current {
            Screen::Partners
            | Screen::ProductCatalog
            | Screen::SequencesAndCron
            | Screen::ErpSettings
            | Screen::ActivityInbox => (
                "Core & Contacts",
                vec![
                    ("Partners", Screen::Partners),
                    ("Products", Screen::ProductCatalog),
                    ("Sequences & Jobs", Screen::SequencesAndCron),
                    ("ERP Settings", Screen::ErpSettings),
                    ("Activity Inbox", Screen::ActivityInbox),
                ],
            ),
            Screen::FixedAssets
            | Screen::DeferredEntries
            | Screen::CashFlowStatement
            | Screen::AnalyticPlans
            | Screen::Gstr2bReconcile
            | Screen::BillOfEntry => (
                "Accounting Ext",
                vec![
                    ("Fixed Assets", Screen::FixedAssets),
                    ("Deferred & Loans", Screen::DeferredEntries),
                    ("Cash Flow", Screen::CashFlowStatement),
                    ("Analytic Plans", Screen::AnalyticPlans),
                    ("GSTR-2B", Screen::Gstr2bReconcile),
                    ("Bill of Entry", Screen::BillOfEntry),
                ],
            ),
            Screen::WarehouseLocations
            | Screen::TransferPickings
            | Screen::ReorderingRules
            | Screen::LandedCosts
            | Screen::TraceabilityReport
            | Screen::TcInventoryParts
            | Screen::TcInventoryStock
            | Screen::TcInventoryBuilds
            | Screen::TcInventoryOrders => (
                "Inventory & WMS",
                vec![
                    ("Locations", Screen::WarehouseLocations),
                    ("Transfers", Screen::TransferPickings),
                    ("Reordering", Screen::ReorderingRules),
                    ("Landed Costs", Screen::LandedCosts),
                    ("Traceability", Screen::TraceabilityReport),
                    ("Parts & BOMs", Screen::TcInventoryParts),
                    ("Bin Stock & S/N", Screen::TcInventoryStock),
                    ("Builds", Screen::TcInventoryBuilds),
                    ("PO/SO/RMA", Screen::TcInventoryOrders),
                ],
            ),
            Screen::PurchaseRfqs | Screen::PurchaseAgreements | Screen::ThreeWayMatch => (
                "Purchase",
                vec![
                    ("RFQs & POs", Screen::PurchaseRfqs),
                    ("Agreements", Screen::PurchaseAgreements),
                    ("3-Way Match", Screen::ThreeWayMatch),
                ],
            ),
            Screen::CrmPipeline
            | Screen::SalesQuotations
            | Screen::PricelistsAndLoyalty
            | Screen::PosRestaurant => (
                "Sales & CRM",
                vec![
                    ("CRM Pipeline", Screen::CrmPipeline),
                    ("Quotations", Screen::SalesQuotations),
                    ("Pricelists & Loyalty", Screen::PricelistsAndLoyalty),
                    ("POS Restaurant", Screen::PosRestaurant),
                ],
            ),
            Screen::BillsOfMaterial
            | Screen::ManufacturingOrders
            | Screen::WorkCenters
            | Screen::MaintenanceBoard
            | Screen::RepairOrders => (
                "Manufacturing",
                vec![
                    ("BOMs", Screen::BillsOfMaterial),
                    ("Orders", Screen::ManufacturingOrders),
                    ("Work Centers", Screen::WorkCenters),
                    ("Maintenance", Screen::MaintenanceBoard),
                    ("Repairs", Screen::RepairOrders),
                ],
            ),
            Screen::OrgChart
            | Screen::RecruitmentBoard
            | Screen::TimeOffCalendar
            | Screen::AttendanceKiosk
            | Screen::ExpenseClaims
            | Screen::FleetContracts => (
                "HR & Fleet",
                vec![
                    ("Org Chart", Screen::OrgChart),
                    ("Recruitment", Screen::RecruitmentBoard),
                    ("Time Off", Screen::TimeOffCalendar),
                    ("Kiosk", Screen::AttendanceKiosk),
                    ("Expenses", Screen::ExpenseClaims),
                    ("Fleet", Screen::FleetContracts),
                ],
            ),
            Screen::ProjectKanban
            | Screen::TimesheetGrid
            | Screen::TeamCalendar
            | Screen::HelpdeskTickets
            | Screen::FieldServiceBoard
            | Screen::TcProjectPortfolio
            | Screen::TcProjectGantt
            | Screen::TcProjectBoard
            | Screen::TcProjectTimeCost => (
                "Projects & Ops",
                vec![
                    ("Kanban", Screen::ProjectKanban),
                    ("Timesheets", Screen::TimesheetGrid),
                    ("Calendar", Screen::TeamCalendar),
                    ("Helpdesk", Screen::HelpdeskTickets),
                    ("Field Service", Screen::FieldServiceBoard),
                    ("Portfolio & Tasks", Screen::TcProjectPortfolio),
                    ("Gantt & CPM", Screen::TcProjectGantt),
                    ("Board & Sprints", Screen::TcProjectBoard),
                    ("Time & Cost", Screen::TcProjectTimeCost),
                ],
            ),
            Screen::MailingLists
            | Screen::EmailCampaigns
            | Screen::SmsCampaigns
            | Screen::MarketingAnalytics => (
                "Marketing",
                vec![
                    ("Mailing Lists", Screen::MailingLists),
                    ("Email Campaigns", Screen::EmailCampaigns),
                    ("SMS Campaigns", Screen::SmsCampaigns),
                    ("Analytics", Screen::MarketingAnalytics),
                ],
            ),
            Screen::ParityAccounting
            | Screen::ParityInventory
            | Screen::ParityGstCompliance
            | Screen::ParityBankingStatutory
            | Screen::ParityToolsAndExchange => (
                "Parity Hubs",
                vec![
                    ("Accounting", Screen::ParityAccounting),
                    ("Inventory", Screen::ParityInventory),
                    ("GST & IMS", Screen::ParityGstCompliance),
                    ("Banking & TDS", Screen::ParityBankingStatutory),
                    ("Tools & JSON", Screen::ParityToolsAndExchange),
                ],
            ),
            _ => return,
        };

        let labels: Vec<&str> = nav_items.iter().map(|(l, _)| *l).collect();
        let active_idx = nav_items
            .iter()
            .position(|(_, s)| *s == current)
            .unwrap_or(0);
        let company_name = self.active_company().name.clone();
        let companies_owned: Vec<(String, String)> = self
            .ws
            .companies
            .iter()
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect();
        let company_refs: Vec<(&str, &str)> = companies_owned
            .iter()
            .map(|(id, name)| (id.as_str(), name.as_str()))
            .collect();
        let active_company_id = self.ws.active_company_id.clone();
        let discuss_unread = self.active_company().chatter_messages.len().min(99) as u32;
        let activities_due = self
            .active_company()
            .scheduled_activities
            .iter()
            .filter(|a| a.state != tcraft_core::ActivityState::Done)
            .count()
            .min(99) as u32;
        let user_initial = self
            .login_username
            .chars()
            .next()
            .or_else(|| self.ws.auth_users.first().and_then(|u| u.username.chars().next()))
            .unwrap_or('A')
            .to_uppercase()
            .to_string();

        let inv_groups: &[(&str, &[(&str, usize)])] = if module_title == "Inventory & WMS" {
            &[
                (
                    "Parts & Stock",
                    &[
                        ("Parts, Categories & BOMs", 5),
                        ("Bin Stock, Serials & QC", 6),
                        ("Lot & Serial Traceability", 4),
                    ],
                ),
                (
                    "Warehouse",
                    &[
                        ("WH Locations", 0),
                        ("Transfers / Pickings", 1),
                        ("Reordering Rules", 2),
                        ("Landed Costs", 3),
                    ],
                ),
                (
                    "Orders & Builds",
                    &[
                        ("Build Orders & FEFO", 7),
                        ("PO / SO / RMA / Transfers", 8),
                    ],
                ),
            ]
        } else if module_title == "Projects & Ops" {
            &[
                (
                    "Projects",
                    &[
                        ("Portfolio & Tasks", 5),
                        ("Gantt & Critical Path", 6),
                        ("Board & Sprints", 7),
                        ("Time, Cost & Billing", 8),
                    ],
                ),
                (
                    "Operations",
                    &[
                        ("Task Kanban", 0),
                        ("Timesheets", 1),
                        ("Team Calendar", 2),
                    ],
                ),
                (
                    "Service",
                    &[
                        ("Helpdesk Tickets", 3),
                        ("Field Service", 4),
                    ],
                ),
            ]
        } else {
            &[]
        };

        let act = tcraft_erp_ui::erp_top_navbar(
            ui,
            tokens,
            &tcraft_erp_ui::TopNavbarConfig {
                module_title,
                sub_menus: &labels,
                active_sub_menu: active_idx,
                sub_menu_groups: inv_groups,
                discuss_unread,
                activities_due,
                company_name: &company_name,
                companies: &company_refs,
                active_company_id: &active_company_id,
                user_initial: &user_initial,
            },
        );
        if act.open_app_switcher {
            self.show_goto = true;
            self.goto_query.clear();
            self.goto_focus_pending = true;
        }
        if let Some(idx) = act.selected_sub_menu {
            if let Some((_, target)) = nav_items.get(idx) {
                self.navigate(*target);
            }
        }
        if act.open_discuss {
            self.show_chatter = !self.show_chatter;
        }
        if act.open_activities {
            self.navigate(Screen::ActivityInbox);
        }
        if let Some(cid) = act.selected_company_id {
            if self.ws.active_company_id != cid {
                self.ws.active_company_id = cid;
                self.reset_draft_voucher(self.draft_voucher.voucher_type);
                let new_name = self.active_company().name.clone();
                self.set_status(format!("Switched to {}", new_name), false);
                ui.ctx().request_repaint();
            }
        }
    }

    pub(super) fn draw_top_bar(&mut self, ui: &mut Ui) {
        let brand_col = self.ws.theme.accent_c32();
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.spacing_mut().button_padding = egui::vec2(6.0, 2.5);
            ui.label(
                RichText::new("TCraft")
                    .size(15.5)
                    .strong()
                    .color(brand_col),
            );
            ui.separator();

            ui.menu_button("Company", |ui| {
                if ui.button("⚙ Company Settings (Alt+K)").clicked() {
                    self.settings_tab = 0;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("🏦 Bank Accounts & UPI QR").clicked() {
                    self.settings_tab = 3;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("☁ Cloud & Remote DB Sync").clicked() {
                    self.settings_tab = 7;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("💾 Save / Backup Data (Alt+Y)").clicked() {
                    self.persist();
                    self.set_status("Workspace saved to local storage", false);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("+ Create New Company").clicked() {
                    self.show_company_create = true;
                    ui.close_menu();
                }
            });

            ui.menu_button("Vouchers", |ui| {
                if ui.button("🧾 Voucher Entry (F4–F9)").clicked() {
                    self.reset_draft_voucher(VoucherType::Sales);
                    self.navigate(Screen::VoucherEntry);
                    ui.close_menu();
                }
                if ui.button("📄 Invoice Preview, Templates & PDF").clicked() {
                    self.navigate(Screen::InvoicePreview);
                    ui.close_menu();
                }
                if ui.button("📥 Import PDF Invoice -> Journal").clicked() {
                    self.navigate(Screen::PdfImport);
                    ui.close_menu();
                }
                if ui.button("📅 Day Book & Excel Export").clicked() {
                    self.navigate(Screen::DayBook);
                    ui.close_menu();
                }
            });

            ui.menu_button("Compliance", |ui| {
                if ui.button("🇮🇳 GST Returns (GSTR-1 / GSTR-3B)").clicked() {
                    self.navigate(Screen::GstReturns);
                    ui.close_menu();
                }
                if ui.button("🔍 GSTR-2B Reconcile & Composition / RCM").clicked() {
                    self.navigate(Screen::Gstr2bReconcile);
                    ui.close_menu();
                }
                if ui.button("🧾 GST Portal JSON, IMS & Joint Cancel").clicked() {
                    self.navigate(Screen::ParityGstCompliance);
                    ui.close_menu();
                }
                if ui.button("💳 e-Payment Batches, Cheque Print & TDS FVU").clicked() {
                    self.navigate(Screen::ParityBankingStatutory);
                    ui.close_menu();
                }
                if ui.button("📑 TDS, TCS, Budgets & Job Costing").clicked() {
                    self.navigate(Screen::ErpCompliance);
                    ui.close_menu();
                }
                if ui.button("📋 Yearly / Quarterly Audit Prep (Ind AS)").clicked() {
                    self.navigate(Screen::AuditPrep);
                    ui.close_menu();
                }
                if ui.button("🏦 Banking & Reconciliation (BRS)").clicked() {
                    self.navigate(Screen::Banking);
                    ui.close_menu();
                }
                if ui.button("🛡 Edit Log (MCA Audit Trail)").clicked() {
                    self.navigate(Screen::EditLog);
                    ui.close_menu();
                }
            });

            ui.menu_button("ERP", |ui| {
                ui.menu_button("Parity & Compliance Hubs", |ui| {
                    if ui.button("📊 Accounting (Classes, Scenarios, Columnar, Sch III)").clicked() {
                        self.navigate(Screen::ParityAccounting);
                        ui.close_menu();
                    }
                    if ui.button("📦 Inventory (Valuation, Ageing, Price Lists)").clicked() {
                        self.navigate(Screen::ParityInventory);
                        ui.close_menu();
                    }
                    if ui.button("🧾 GST, IMS & Joint Cancellation").clicked() {
                        self.navigate(Screen::ParityGstCompliance);
                        ui.close_menu();
                    }
                    if ui.button("🏦 Banking Batches, Cheque Print & TDS FVU").clicked() {
                        self.navigate(Screen::ParityBankingStatutory);
                        ui.close_menu();
                    }
                    if ui.button("🛠 Edit-Log Diff, Cross-Search, Backup & JSON").clicked() {
                        self.navigate(Screen::ParityToolsAndExchange);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 0: Core Platform", |ui| {
                    if ui.button("👥 Unified Partner Directory (Ctrl+Shift+P)").clicked() {
                        self.navigate(Screen::Partners);
                        ui.close_menu();
                    }
                    if ui.button("📦 Product Catalog & Variants").clicked() {
                        self.navigate(Screen::ProductCatalog);
                        ui.close_menu();
                    }
                    if ui.button("⚙ Sequences & Cron Jobs").clicked() {
                        self.navigate(Screen::SequencesAndCron);
                        ui.close_menu();
                    }
                    if ui.button("🔔 Activity Inbox").clicked() {
                        self.navigate(Screen::ActivityInbox);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 1: Finance & GST", |ui| {
                    if ui.button("🏛️ Fixed Assets & Depreciation").clicked() {
                        self.navigate(Screen::FixedAssets);
                        ui.close_menu();
                    }
                    if ui.button("📆 Deferred Entries & Loans").clicked() {
                        self.navigate(Screen::DeferredEntries);
                        ui.close_menu();
                    }
                    if ui.button("💸 Cash Flow Statement (Ind AS 7)").clicked() {
                        self.navigate(Screen::CashFlowStatement);
                        ui.close_menu();
                    }
                    if ui.button("📊 Analytic Plans, Fiscal Pos. & Terms").clicked() {
                        self.navigate(Screen::AnalyticPlans);
                        ui.close_menu();
                    }
                    if ui.button("🧾 GSTR-2B Reconciliation & Annual GST").clicked() {
                        self.navigate(Screen::Gstr2bReconcile);
                        ui.close_menu();
                    }
                    if ui.button("🚢 Customs Bill of Entry").clicked() {
                        self.navigate(Screen::BillOfEntry);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 2: Inventory & Warehouse", |ui| {
                    if ui.button("🏭 Warehouse Locations & Putaway").clicked() {
                        self.navigate(Screen::WarehouseLocations);
                        ui.close_menu();
                    }
                    if ui.button("📦 Transfer Pickings & Barcode Dock (Ctrl+Shift+I)").clicked() {
                        self.navigate(Screen::TransferPickings);
                        ui.close_menu();
                    }
                    if ui.button("🔁 Reordering Rules & Replenishment").clicked() {
                        self.navigate(Screen::ReorderingRules);
                        ui.close_menu();
                    }
                    if ui.button("⚓ Landed Costs & Valuation").clicked() {
                        self.navigate(Screen::LandedCosts);
                        ui.close_menu();
                    }
                    if ui.button("🔍 Lot & Serial Traceability").clicked() {
                        self.navigate(Screen::TraceabilityReport);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("🧩 Parts, Categories & BOMs").clicked() {
                        self.navigate(Screen::TcInventoryParts);
                        ui.close_menu();
                    }
                    if ui.button("🏷 Bin Stock, Serials & QC").clicked() {
                        self.navigate(Screen::TcInventoryStock);
                        ui.close_menu();
                    }
                    if ui.button("🏗 Build Orders & FEFO").clicked() {
                        self.navigate(Screen::TcInventoryBuilds);
                        ui.close_menu();
                    }
                    if ui.button("📦 Orders, RMA & Transfers").clicked() {
                        self.navigate(Screen::TcInventoryOrders);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 3: Procurement", |ui| {
                    if ui.button("🛒 Purchase RFQs & Orders (Ctrl+Shift+R)").clicked() {
                        self.navigate(Screen::PurchaseRfqs);
                        ui.close_menu();
                    }
                    if ui.button("📜 Purchase Agreements & Tenders").clicked() {
                        self.navigate(Screen::PurchaseAgreements);
                        ui.close_menu();
                    }
                    if ui.button("✅ 3-Way Matching Queue").clicked() {
                        self.navigate(Screen::ThreeWayMatch);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 4: CRM, Sales & POS", |ui| {
                    if ui.button("🎯 CRM Pipeline & Forecast (Ctrl+Shift+L)").clicked() {
                        self.navigate(Screen::CrmPipeline);
                        ui.close_menu();
                    }
                    if ui.button("📑 Sales Quotations & Orders (Ctrl+Shift+Q)").clicked() {
                        self.navigate(Screen::SalesQuotations);
                        ui.close_menu();
                    }
                    if ui.button("🏷 Pricelists, Loyalty & Subscriptions").clicked() {
                        self.navigate(Screen::PricelistsAndLoyalty);
                        ui.close_menu();
                    }
                    if ui.button("🛒 Point of Sale (POS Billing)").clicked() {
                        self.navigate(Screen::PosBilling);
                        ui.close_menu();
                    }
                    if ui.button("🍽 POS Restaurant Floor & KOT").clicked() {
                        self.navigate(Screen::PosRestaurant);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 5: Manufacturing & Maintenance", |ui| {
                    if ui.button("🧩 Bills of Material (Multi-Level)").clicked() {
                        self.navigate(Screen::BillsOfMaterial);
                        ui.close_menu();
                    }
                    if ui.button("⚙ Manufacturing Orders & Shop Floor (Ctrl+Shift+M)").clicked() {
                        self.navigate(Screen::ManufacturingOrders);
                        ui.close_menu();
                    }
                    if ui.button("🏭 Work Centers & OEE Monitor").clicked() {
                        self.navigate(Screen::WorkCenters);
                        ui.close_menu();
                    }
                    if ui.button("🔧 Equipment Maintenance Board").clicked() {
                        self.navigate(Screen::MaintenanceBoard);
                        ui.close_menu();
                    }
                    if ui.button("🛠 Repair Orders & Warranty RMA").clicked() {
                        self.navigate(Screen::RepairOrders);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 6: HR & Workforce", |ui| {
                    if ui.button("🏢 Org Chart & Payslips").clicked() {
                        self.navigate(Screen::OrgChart);
                        ui.close_menu();
                    }
                    if ui.button("🧑‍💼 Recruitment Pipeline").clicked() {
                        self.navigate(Screen::RecruitmentBoard);
                        ui.close_menu();
                    }
                    if ui.button("🌴 Time Off & Leave Calendar (Ctrl+Shift+H)").clicked() {
                        self.navigate(Screen::TimeOffCalendar);
                        ui.close_menu();
                    }
                    if ui.button("🕒 Attendance Kiosk (PIN / Badge)").clicked() {
                        self.navigate(Screen::AttendanceKiosk);
                        ui.close_menu();
                    }
                    if ui.button("💳 Employee Expense Claims").clicked() {
                        self.navigate(Screen::ExpenseClaims);
                        ui.close_menu();
                    }
                    if ui.button("🚚 Fleet Contracts & Alerts").clicked() {
                        self.navigate(Screen::FleetContracts);
                        ui.close_menu();
                    }
                    if ui.button("👤 Payroll & Employees (Ctrl+F4)").clicked() {
                        self.navigate(Screen::Payroll);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 7: Projects & Services", |ui| {
                    if ui.button("📋 Projects & Task Kanban (Ctrl+Shift+K)").clicked() {
                        self.navigate(Screen::ProjectKanban);
                        ui.close_menu();
                    }
                    if ui.button("⏱ Weekly Timesheet Grid").clicked() {
                        self.navigate(Screen::TimesheetGrid);
                        ui.close_menu();
                    }
                    if ui.button("📆 Team Calendar & To-Do").clicked() {
                        self.navigate(Screen::TeamCalendar);
                        ui.close_menu();
                    }
                    if ui.button("🎧 Helpdesk Tickets & SLA").clicked() {
                        self.navigate(Screen::HelpdeskTickets);
                        ui.close_menu();
                    }
                    if ui.button("🚐 Field Service Dispatch").clicked() {
                        self.navigate(Screen::FieldServiceBoard);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("🗂 Portfolio & Work Packages").clicked() {
                        self.navigate(Screen::TcProjectPortfolio);
                        ui.close_menu();
                    }
                    if ui.button("📈 Gantt Chart & Critical Path").clicked() {
                        self.navigate(Screen::TcProjectGantt);
                        ui.close_menu();
                    }
                    if ui.button("🧩 Agile Kanban, Sprints & Meetings").clicked() {
                        self.navigate(Screen::TcProjectBoard);
                        ui.close_menu();
                    }
                    if ui.button("💵 Time, Cost & GST Billing").clicked() {
                        self.navigate(Screen::TcProjectTimeCost);
                        ui.close_menu();
                    }
                });
                ui.menu_button("Phase 8: Email & SMS Marketing", |ui| {
                    if ui.button("📬 Mailing Lists & Segmentation").clicked() {
                        self.navigate(Screen::MailingLists);
                        ui.close_menu();
                    }
                    if ui.button("📧 Email Campaigns & A/B Editor (Ctrl+Shift+E)").clicked() {
                        self.navigate(Screen::EmailCampaigns);
                        ui.close_menu();
                    }
                    if ui.button("📱 SMS Campaigns & DLT Composer").clicked() {
                        self.navigate(Screen::SmsCampaigns);
                        ui.close_menu();
                    }
                    if ui.button("📊 Marketing Campaign Analytics").clicked() {
                        self.navigate(Screen::MarketingAnalytics);
                        ui.close_menu();
                    }
                });
                ui.separator();
                ui.menu_button("⚙ ERP Settings", |ui| {
                    if ui.button("🛡 RBAC, MFA & Record Rules").clicked() {
                        self.navigate(Screen::ErpSettings);
                        ui.close_menu();
                    }
                    if ui.button("🔢 Document Sequences & Cron Jobs").clicked() {
                        self.navigate(Screen::SequencesAndCron);
                        ui.close_menu();
                    }
                    if ui.button("🛡 ERP Compliance (TDS/Budgets/Data Tools)").clicked() {
                        self.navigate(Screen::ErpCompliance);
                        ui.close_menu();
                    }
                    if ui.button("🚚 Logistics, Batches & Multi-Currency").clicked() {
                        self.navigate(Screen::LogisticsErp);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("✨ Load Demo ERP Data (Fill Empty Modules)").clicked() {
                        let comp = self.active_company_mut();
                        let filled = crate::sample_data::ensure_demo_erp_data(comp);
                        self.persist();
                        if filled > 0 {
                            self.set_status(format!("Loaded demo data into {} empty ERP module(s)", filled), false);
                        } else {
                            self.set_status("All ERP modules already contain data", false);
                        }
                        ui.close_menu();
                    }
                });
            });

            ui.menu_button("Tools", |ui| {
                if ui.button("⇄ Switch To / Open Tabs (Ctrl+G)").clicked() {
                    self.show_switch_to = true;
                    self.goto_query.clear();
                    self.switch_to_focus_pending = true;
                    ui.close_menu();
                }
                if ui.button("🪟 Open New Window Instance").clicked() {
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).spawn();
                        self.set_status("Launched a new TCraft window instance", false);
                    }
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("🌐 Remote Access, LAN & Browser Reports").clicked() {
                    self.navigate(Screen::RemoteAccess);
                    ui.close_menu();
                }
                if ui.button("🤖 AI / MCP Server Setup").clicked() {
                    self.navigate(Screen::McpSetup);
                    ui.close_menu();
                }
                if ui.button("🧮 Calculator (Ctrl+N)").clicked() {
                    self.show_calculator = !self.show_calculator;
                    ui.close_menu();
                }
                if ui.button("⚙ Features (F11)").clicked() {
                    self.settings_tab = 1;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("🔒 Security & Audit (F12)").clicked() {
                    self.settings_tab = 2;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
                if ui.button("⌨ Keyboard Shortcuts").clicked() {
                    self.settings_tab = 4;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
            });

            if ui
                .button("🔍 Go To")
                .on_hover_text("Go To any screen, saved view, or ledger in a new tab (Alt+G)")
                .clicked()
            {
                self.show_goto = true;
                self.goto_query.clear();
                self.goto_focus_pending = true;
            }
            if ui
                .button("❓ Help")
                .on_hover_text("Help & CA Guide (F1)")
                .clicked()
            {
                self.navigate(Screen::HelpGuide);
            }

            let mode_icon = if self.ws.theme.dark_mode { "🌙" } else { "☀" };
            ui.menu_button(format!("🎨 {}", mode_icon), |ui| {
                ui.label(
                    RichText::new(format!(
                        "Theme: {} ({})",
                        self.ws.theme.preset.label(),
                        if self.ws.theme.dark_mode { "Dark" } else { "Light" }
                    ))
                    .small()
                    .strong(),
                );
                if ui.checkbox(&mut self.ws.theme.dark_mode, "🌙 Dark Theme").changed() {
                    self.persist();
                    self.set_status(
                        format!(
                            "Switched {} to {} mode",
                            self.ws.theme.preset.label(),
                            if self.ws.theme.dark_mode { "Dark" } else { "Light" }
                        ),
                        false,
                    );
                }
                ui.separator();
                ui.label(RichText::new("Theme Presets (Light / Dark)").small().strong());
                for preset in ThemePreset::all() {
                    let active = self.ws.theme.preset == *preset;
                    ui.horizontal(|ui| {
                        if ui.selectable_label(active, preset.label()).clicked() {
                            let dark = self.ws.theme.dark_mode;
                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, dark);
                            self.persist();
                            self.set_status(
                                format!(
                                    "Applied {} ({})",
                                    preset.label(),
                                    if dark { "Dark" } else { "Light" }
                                ),
                                false,
                            );
                            ui.close_menu();
                        }
                        if ui.small_button("☀").on_hover_text(format!("{} Light", preset.label())).clicked() {
                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, false);
                            self.persist();
                            self.set_status(format!("Applied {} (Light)", preset.label()), false);
                            ui.close_menu();
                        }
                        if ui.small_button("🌙").on_hover_text(format!("{} Dark", preset.label())).clicked() {
                            self.ws.theme = ThemeConfig::from_preset_with_mode(*preset, true);
                            self.persist();
                            self.set_status(format!("Applied {} (Dark)", preset.label()), false);
                            ui.close_menu();
                        }
                    });
                }
                ui.separator();
                ui.label(RichText::new("Display & UI Size").small().strong());
                ui.horizontal(|ui| {
                    ui.label("Font:");
                    if ui.small_button("A-").on_hover_text("Decrease Font Size").clicked() {
                        self.ws.theme.font_scale = (self.ws.theme.font_scale - 0.08).clamp(0.75, 1.60);
                        self.persist();
                    }
                    ui.label(format!("{:.0}px", self.ws.theme.body_font_px()));
                    if ui.small_button("A+").on_hover_text("Increase Font Size").clicked() {
                        self.ws.theme.font_scale = (self.ws.theme.font_scale + 0.08).clamp(0.75, 1.60);
                        self.persist();
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("UI Size:");
                    if ui.small_button(" - ").on_hover_text("Decrease Content/UI Size").clicked() {
                        self.ws.theme.content_scale = (self.ws.theme.content_scale - 0.10).clamp(0.75, 1.50);
                        self.persist();
                    }
                    ui.label(format!("{:.0}%", self.ws.theme.content_scale * 100.0));
                    if ui.small_button(" + ").on_hover_text("Increase Content/UI Size").clicked() {
                        self.ws.theme.content_scale = (self.ws.theme.content_scale + 0.10).clamp(0.75, 1.50);
                        self.persist();
                    }
                });
                ui.horizontal(|ui| {
                    for sp in crate::theme_engine::UiSizePreset::all() {
                        let short = match sp {
                            crate::theme_engine::UiSizePreset::Compact => "S",
                            crate::theme_engine::UiSizePreset::Standard => "M",
                            crate::theme_engine::UiSizePreset::Comfortable => "L",
                            crate::theme_engine::UiSizePreset::Large => "XL",
                            crate::theme_engine::UiSizePreset::ExtraLarge => "2XL",
                        };
                        if ui.small_button(short).on_hover_text(sp.label()).clicked() {
                            self.ws.theme.apply_ui_size_preset(*sp);
                            self.persist();
                            self.set_status(format!("Applied UI Size: {}", sp.label()), false);
                        }
                    }
                });
                ui.separator();
                if ui.button("🛠 Theme & Layout Studio...").clicked() {
                    self.settings_tab = 6;
                    self.navigate(Screen::CompanySettings);
                    ui.close_menu();
                }
            });

            if !self.api_server_url.is_empty() {
                if ui
                    .button(RichText::new("⏹ API").color(Color32::from_rgb(220, 38, 38)))
                    .on_hover_text(format!("Stop Axum server at {}", self.api_server_url))
                    .clicked()
                {
                    self.stop_api_server();
                }
            }
            if !self.mcp_server_url.is_empty() {
                if ui
                    .button(RichText::new("⏹ MCP").color(Color32::from_rgb(220, 38, 38)))
                    .on_hover_text(format!("Stop MCP server at {}/mcp", self.mcp_server_url))
                    .clicked()
                {
                    self.stop_mcp_server();
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(u) = self.current_auth_user().cloned() {
                    if ui
                        .small_button(format!("👤 {} 🔒", u.username))
                        .on_hover_text(format!("Logged in as {} ({}). Click to Lock / Switch User.", u.display_name, u.role.label()))
                        .clicked()
                    {
                        self.logged_in_user_id = None;
                        self.login_password.clear();
                        self.login_error.clear();
                    }
                }
                let comp_name = self.active_company().name.clone();
                let gstin = self.active_company().features.gstin.clone();
                let state_code = self.active_company().state_code.clone();
                egui::ComboBox::from_id_salt("company_switcher")
                    .selected_text(RichText::new(format!("🏢 {}", comp_name)).strong())
                    .show_ui(ui, |ui| {
                        let list: Vec<(String, String)> = self
                            .ws
                            .companies
                            .iter()
                            .map(|c| (c.id.clone(), c.name.clone()))
                            .collect();
                        for (cid, cname) in list {
                            let sel = self.ws.active_company_id == cid;
                            if ui.selectable_label(sel, cname).clicked() {
                                self.ws.active_company_id = cid;
                                self.reset_draft_voucher(self.draft_voucher.voucher_type);
                            }
                        }
                    });
                let gst_text = if gstin.trim().is_empty() {
                    format!("Unregistered ({})", state_code)
                } else {
                    format!("GSTIN: {} ({})", gstin.trim(), state_code)
                };
                ui.add(
                    egui::Label::new(
                        RichText::new(gst_text)
                            .size(12.5)
                            .monospace()
                            .strong()
                            .color(ui.visuals().text_color()),
                    )
                    .extend(),
                )
                .on_hover_text(format!(
                    "GSTIN: {} (State Code: {})",
                    if gstin.trim().is_empty() { "Unregistered" } else { gstin.trim() },
                    state_code
                ));
            });
        });
        ui.add_space(5.0);
    }

    pub(super) fn draw_right_bar(&mut self, ui: &mut Ui) {
        let pal = self.palette(ui);
        ui.add_space(6.0);
        ui.label(
            RichText::new("SHORTCUTS")
                .small()
                .strong()
                .color(Color32::from_rgb(100, 116, 139)),
        );
        ui.separator();

        let btn_w = (ui.available_width() - 10.0).max(148.0);
        let btn_size = Vec2::new(btn_w, pal.button_height);
        egui::ScrollArea::vertical()
            .id_salt("shortcut_bar_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
        if ui.add_sized(btn_size, egui::Button::new("🏠 Gateway")).clicked() {
            self.navigate(Screen::Gateway);
        }
        if ui.add_sized(btn_size, egui::Button::new("F3: Switch Company")).clicked() {
            let cur = self
                .ws
                .companies
                .iter()
                .position(|c| c.id == self.ws.active_company_id)
                .unwrap_or(0);
            let next = (cur + 1) % self.ws.companies.len();
            self.ws.active_company_id = self.ws.companies[next].id.clone();
        }
        ui.separator();
        ui.label(RichText::new("Vouchers").small().strong());
        let quick_vouchers = [
            (VoucherType::Contra, "F4: Contra"),
            (VoucherType::Payment, "F5: Payment"),
            (VoucherType::Receipt, "F6: Receipt"),
            (VoucherType::Journal, "F7: Journal"),
            (VoucherType::Sales, "F8: Sales (Tax Inv)"),
            (VoucherType::Purchase, "F9: Purchase"),
            (VoucherType::CreditNote, "Alt+F6: Credit Note"),
            (VoucherType::DebitNote, "Alt+F5: Debit Note"),
        ];
        for (vt, label) in quick_vouchers {
            let active = self.screen == Screen::VoucherEntry && self.draft_voucher.voucher_type == vt;
            if ui
                .add_sized(btn_size, egui::Button::new(label).selected(active))
                .clicked()
            {
                self.reset_draft_voucher(vt);
                self.navigate(Screen::VoucherEntry);
            }
        }
        if ui.add_sized(btn_size, egui::Button::new("F10: Other Vouchers")).clicked() {
            self.show_other_vouchers = true;
        }
        if ui
            .add_sized(
                btn_size,
                egui::Button::new("🛒 POS Billing").selected(self.screen == Screen::PosBilling),
            )
            .clicked()
        {
            self.navigate(Screen::PosBilling);
        }
        if ui
            .add_sized(
                btn_size,
                egui::Button::new("🌐 Remote & LAN").selected(self.screen == Screen::RemoteAccess),
            )
            .clicked()
        {
            self.navigate(Screen::RemoteAccess);
        }
        ui.separator();
        if ui.add_sized(btn_size, egui::Button::new("F11: Features")).clicked() {
            self.settings_tab = 1;
            self.navigate(Screen::CompanySettings);
        }
        if ui.add_sized(btn_size, egui::Button::new("F12: Security / Audit")).clicked() {
            self.settings_tab = 2;
            self.navigate(Screen::CompanySettings);
        }
        if ui.add_sized(btn_size, egui::Button::new("Ctrl+N: Calculator")).clicked() {
            self.show_calculator = !self.show_calculator;
        }
            });
    }

    pub(super) fn draw_horizontal_shortcut_bar(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("🏠 Gateway").clicked() {
                self.navigate(Screen::Gateway);
            }
            for (vt, label) in [
                (VoucherType::Contra, "F4: Contra"),
                (VoucherType::Payment, "F5: Payment"),
                (VoucherType::Receipt, "F6: Receipt"),
                (VoucherType::Journal, "F7: Journal"),
                (VoucherType::Sales, "F8: Sales"),
                (VoucherType::Purchase, "F9: Purchase"),
            ] {
                let active = self.screen == Screen::VoucherEntry && self.draft_voucher.voucher_type == vt;
                if ui.selectable_label(active, label).clicked() {
                    self.reset_draft_voucher(vt);
                    self.navigate(Screen::VoucherEntry);
                }
            }
            if ui.button("🛒 POS").clicked() {
                self.navigate(Screen::PosBilling);
            }
            if ui.button("F11: Features").clicked() {
                self.settings_tab = 1;
                self.navigate(Screen::CompanySettings);
            }
            if ui.button("🎨 Theme Studio").clicked() {
                self.settings_tab = 6;
                self.navigate(Screen::CompanySettings);
            }
            if ui.button("Ctrl+N: Calc").clicked() {
                self.show_calculator = !self.show_calculator;
            }
        });
    }

    pub(super) fn draw_gateway(&mut self, ui: &mut Ui) {
        let fin = self.cached_financial_summary(self.include_post_dated);
        let gst_p = self.gst_period.clone();
        let gstr3b = self.cached_gstr3b_summary(&gst_p);
        let comp = self.active_company().clone();
        let gst_payable = round2(
            gstr3b.net_payable_cgst
                + gstr3b.net_payable_sgst
                + gstr3b.net_payable_igst
                + gstr3b.net_payable_cess,
        );
        let card_bg = self.ws.theme.card_c32();
        let primary_col = self.ws.theme.primary_c32();
        let muted_col = self.ws.theme.muted_text_c32();
        let sections = self.ws.theme.gateway_sections.clone();
        let kpi_order = self.ws.theme.kpi_order.clone();
        let hidden_kpis = self.ws.theme.hidden_kpis.clone();
        let swap_cols = self.ws.theme.swap_menu_columns;

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new(format!("Gateway of TCraft — {}", comp.name)).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("🎨 Customize Theme & Layout").clicked() {
                    self.settings_tab = 6;
                    self.navigate(Screen::CompanySettings);
                }
            });
        });
        ui.label(
            RichText::new(format!(
                "FY from {}  |  State: {} ({})  |  GSTIN: {}  |  UPI: {}",
                comp.financial_year_start,
                comp.state,
                comp.state_code,
                comp.features.gstin,
                comp.bank_accounts
                    .first()
                    .map(|b| b.upi_id.as_str())
                    .unwrap_or("Not Configured")
            ))
            .color(muted_col),
        );
        ui.add_space(10.0);

        for section in sections {
            match section {
                GatewaySection::KpiStrip => {
                    let visible_kpis: Vec<KpiTileKind> = kpi_order
                        .iter()
                        .copied()
                        .filter(|k| !hidden_kpis.contains(k))
                        .collect();
                    if !visible_kpis.is_empty() {
                        ui.columns(visible_kpis.len(), |cols| {
                            for (idx, kind) in visible_kpis.iter().enumerate() {
                                let (title, val, color) = match kind {
                                    KpiTileKind::SalesTurnover => (
                                        "Sales Turnover",
                                        format!("₹ {:.2}", fin.sales_total),
                                        primary_col,
                                    ),
                                    KpiTileKind::NetProfit => (
                                        "Net Profit",
                                        format!("₹ {:.2}", fin.net_profit),
                                        Color32::from_rgb(21, 128, 61),
                                    ),
                                    KpiTileKind::CashAndBank => (
                                        "Cash & Bank",
                                        format!("₹ {:.2}", fin.cash_and_bank),
                                        Color32::from_rgb(30, 64, 175),
                                    ),
                                    KpiTileKind::NetGstPayable => (
                                        "Net GST Payable",
                                        format!("₹ {:.2}", gst_payable),
                                        Color32::from_rgb(180, 83, 9),
                                    ),
                                };
                                Self::kpi_card(&mut cols[idx], title, val, color);
                            }
                        });
                        ui.add_space(12.0);
                    }
                }
                GatewaySection::MenuColumns => {
                    let draw_masters_col = |this: &mut Self, ui: &mut Ui| {
                        egui::Frame::group(ui.style())
                            .fill(card_bg)
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new("MASTERS & TRANSACTIONS").strong().color(primary_col));
                                ui.separator();
                                if ui.button("📒 Create / View Masters (Ledgers, Stock, HSN, Units)").clicked() {
                                    this.navigate(Screen::Masters);
                                }
                                if ui.button("🧾 Vouchers — Sales (F8), Purchase (F9), Receipt (F6), Payment (F5)").clicked() {
                                    this.reset_draft_voucher(VoucherType::Sales);
                                    this.navigate(Screen::VoucherEntry);
                                }
                                if ui.button("📅 Day Book (All Vouchers & Edit/Delete)").clicked() {
                                    this.navigate(Screen::DayBook);
                                }
                                if ui.button("🛒 Point of Sale (POS Billing & UPI Checkout)").clicked() {
                                    this.navigate(Screen::PosBilling);
                                }
                                if ui.button("🌐 Remote Access, LAN Sync & Browser Reports").clicked() {
                                    this.navigate(Screen::RemoteAccess);
                                }
                                if ui.button("🖨 Invoice PDF Export & UPI QR Code Templates").clicked() {
                                    this.navigate(Screen::InvoicePreview);
                                }
                                if ui.button("🏦 Banking & Bank Reconciliation (BRS)").clicked() {
                                    this.navigate(Screen::Banking);
                                }
                                if ui.button("📄 Bill-wise Outstanding & Aging (Receivables / Payables)").clicked() {
                                    this.navigate(Screen::BillOutstanding);
                                }
                                if ui.button("📑 Ledger Statement (Account Ledger)").clicked() {
                                    if this.stmt_ledger_id.is_empty() {
                                        if let Some(first) = comp.ledgers.first() {
                                            this.stmt_ledger_id = first.id.clone();
                                        }
                                    }
                                    this.navigate(Screen::LedgerStatement);
                                }
                                if ui.button("⚙ Company Settings, Bank Accounts & UPI Setup").clicked() {
                                    this.settings_tab = 3;
                                    this.navigate(Screen::CompanySettings);
                                }
                            });
                    };
                    let draw_reports_col = |this: &mut Self, ui: &mut Ui| {
                        egui::Frame::group(ui.style())
                            .fill(card_bg)
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.label(RichText::new("FINANCIAL & GST STATUTORY REPORTS").strong().color(primary_col));
                                ui.separator();
                                if ui.button("📊 Balance Sheet").clicked() {
                                    this.navigate(Screen::BalanceSheet);
                                }
                                if ui.button("📈 Profit & Loss A/c").clicked() {
                                    this.navigate(Screen::ProfitAndLoss);
                                }
                                if ui.button("⚖ Trial Balance").clicked() {
                                    this.navigate(Screen::TrialBalance);
                                }
                                if ui.button("📦 Stock Summary (Closing Qty & Value)").clicked() {
                                    this.navigate(Screen::StockSummary);
                                }
                                if ui.button("🇮🇳 GST Reports (GSTR-1, GSTR-3B, HSN, e-Invoice)").clicked() {
                                    this.navigate(Screen::GstReturns);
                                }
                                if ui.button("🔍 GSTR-2B Reconcile & Composition / RCM").clicked() {
                                    this.navigate(Screen::Gstr2bReconcile);
                                }
                                if ui.button("🧾 GST Portal JSON, IMS & Joint Cancel").clicked() {
                                    this.navigate(Screen::ParityGstCompliance);
                                }
                                if ui.button("🧮 Accounting Hub (Classes, Scenarios, Sch III, Cost, Forex)").clicked() {
                                    this.navigate(Screen::ParityAccounting);
                                }
                                if ui.button("💳 Bank Batches, CTS Cheque & TDS FVU").clicked() {
                                    this.navigate(Screen::ParityBankingStatutory);
                                }
                                if ui.button("📐 Ratio Analysis & Group Company Consolidation").clicked() {
                                    this.navigate(Screen::RatioAnalysis);
                                }
                                if ui.button("📊 Visual Analytics & Charts (Ind AS / TCraft)").clicked() {
                                    this.navigate(Screen::AnalyticsCharts);
                                }
                                if ui.button("🛡 Edit Log (MCA Audit Trail)").clicked() {
                                    this.navigate(Screen::EditLog);
                                }
                                if ui.button("📋 Yearly / Quarterly Audit Prep (Ind AS)").clicked() {
                                    this.navigate(Screen::AuditPrep);
                                }
                            });
                    };

                    ui.columns(2, |cols| {
                        if swap_cols {
                            draw_reports_col(self, &mut cols[0]);
                            draw_masters_col(self, &mut cols[1]);
                        } else {
                            draw_masters_col(self, &mut cols[0]);
                            draw_reports_col(self, &mut cols[1]);
                        }
                    });
                    ui.add_space(10.0);
                }
                GatewaySection::QuickExport => {
                    if ui.button("📥 Export Complete Financial & GST Report (PDF)").clicked() {
                        let gstr1 = compute_gstr1(&comp, &self.gst_period);
                        let out_path = PathBuf::from(&self.export_dir).join("TCraft_Financial_Report.pdf");
                        match export_financial_report_pdf(&out_path, &comp, &fin, &gstr1, &gstr3b) {
                            Ok(()) => self.set_status(format!("Exported PDF to {}", out_path.display()), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                    ui.add_space(6.0);
                }
            }
        }
    }

    pub(super) fn kpi_card(ui: &mut Ui, title: &str, value: String, color: Color32) {
        let card_bg = ui.visuals().window_fill;
        let muted_col = if ui.visuals().dark_mode {
            Color32::from_rgb(156, 163, 175)
        } else {
            Color32::from_rgb(100, 116, 139)
        };
        egui::Frame::group(ui.style())
            .fill(card_bg)
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(title).small().color(muted_col));
                ui.label(RichText::new(value).size(18.0).strong().color(color));
            });
    }

}
