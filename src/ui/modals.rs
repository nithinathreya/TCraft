use super::*;

impl TCraftApp {
    pub(super) fn draw_goto_modal(&mut self, ctx: &Context) {
        let mut open = self.show_goto;
        let mut close_now = false;
        let mut open_tab_req: Option<(Screen, Option<String>)> = None;
        let mut apply_view_req: Option<SavedReportView> = None;
        let mut ledger_req: Option<String> = None;
        let mut voucher_req: Option<String> = None;

        scrollable_modal(
            ctx,
            "🔍 Go To — Open in New Tab (Alt+G)",
            &mut open,
            egui::Align2::CENTER_TOP,
            [0.0, 54.0],
            430.0,
            420.0,
            |ui| {
                let pal = self.palette(ui);
                let _resp = focused_textbox(
                    ui,
                    &mut self.goto_query,
                    400.0,
                    "Type report, voucher, saved view, or ledger...",
                    &mut self.goto_focus_pending,
                );
                let enter_pressed = ui.input(|i| i.key_pressed(Key::Enter));
                ui.separator();
                let items = [
                    ("Gateway of TCraft", Screen::Gateway),
                    ("Point of Sale (POS Billing)", Screen::PosBilling),
                    ("Remote Access, LAN & Browser Reports", Screen::RemoteAccess),
                    ("Sales Voucher (F8)", Screen::VoucherEntry),
                    ("Day Book (Alt+D)", Screen::DayBook),
                    ("Balance Sheet (Alt+B)", Screen::BalanceSheet),
                    ("Profit & Loss A/c (Alt+P)", Screen::ProfitAndLoss),
                    ("Trial Balance (Alt+T)", Screen::TrialBalance),
                    ("Stock Summary", Screen::StockSummary),
                    ("GSTR-1 / GSTR-3B (GST Returns)", Screen::GstReturns),
                    ("Invoice Preview & PDF / UPI QR", Screen::InvoicePreview),
                    ("Import PDF Invoice -> Journal", Screen::PdfImport),
                    ("Payroll & Employees (Ctrl+F4)", Screen::Payroll),
                    ("AI / MCP Server Setup", Screen::McpSetup),
                    ("Yearly / Quarterly Audit Prep (Ind AS)", Screen::AuditPrep),
                    ("Banking & Reconciliation", Screen::Banking),
                    ("Masters & TCraft XML (Alt+M)", Screen::Masters),
                    ("Company Settings, SQLite & Backup (Alt+K)", Screen::CompanySettings),
                    ("Ratio Analysis (Alt+R)", Screen::RatioAnalysis),
                    ("Visual Analytics & Charts (Alt+V)", Screen::AnalyticsCharts),
                    ("Help & Ind AS Accounting Guide (F1)", Screen::HelpGuide),
                    ("TDS/TCS, Budgets, Interest & Data Tools", Screen::ErpCompliance),
                    ("Logistics ERP (LR, Trips, POD & MIS)", Screen::LogisticsErp),
                    ("Bill-wise Outstanding & Aging (Alt+O)", Screen::BillOutstanding),
                    ("Ledger Statement (Alt+S)", Screen::LedgerStatement),
                    ("Group Company Consolidation", Screen::GroupCompany),
                    ("Edit Log / Audit Trail (Alt+E)", Screen::EditLog),
                ];
                let q = self.goto_query.to_lowercase();
                let mut first_match: Option<Screen> = None;
                let btn_w = 398.0;
                for (label, scr) in items {
                    if q.is_empty() || label.to_lowercase().contains(&q) {
                        if first_match.is_none() {
                            first_match = Some(scr);
                        }
                        if ui.add_sized([btn_w, pal.button_height], egui::Button::new(label)).clicked() {
                            close_now = true;
                            open_tab_req = Some((scr, None));
                            break;
                        }
                    }
                }
                if enter_pressed && open_tab_req.is_none() {
                    if let Some(scr) = first_match {
                        close_now = true;
                        open_tab_req = Some((scr, None));
                    }
                }
                let saved_matches: Vec<SavedReportView> = self
                    .ws
                    .saved_views
                    .iter()
                    .filter(|v| q.is_empty() || v.name.to_lowercase().contains(&q))
                    .cloned()
                    .collect();
                if !saved_matches.is_empty() {
                    ui.separator();
                    ui.label(RichText::new("Saved Report Views").small().strong().color(pal.primary));
                    for sv in saved_matches {
                        if ui
                            .add_sized([btn_w, pal.button_height], egui::Button::new(format!("⭐ {} ({})", sv.name, sv.screen_key)))
                            .clicked()
                        {
                            close_now = true;
                            apply_view_req = Some(sv);
                            break;
                        }
                    }
                }
                if !q.is_empty() {
                    let idx = self.cached_smart_find_index();
                    let hits = idx.search(&q, 6);
                    if !hits.is_empty() {
                        ui.separator();
                        ui.label(RichText::new("SmartFind Results").small().strong().color(pal.primary));
                        for hit in hits {
                            if ui
                                .add_sized(
                                    [btn_w, pal.button_height],
                                    egui::Button::new(format!("[{}] {} — {}", hit.kind.label(), hit.title, hit.subtitle)),
                                )
                                .clicked()
                            {
                                close_now = true;
                                match hit.kind {
                                    SearchEntityKind::Ledger => {
                                        ledger_req = Some(hit.id);
                                        open_tab_req = Some((Screen::LedgerStatement, Some(hit.title)));
                                    }
                                    SearchEntityKind::Voucher => {
                                        voucher_req = Some(hit.id);
                                        open_tab_req = Some((Screen::InvoicePreview, Some(hit.title)));
                                    }
                                    SearchEntityKind::StockItem | SearchEntityKind::Employee => {
                                        open_tab_req = Some((Screen::Masters, Some(hit.title)));
                                    }
                                    SearchEntityKind::Partner => {
                                        self.selected_partner_id = Some(hit.id);
                                        open_tab_req = Some((Screen::Partners, Some(hit.title)));
                                    }
                                    SearchEntityKind::ProductVariant => {
                                        open_tab_req = Some((Screen::ProductCatalog, Some(hit.title)));
                                    }
                                    SearchEntityKind::Activity => {
                                        open_tab_req = Some((Screen::ActivityInbox, Some(hit.title)));
                                    }
                                    SearchEntityKind::FixedAsset => {
                                        open_tab_req = Some((Screen::FixedAssets, Some(hit.title)));
                                    }
                                    SearchEntityKind::BillOfEntry => {
                                        open_tab_req = Some((Screen::BillOfEntry, Some(hit.title)));
                                    }
                                    SearchEntityKind::StockPicking => {
                                        open_tab_req = Some((Screen::TransferPickings, Some(hit.title)));
                                    }
                                    SearchEntityKind::StockLot => {
                                        open_tab_req = Some((Screen::TraceabilityReport, Some(hit.title)));
                                    }
                                    SearchEntityKind::CrmLead => {
                                        open_tab_req = Some((Screen::CrmPipeline, Some(hit.title)));
                                    }
                                    SearchEntityKind::SalesOrder => {
                                        open_tab_req = Some((Screen::SalesQuotations, Some(hit.title)));
                                    }
                                    SearchEntityKind::BillOfMaterial => {
                                        open_tab_req = Some((Screen::BillsOfMaterial, Some(hit.title)));
                                    }
                                    SearchEntityKind::ManufacturingOrder => {
                                        open_tab_req = Some((Screen::ManufacturingOrders, Some(hit.title)));
                                    }
                                    SearchEntityKind::PurchaseOrder => {
                                        open_tab_req = Some((Screen::PurchaseRfqs, Some(hit.title)));
                                    }
                                    SearchEntityKind::HrEmployee => {
                                        open_tab_req = Some((Screen::OrgChart, Some(hit.title)));
                                    }
                                    SearchEntityKind::ExpenseClaim => {
                                        open_tab_req = Some((Screen::ExpenseClaims, Some(hit.title)));
                                    }
                                    SearchEntityKind::ProjectTask => {
                                        open_tab_req = Some((Screen::ProjectKanban, Some(hit.title)));
                                    }
                                    SearchEntityKind::HelpdeskTicket => {
                                        open_tab_req = Some((Screen::HelpdeskTickets, Some(hit.title)));
                                    }
                                    SearchEntityKind::MarketingCampaign => {
                                        open_tab_req = Some((Screen::EmailCampaigns, Some(hit.title)));
                                    }
                                }
                                break;
                            }
                        }
                    }
                }
            },
        );
        self.show_goto = open && !close_now;
        if let Some(lid) = ledger_req {
            self.stmt_ledger_id = lid;
        }
        if let Some(vid) = voucher_req {
            self.preview_voucher_id = Some(vid);
        }
        if let Some((scr, title)) = open_tab_req {
            self.open_in_new_tab(scr, title.as_deref());
        }
        if let Some(sv) = apply_view_req {
            self.apply_saved_view(&sv, true);
        }
    }

    pub(super) fn draw_switch_to_modal(&mut self, ctx: &Context) {
        let mut open = self.show_switch_to;
        let mut close_now = false;
        let mut switch_tab_req: Option<usize> = None;
        let mut nav_req: Option<Screen> = None;

        scrollable_modal(
            ctx,
            "⇄ Switch To — Active Tasks & Screens (Ctrl+G)",
            &mut open,
            egui::Align2::CENTER_TOP,
            [0.0, 54.0],
            430.0,
            400.0,
            |ui| {
                let pal = self.palette(ui);
                let _resp = focused_textbox(
                    ui,
                    &mut self.goto_query,
                    400.0,
                    "Filter open tasks or switch current screen...",
                    &mut self.switch_to_focus_pending,
                );
                let q = self.goto_query.to_lowercase();
                let btn_w = 398.0;
                ui.separator();
                ui.label(RichText::new("Open Multi-Tasking Tabs:").small().strong().color(pal.primary));
                let tabs_snap = self.open_tabs.clone();
                for (idx, tab) in tabs_snap.iter().enumerate() {
                    if q.is_empty() || tab.title.to_lowercase().contains(&q) {
                        let marker = if idx == self.active_tab_idx { "● " } else { "  " };
                        if ui
                            .add_sized([btn_w, pal.button_height], egui::Button::new(format!("{}{}. {}", marker, idx + 1, tab.title)))
                            .clicked()
                        {
                            close_now = true;
                            switch_tab_req = Some(idx);
                            break;
                        }
                    }
                }
                ui.separator();
                ui.label(RichText::new("Switch Current Tab To:").small().strong().color(pal.primary));
                for (label, scr) in [
                    ("Gateway of TCraft", Screen::Gateway),
                    ("Point of Sale (POS Billing)", Screen::PosBilling),
                    ("Sales Voucher (F8)", Screen::VoucherEntry),
                    ("Day Book (Alt+D)", Screen::DayBook),
                    ("Bill-wise Outstanding (Alt+O)", Screen::BillOutstanding),
                    ("Balance Sheet (Alt+B)", Screen::BalanceSheet),
                    ("Profit & Loss A/c (Alt+P)", Screen::ProfitAndLoss),
                    ("Trial Balance (Alt+T)", Screen::TrialBalance),
                    ("GSTR-1 / GSTR-3B", Screen::GstReturns),
                    ("Remote Access & LAN", Screen::RemoteAccess),
                ] {
                    if q.is_empty() || label.to_lowercase().contains(&q) {
                        if ui.add_sized([btn_w, pal.button_height], egui::Button::new(label)).clicked() {
                            close_now = true;
                            nav_req = Some(scr);
                            break;
                        }
                    }
                }
            },
        );
        self.show_switch_to = open && !close_now;
        if let Some(idx) = switch_tab_req {
            self.switch_to_tab(idx);
        }
        if let Some(scr) = nav_req {
            self.navigate(scr);
        }
    }

    pub(super) fn draw_more_details_modal(&mut self, ctx: &Context) {
        let mut open = self.show_more_details;
        let vid = self.draft_voucher.id.clone();
        let vno = self.draft_voucher.voucher_number.clone();
        let mut det = self
            .ws
            .voucher_more_details
            .get(&vid)
            .cloned()
            .unwrap_or_default();

        egui::Window::new(format!("📋 More Details — {} (Ctrl+I)", vno))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label("Add optional / infrequent voucher details without cluttering the main voucher screen:");
                ui.separator();
                egui::Grid::new("more_details_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label("Internal Reference Notes:");
                        let r0 = ui.add(egui::TextEdit::singleline(&mut det.internal_notes).desired_width(240.0));
                        if self.more_details_focus_pending {
                            r0.request_focus();
                            self.more_details_focus_pending = false;
                        }
                        ui.end_row();
                        ui.label("Party Relationship:");
                        ui.add(egui::TextEdit::singleline(&mut det.party_relationship).desired_width(240.0));
                        ui.end_row();
                        ui.label("Contact Person:");
                        ui.add(egui::TextEdit::singleline(&mut det.contact_person).desired_width(240.0));
                        ui.end_row();
                        ui.label("Secondary / Consignee Address:");
                        ui.add(egui::TextEdit::singleline(&mut det.secondary_address).desired_width(240.0));
                        ui.end_row();
                        ui.label("Order Reference No:");
                        ui.add(egui::TextEdit::singleline(&mut det.order_no).desired_width(240.0));
                        ui.end_row();
                        ui.label("Despatch Doc No:");
                        ui.add(egui::TextEdit::singleline(&mut det.despatch_doc_no).desired_width(240.0));
                        ui.end_row();
                        ui.label("Carrier / Agent:");
                        ui.add(egui::TextEdit::singleline(&mut det.carrier_name).desired_width(240.0));
                        ui.end_row();
                        ui.label("Destination:");
                        ui.add(egui::TextEdit::singleline(&mut det.destination).desired_width(240.0));
                        ui.end_row();
                    });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("✔ Apply & Save Details").clicked() {
                        self.ws.voucher_more_details.insert(vid.clone(), det.clone());
                        self.persist();
                        self.set_status(format!("Saved More Details for {}", vno), false);
                        self.show_more_details = false;
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_more_details = false;
                    }
                });
            });

        if open {
            self.ws.voucher_more_details.insert(vid, det);
        } else {
            self.show_more_details = false;
        }
    }

    pub(super) fn draw_save_view_modal(&mut self, ctx: &Context) {
        let mut open = self.show_save_view_modal;
        egui::Window::new("💾 Save Report View")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label("Save current filters, layout format, and date/period configuration:");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.save_view_name)
                        .desired_width(260.0)
                        .hint_text("e.g. Q3 Schedule III Vertical"),
                );
                if self.save_view_focus_pending {
                    resp.request_focus();
                    self.save_view_focus_pending = false;
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("💾 Save View").clicked() && !self.save_view_name.trim().is_empty() {
                        if let Some(key) = self.screen.as_view_key() {
                            let sv = SavedReportView {
                                id: format!("sv_{}", chrono::Utc::now().timestamp_millis()),
                                name: self.save_view_name.trim().to_string(),
                                screen_key: key.to_string(),
                                include_post_dated: self.include_post_dated,
                                detailed_report: self.detailed_report,
                                bs_vertical_format: self.bs_vertical_format,
                                gst_period: self.gst_period.clone(),
                                daybook_filter: self.excel_from_date.clone(),
                                ledger_id: self.stmt_ledger_id.clone(),
                                created_at: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
                            };
                            let nm = sv.name.clone();
                            self.ws.saved_views.push(sv);
                            self.persist();
                            self.set_status(format!("Saved view '{}'", nm), false);
                        }
                        self.show_save_view_modal = false;
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_save_view_modal = false;
                    }
                });
            });
        self.show_save_view_modal = open;
    }

    pub(super) fn draw_hsn_lookup_modal(&mut self, ctx: &Context) {
        let mut open = self.show_hsn_lookup;
        let mut selected_entry: Option<crate::hsn_sac::HsnSacEntry> = None;
        scrollable_modal(
            ctx,
            "🔍 Indian GST HSN / SAC Directory Lookup",
            &mut open,
            egui::Align2::CENTER_CENTER,
            [0.0, 0.0],
            520.0,
            420.0,
            |ui| {
                let pal = self.palette(ui);
                let _r = focused_textbox(
                    ui,
                    &mut self.hsn_lookup_query,
                    480.0,
                    "Search HSN/SAC code or description (e.g. 8471, laptop, audit, GTA)...",
                    &mut self.hsn_lookup_focus_pending,
                );
                ui.separator();
                let matches = search_hsn_sac(&self.hsn_lookup_query);
                let total_matches = matches.len();
                let shown = total_matches.min(150);
                ui.label(
                    RichText::new(format!(
                        "Showing {} of {} matches — type code or description to narrow results",
                        shown, total_matches
                    ))
                    .small()
                    .color(pal.muted),
                );
                for &e in matches.iter().take(150) {
                    let kind = if e.is_service { "SAC" } else { "HSN" };
                    let lbl = format!("[{}] {} — {} ({:.0}% GST, {})", kind, e.code, e.description, e.gst_rate, e.unit);
                    if ui.add_sized([480.0, pal.button_height], egui::Button::new(lbl)).clicked() {
                        selected_entry = Some(*e);
                        break;
                    }
                }
            },
        );
        if let Some(e) = selected_entry {
            if self.hsn_lookup_for_edit {
                self.edit_item_hsn = e.code.to_string();
                self.edit_item_gst = format!("{:.0}", e.gst_rate);
                self.edit_item_unit = e.unit.to_string();
                self.edit_item_is_service = e.is_service;
            } else {
                self.new_item_hsn = e.code.to_string();
                self.new_item_gst = format!("{:.0}", e.gst_rate);
                self.new_item_unit = e.unit.to_string();
            }
            self.set_status(format!("Selected {} {} ({:.0}% GST)", e.code, e.description, e.gst_rate), false);
            self.show_hsn_lookup = false;
        } else {
            self.show_hsn_lookup = open;
        }
    }

    pub(super) fn draw_other_vouchers_modal(&mut self, ctx: &Context) {
        egui::Window::new("All Voucher Types (F10)")
            .collapsible(false)
            .show(ctx, |ui| {
                for vt in VoucherType::all() {
                    if ui
                        .button(format!("{} [{}] — {}", vt.label(), vt.shortcut(), vt.category()))
                        .clicked()
                    {
                        self.reset_draft_voucher(*vt);
                        self.show_other_vouchers = false;
                        self.navigate(Screen::VoucherEntry);
                    }
                }
            });
    }

    pub(super) fn draw_gst_analysis_modal(&mut self, ctx: &Context) {
        egui::Window::new("GST - Tax Analysis (Alt+A)")
            .collapsible(false)
            .show(ctx, |ui| {
                let rows = build_hsn_summary(&self.draft_voucher);
                for r in rows {
                    ui.label(format!(
                        "HSN {} | Taxable: ₹ {:.2} | CGST: ₹ {:.2} | SGST: ₹ {:.2} | IGST: ₹ {:.2}",
                        r.hsn_sac, r.taxable_value, r.cgst, r.sgst, r.igst
                    ));
                }
                if ui.button("Close (Esc)").clicked() {
                    self.show_gst_analysis = false;
                }
            });
    }

    pub(super) fn draw_company_create_modal(&mut self, ctx: &Context) {
        egui::Window::new("Create New Company (Alt+K > Create)")
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Company Name:");
                    ui.add(egui::TextEdit::singleline(&mut self.new_comp_name).desired_width(240.0));
                });
                ui.horizontal(|ui| {
                    ui.label("State:");
                    egui::ComboBox::from_id_salt("nc_state")
                        .selected_text(format!(
                            "{}-{}",
                            INDIAN_STATES[self.new_comp_state_idx].0,
                            INDIAN_STATES[self.new_comp_state_idx].1
                        ))
                        .show_ui(ui, |ui| {
                            for (i, (c, n)) in INDIAN_STATES.iter().enumerate() {
                                if ui.selectable_label(self.new_comp_state_idx == i, format!("{}-{}", c, n)).clicked() {
                                    self.new_comp_state_idx = i;
                                }
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label("GSTIN:");
                    ui.add(egui::TextEdit::singleline(&mut self.new_comp_gstin).desired_width(195.0));
                });
                ui.horizontal(|ui| {
                    if ui.button("Create Company").clicked() && !self.new_comp_name.trim().is_empty() {
                        if let Err(e) = validate_gstin(&self.new_comp_gstin) {
                            self.set_status(e, true);
                        } else {
                            let (sc, sn) = INDIAN_STATES[self.new_comp_state_idx];
                            let cid = format!("comp_{}", chrono::Utc::now().timestamp_millis());
                            let c = create_blank_company(
                                &cid,
                                self.new_comp_name.trim(),
                                sn,
                                sc,
                                &self.new_comp_gstin.trim().to_uppercase(),
                            );
                            self.ws.companies.push(c);
                            self.ws.active_company_id = cid;
                            self.persist();
                            self.new_comp_name.clear();
                            self.new_comp_gstin.clear();
                            self.show_company_create = false;
                            self.set_status("New company created and activated", false);
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_company_create = false;
                    }
                });
            });
    }

    pub(super) fn draw_quick_ledger_modal(&mut self, ctx: &Context) {
        egui::Window::new("Quick Ledger Creation (Alt+C)")
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Ledger Name:");
                    ui.add(egui::TextEdit::singleline(&mut self.new_ledger_name).desired_width(220.0));
                });
                ui.horizontal(|ui| {
                    ui.label("GSTIN:");
                    ui.add(egui::TextEdit::singleline(&mut self.new_ledger_gstin).desired_width(185.0));
                });
                ui.horizontal(|ui| {
                    if ui.button("Create & Select").clicked() && !self.new_ledger_name.trim().is_empty() {
                        let (sc, sn) = INDIAN_STATES[self.new_ledger_state_idx];
                        let lid = format!("l_{}", chrono::Utc::now().timestamp_millis());
                        let l = Ledger {
                            id: lid.clone(),
                            name: self.new_ledger_name.trim().into(),
                            group: "Sundry Debtors".into(),
                            opening_balance: Decimal::ZERO,
                            opening_drcr: DrCr::Dr,
                            gstin: self.new_ledger_gstin.trim().to_uppercase(),
                            state: sn.into(),
                            state_code: sc.into(),
                            pan: String::new(),
                            address: String::new(),
                            phone: String::new(),
                            email: String::new(),
                            credit_limit: Decimal::ZERO,
                            gst_rate: Decimal::ZERO,
                            is_bank_ledger: false,
                            maintain_bill_by_bill: false,
                            default_credit_days: 0,
                        };
                        self.active_company_mut().ledgers.push(l);
                        self.draft_voucher.party_ledger_id = lid;
                        self.persist();
                        self.new_ledger_name.clear();
                        self.show_quick_ledger = false;
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_quick_ledger = false;
                    }
                });
            });
    }

}
