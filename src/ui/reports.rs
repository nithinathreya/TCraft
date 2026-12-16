use super::*;

impl TCraftApp {
    pub(super) fn draw_balance_sheet(&mut self, ui: &mut Ui) {
        let fin = self.cached_financial_summary(self.include_post_dated);
        let comp_snapshot = self.active_company().clone();
        ui.horizontal(|ui| {
            ui.heading("Balance Sheet");
            ui.checkbox(&mut self.include_post_dated, "Include Post-Dated Vouchers");
            ui.selectable_value(&mut self.bs_vertical_format, false, "Horizontal (T-Format)");
            ui.selectable_value(&mut self.bs_vertical_format, true, "Vertical (Schedule III)");
            if ui.button("📲 Share on WhatsApp").clicked() {
                let msg = build_whatsapp_report_summary(
                    &comp_snapshot,
                    "Balance Sheet Summary",
                    &[
                        ("Total Liabilities & Equity", format!("₹ {:.2}", fin.total_liabilities)),
                        ("Total Assets", format!("₹ {:.2}", fin.total_assets)),
                        ("Net Profit", format!("₹ {:.2}", fin.net_profit)),
                        ("Cash & Bank", format!("₹ {:.2}", fin.cash_and_bank)),
                    ],
                );
                let url = build_whatsapp_wa_me_url(&self.wa_phone, &self.ws.whatsapp.default_country_code, &msg);
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        });
        self.draw_saved_views_bar(ui);
        ui.separator();

        if !self.bs_vertical_format {
            ui.columns(2, |cols| {
                egui::Frame::group(cols[0].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[0], |ui| {
                    ui.label(RichText::new("LIABILITIES").strong());
                    ui.separator();
                    for lb in &fin.trial_balance {
                        if lb.nature == GroupNature::Liabilities && (lb.closing_cr - lb.closing_dr).abs() > dec(0.01) {
                            ui.horizontal(|ui| {
                                ui.label(&lb.ledger_name);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(format!("₹ {:.2}", lb.closing_cr - lb.closing_dr));
                                });
                            });
                        }
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Profit & Loss A/c").strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("₹ {:.2}", fin.net_profit)).strong());
                        });
                    });
                    ui.separator();
                    ui.label(RichText::new(format!("Total Liabilities: ₹ {:.2}", fin.total_liabilities)).strong());
                });

                egui::Frame::group(cols[1].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[1], |ui| {
                    ui.label(RichText::new("ASSETS").strong());
                    ui.separator();
                    for lb in &fin.trial_balance {
                        if lb.nature == GroupNature::Assets && (lb.closing_dr - lb.closing_cr).abs() > dec(0.01) {
                            ui.horizontal(|ui| {
                                ui.label(&lb.ledger_name);
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(format!("₹ {:.2}", lb.closing_dr - lb.closing_cr));
                                });
                            });
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Closing Stock-in-Hand").strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("₹ {:.2}", fin.closing_stock_value)).strong());
                        });
                    });
                    ui.separator();
                    ui.label(RichText::new(format!("Total Assets: ₹ {:.2}", fin.total_assets)).strong());
                });
            });
        } else {
            egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(12.0).show(ui, |ui| {
                ui.label(RichText::new("I. EQUITY AND LIABILITIES (Schedule III Vertical Format)").strong().color(Color32::from_rgb(14, 92, 148)));
                ui.separator();
                for lb in &fin.trial_balance {
                    if lb.nature == GroupNature::Liabilities && (lb.closing_cr - lb.closing_dr).abs() > dec(0.01) {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", lb.ledger_name, lb.group));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("₹ {:.2}", lb.closing_cr - lb.closing_dr));
                            });
                        });
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Surplus — Profit & Loss A/c").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("₹ {:.2}", fin.net_profit)).strong());
                    });
                });
                ui.separator();
                ui.label(RichText::new(format!("TOTAL EQUITY & LIABILITIES: ₹ {:.2}", fin.total_liabilities)).strong());
                ui.add_space(12.0);
                ui.label(RichText::new("II. ASSETS").strong().color(Color32::from_rgb(14, 92, 148)));
                ui.separator();
                for lb in &fin.trial_balance {
                    if lb.nature == GroupNature::Assets && (lb.closing_dr - lb.closing_cr).abs() > dec(0.01) {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", lb.ledger_name, lb.group));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("₹ {:.2}", lb.closing_dr - lb.closing_cr));
                            });
                        });
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Inventories (Closing Stock-in-Hand)").strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("₹ {:.2}", fin.closing_stock_value)).strong());
                    });
                });
                ui.separator();
                ui.label(RichText::new(format!("TOTAL ASSETS: ₹ {:.2}", fin.total_assets)).strong());
            });
        }
    }

    pub(super) fn draw_profit_loss(&mut self, ui: &mut Ui) {
        let fin = self.cached_financial_summary(self.include_post_dated);
        let comp_snapshot = self.active_company().clone();
        ui.horizontal(|ui| {
            ui.heading("Profit & Loss A/c (Trading & Income Statement)");
            if ui.button("📲 Share on WhatsApp").clicked() {
                let msg = build_whatsapp_report_summary(
                    &comp_snapshot,
                    "Profit & Loss Summary",
                    &[
                        ("Sales Turnover", format!("₹ {:.2}", fin.sales_total)),
                        ("Purchases", format!("₹ {:.2}", fin.purchase_total)),
                        ("Gross Profit", format!("₹ {:.2}", fin.gross_profit)),
                        ("Net Profit", format!("₹ {:.2}", fin.net_profit)),
                    ],
                );
                let url = build_whatsapp_wa_me_url(&self.wa_phone, &self.ws.whatsapp.default_country_code, &msg);
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        });
        self.draw_saved_views_bar(ui);
        ui.separator();
        ui.columns(2, |cols| {
            egui::Frame::group(cols[0].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[0], |ui| {
                ui.label(RichText::new("DR — EXPENSES & OPENING STOCK").strong());
                ui.separator();
                ui.label(format!("Opening Stock: ₹ {:.2}", fin.opening_stock_value));
                for lb in &fin.trial_balance {
                    if lb.nature == GroupNature::Expenses && (lb.closing_dr - lb.closing_cr).abs() > dec(0.01) {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", lb.ledger_name, lb.group));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("₹ {:.2}", lb.closing_dr - lb.closing_cr));
                            });
                        });
                    }
                }
                ui.separator();
                ui.label(format!("Purchase Accounts: ₹ {:.2}", fin.purchase_total));
                ui.label(format!("Direct Expenses: ₹ {:.2}", fin.direct_expense));
                ui.label(format!("Indirect Expenses: ₹ {:.2}", fin.indirect_expense));
            });

            egui::Frame::group(cols[1].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[1], |ui| {
                ui.label(RichText::new("CR — INCOMES & CLOSING STOCK").strong());
                ui.separator();
                for lb in &fin.trial_balance {
                    if lb.nature == GroupNature::Income && (lb.closing_cr - lb.closing_dr).abs() > dec(0.01) {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({})", lb.ledger_name, lb.group));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(format!("₹ {:.2}", lb.closing_cr - lb.closing_dr));
                            });
                        });
                    }
                }
                ui.label(format!("Closing Stock: ₹ {:.2}", fin.closing_stock_value));
                ui.separator();
                ui.label(format!("Sales Accounts: ₹ {:.2}", fin.sales_total));
                ui.label(format!("Direct Incomes: ₹ {:.2}", fin.direct_income));
                ui.label(format!("Indirect Incomes: ₹ {:.2}", fin.indirect_income));
            });
        });
        ui.add_space(8.0);
        egui::Frame::group(ui.style()).fill(Color32::WHITE).inner_margin(10.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Gross Profit: ₹ {:.2}", fin.gross_profit)).strong().size(14.0));
                ui.add_space(24.0);
                ui.label(RichText::new(format!("Net Profit: ₹ {:.2}", fin.net_profit)).strong().size(16.0).color(Color32::from_rgb(21, 128, 61)));
            });
        });
    }

    pub(super) fn draw_trial_balance(&mut self, ui: &mut Ui) {
        ui.heading("Trial Balance");
        self.draw_saved_views_bar(ui);
        let fin = self.cached_financial_summary(self.include_post_dated);
        ui.separator();
        ui.horizontal(|ui| {
            ui.add_sized([220.0, 20.0], egui::Label::new(RichText::new("Particulars").strong()));
            ui.add_sized([160.0, 20.0], egui::Label::new(RichText::new("Group").strong()));
            ui.add_sized([105.0, 20.0], egui::Label::new(RichText::new("Opening Dr").strong()));
            ui.add_sized([105.0, 20.0], egui::Label::new(RichText::new("Opening Cr").strong()));
            ui.add_sized([105.0, 20.0], egui::Label::new(RichText::new("Closing Dr").strong()));
            ui.add_sized([105.0, 20.0], egui::Label::new(RichText::new("Closing Cr").strong()));
        });
        ui.separator();
        let row_height = 22.0;
        egui::ScrollArea::vertical()
            .id_salt("tb_virtual_scroll")
            .max_height(460.0)
            .show_rows(ui, row_height, fin.trial_balance.len(), |ui, row_range| {
                for idx in row_range {
                    let lb = &fin.trial_balance[idx];
                    ui.horizontal(|ui| {
                        ui.add_sized([220.0, row_height], egui::Label::new(&lb.ledger_name).truncate());
                        ui.add_sized([160.0, row_height], egui::Label::new(&lb.group).truncate());
                        ui.add_sized([105.0, row_height], egui::Label::new(format!("{:.2}", lb.opening_dr)));
                        ui.add_sized([105.0, row_height], egui::Label::new(format!("{:.2}", lb.opening_cr)));
                        ui.add_sized([105.0, row_height], egui::Label::new(format!("{:.2}", lb.closing_dr)));
                        ui.add_sized([105.0, row_height], egui::Label::new(format!("{:.2}", lb.closing_cr)));
                    });
                }
            });
        ui.separator();
        ui.horizontal(|ui| {
            ui.add_sized([220.0, 22.0], egui::Label::new(RichText::new("Grand Total").strong()));
            ui.add_sized([160.0, 22.0], egui::Label::new(""));
            ui.add_sized([105.0, 22.0], egui::Label::new(RichText::new(format!("{:.2}", fin.total_opening_dr)).strong()));
            ui.add_sized([105.0, 22.0], egui::Label::new(RichText::new(format!("{:.2}", fin.total_opening_cr)).strong()));
            ui.add_sized([105.0, 22.0], egui::Label::new(RichText::new(format!("{:.2}", fin.total_closing_dr)).strong()));
            ui.add_sized([105.0, 22.0], egui::Label::new(RichText::new(format!("{:.2}", fin.total_closing_cr)).strong()));
        });
    }

    pub(super) fn draw_stock_summary(&mut self, ui: &mut Ui) {
        let fin = self.cached_financial_summary(self.include_post_dated);
        ui.heading("Stock Summary");
        ui.separator();
        egui::Grid::new("ss_grid").striped(true).num_columns(7).spacing([14.0, 5.0]).show(ui, |ui| {
            ui.label(RichText::new("Stock Item").strong());
            ui.label(RichText::new("HSN/SAC").strong());
            ui.label(RichText::new("Opening").strong());
            ui.label(RichText::new("Inwards").strong());
            ui.label(RichText::new("Outwards").strong());
            ui.label(RichText::new("Closing Qty").strong());
            ui.label(RichText::new("Closing Value (₹)").strong());
            ui.end_row();
            for r in &fin.stock_summary {
                ui.label(&r.name);
                ui.label(&r.hsn_sac);
                ui.label(format!("{:.1} {}", r.opening_qty, r.unit));
                ui.label(format!("{:.1}", r.inward_qty));
                ui.label(format!("{:.1}", r.outward_qty));
                ui.label(RichText::new(format!("{:.1} {}", r.closing_qty, r.unit)).strong());
                ui.label(RichText::new(format!("{:.2}", r.closing_value)).strong());
                ui.end_row();
            }
        });
    }

    pub(super) fn draw_ratio_analysis(&mut self, ui: &mut Ui) {
        let fin = self.cached_financial_summary(self.include_post_dated);
        let comp_name = self.active_company().name.clone();
        let r = compute_ratio_analysis(&fin);
        let card_bg = self.ws.theme.card_c32();
        let primary_col = self.ws.theme.primary_c32();
        ui.heading("Ratio Analysis — All 25 Financial Ratios (ICAI / Ind AS)");
        ui.separator();

        ui.columns(2, |cols| {
            egui::Frame::group(cols[0].style()).fill(card_bg).inner_margin(12.0).show(&mut cols[0], |ui| {
                ui.label(RichText::new("PRINCIPAL GROUPS").strong().color(primary_col));
                ui.separator();
                ui.label(format!("Working Capital: ₹ {:.2}", r.working_capital));
                ui.label(format!("Cash-in-Hand & Bank Balances: ₹ {:.2}", fin.cash_and_bank));
                ui.label(format!("Sundry Debtors (Receivables): ₹ {:.2}", fin.debtors_total));
                ui.label(format!("Sundry Creditors (Payables): ₹ {:.2}", fin.creditors_total));
                ui.label(format!("Closing Stock (Inventory): ₹ {:.2}", fin.closing_stock_value));
                ui.label(format!("Sales Accounts (Turnover): ₹ {:.2}", fin.sales_total));
                ui.label(format!("Purchase Accounts: ₹ {:.2}", fin.purchase_total));
                ui.label(format!("Cost of Goods Sold (COGS): ₹ {:.2}", r.cogs));
                ui.label(format!("Fixed Assets: ₹ {:.2}", r.fixed_assets));
                ui.label(format!("Capital / Equity: ₹ {:.2}", fin.capital_total));
                ui.label(format!("Total Debt (Borrowings): ₹ {:.2}", fin.total_debt));
                ui.label(format!("Capital Employed: ₹ {:.2}", r.capital_employed));
                ui.label(format!("Total Assets: ₹ {:.2}", fin.total_assets));
                ui.label(format!("Total Liabilities: ₹ {:.2}", fin.total_liabilities));
            });

            cols[1].vertical(|ui| {
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("LIQUIDITY RATIOS (1–4)").strong().color(primary_col));
                    ui.separator();
                    ui.label(format!("1. Current Ratio: {:.2} : 1  (Benchmark 2.00 : 1)", r.current_ratio));
                    ui.label(format!("2. Quick / Acid-Test Ratio: {:.2} : 1  (Benchmark 1.00 : 1)", r.quick_ratio));
                    ui.label(format!("3. Cash / Absolute Liquidity Ratio: {:.2} : 1  (Benchmark 0.50 : 1)", r.cash_ratio));
                    ui.label(format!("4. Net Working Capital to Total Assets: {:.2}%", r.net_working_capital_pct));
                });
                ui.add_space(6.0);
                egui::Frame::group(ui.style()).fill(card_bg).inner_margin(10.0).show(ui, |ui| {
                    ui.label(RichText::new("SOLVENCY & LEVERAGE RATIOS (5–8)").strong().color(primary_col));
                    ui.separator();
                    ui.label(format!("5. Debt-to-Equity Ratio: {:.2} : 1  (Benchmark <= 2.00 : 1)", r.debt_to_equity));
                    ui.label(format!("6. Debt-to-Assets Ratio: {:.2} : 1", r.debt_to_assets));
                    ui.label(format!("7. Proprietary / Equity Ratio: {:.2}%", r.proprietary_ratio_pct));
                    ui.label(format!("8. Debtors / Creditors Ratio: {:.2} : 1", r.debtors_to_creditors));
                });
            });
        });

        ui.add_space(8.0);
        ui.columns(2, |cols| {
            egui::Frame::group(cols[0].style()).fill(card_bg).inner_margin(12.0).show(&mut cols[0], |ui| {
                ui.label(RichText::new("PROFITABILITY RATIOS (9–15)").strong().color(primary_col));
                ui.separator();
                ui.label(format!("9. Gross Profit %: {:.2}%", r.gross_profit_pct));
                ui.label(format!("10. Operating Profit % (EBIT Margin): {:.2}%", r.operating_profit_pct));
                ui.label(format!("11. Net Profit %: {:.2}%", r.net_profit_pct));
                ui.label(format!("12. Operating Cost Ratio %: {:.2}%", r.operating_cost_pct));
                ui.label(format!("13. Return on Investment (ROI / ROE) %: {:.2}%", r.roi_pct));
                ui.label(format!("14. Return on Assets (ROA) %: {:.2}%", r.roa_pct));
                ui.label(format!("15. Return on Capital Employed (ROCE) %: {:.2}%", r.roce_pct));
            });

            egui::Frame::group(cols[1].style()).fill(card_bg).inner_margin(12.0).show(&mut cols[1], |ui| {
                ui.label(RichText::new("EFFICIENCY, TURNOVER & WORKING CAPITAL CYCLE (16–25)").strong().color(primary_col));
                ui.separator();
                ui.label(format!("16. Working Capital Turnover: {:.2} times", r.working_capital_turnover));
                ui.label(format!("17. Inventory / Stock Turnover: {:.2} times", r.inventory_turnover));
                ui.label(format!("18. Inventory Holding Period: {:.1} days", r.inventory_days));
                ui.label(format!("19. Debtors Turnover (Receivables): {:.2} times", r.debtors_turnover));
                ui.label(format!("20. Receivable Collection Period (DSO): {:.1} days", r.receivable_days));
                ui.label(format!("21. Creditors Turnover (Payables): {:.2} times", r.creditors_turnover));
                ui.label(format!("22. Payable Payment Period (DPO): {:.1} days", r.payable_days));
                ui.label(RichText::new(format!("23. Cash Conversion Cycle: {:.1} days", r.cash_conversion_cycle_days)).strong());
                ui.label(format!("24. Fixed Assets Turnover: {:.2} times", r.fixed_assets_turnover));
                ui.label(format!("25. Total Assets Turnover: {:.2} times", r.total_assets_turnover));
            });
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.button("🏢 View Group Company Consolidation").clicked() {
                self.navigate(Screen::GroupCompany);
            }
            if ui.button("📊 View Visual Analytics Charts").clicked() {
                self.navigate(Screen::AnalyticsCharts);
            }
            if ui.button("📥 Export Ratios Summary (JSON)").clicked() {
                let summary = serde_json::json!({
                    "company": comp_name,
                    "principal_groups": {
                        "working_capital": r.working_capital,
                        "cash_and_bank": fin.cash_and_bank,
                        "debtors": fin.debtors_total,
                        "creditors": fin.creditors_total,
                        "closing_stock": fin.closing_stock_value,
                        "sales": fin.sales_total,
                        "purchases": fin.purchase_total,
                        "cogs": r.cogs,
                        "fixed_assets": r.fixed_assets,
                        "capital": fin.capital_total,
                        "total_debt": fin.total_debt,
                        "capital_employed": r.capital_employed,
                        "total_assets": fin.total_assets,
                        "total_liabilities": fin.total_liabilities,
                    },
                    "ratios": r,
                });
                match export_report_as_json(&summary, "TCraft_Ratio_Analysis", &PathBuf::from(&self.export_dir)) {
                    Ok(p) => self.set_status(format!("Exported JSON to {}", p.display()), false),
                    Err(e) => self.set_status(e, true),
                }
            }
        });
    }

    pub(super) fn draw_gst_returns(&mut self, ui: &mut Ui) {
        let comp = self.active_company().clone();
        ui.heading("Indian GST Compliance — GSTR-1, GSTR-3B & e-Invoice");
        self.draw_saved_views_bar(ui);
        ui.horizontal_wrapped(|ui| {
            ui.label("Return Period Prefix (YYYY-MM or empty for all):");
            let r_gst = ui.add(egui::TextEdit::singleline(&mut self.gst_period).desired_width(100.0));
            if self.tab_first_input_focus_pending {
                r_gst.request_focus();
                self.tab_first_input_focus_pending = false;
            }
            if ui.button("📤 Queue Sales to IMS Sync").clicked() {
                let db_path = sqlite_db_path();
                let mut queued = 0usize;
                for v in &comp.vouchers {
                    if !v.is_cancelled && !v.is_optional && v.voucher_type == VoucherType::Sales {
                        if enqueue_ims_job(&db_path, &comp, v).is_ok() {
                            queued += 1;
                        }
                    }
                }
                self.set_status(format!("Queued {} Sales invoices into SQLite GST/IMS state machine", queued), false);
            }
            if ui.button("🔄 Sync IMS Queue").clicked() {
                let api_url = comp.portals.gst_ims_api_url.clone();
                if let Err(e) = validate_portal_url(&api_url) {
                    self.set_status(format!("Invalid GST IMS API URL: {}", e), true);
                } else if api_url.trim().is_empty() {
                    self.set_status("Set GST/IMS API URL in Company Settings -> Banking & GST Websites", true);
                } else {
                    self.ims_sync_rx = Some(spawn_ims_sync_thread(sqlite_db_path(), api_url.clone(), 2));
                    self.set_status(format!("Syncing GST IMS queue to {}...", api_url), false);
                }
            }
            if !comp.portals.gst_portal_url.trim().is_empty() && ui.button("🔗 Open GST Portal").clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&comp.portals.gst_portal_url));
            }
            if ui.button("⚙ Configure GST Websites").clicked() {
                self.settings_tab = 5;
                self.navigate(Screen::CompanySettings);
            }
        });
        if let Ok(jobs) = list_ims_jobs(&sqlite_db_path()) {
            if !jobs.is_empty() {
                let pending = jobs.iter().filter(|j| j.state == crate::gst_ims::GstImsJobState::Pending || j.state == crate::gst_ims::GstImsJobState::RetryScheduled).count();
                let synced = jobs.iter().filter(|j| j.state == crate::gst_ims::GstImsJobState::Synced).count();
                ui.label(RichText::new(format!("GST/IMS Queue: {} total | {} pending/retry | {} synced", jobs.len(), pending, synced)).small().color(Color32::from_rgb(14, 92, 148)));
            }
        }
        ui.separator();

        let gstr1 = compute_gstr1(&comp, &self.gst_period);
        let gst_p = self.gst_period.clone();
        let gstr3b = self.cached_gstr3b_summary(&gst_p);

        ui.columns(2, |cols| {
            egui::Frame::group(cols[0].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[0], |ui| {
                ui.label(RichText::new("GSTR-1 (Outward Supplies)").strong().size(14.0));
                ui.separator();
                ui.label(format!("B2B Invoices ({}): Taxable ₹ {:.2} | Tax ₹ {:.2}", gstr1.b2b_count, gstr1.b2b_taxable, gstr1.b2b_tax));
                ui.label(format!("B2CL Invoices ({}): Taxable ₹ {:.2} | Tax ₹ {:.2}", gstr1.b2cl_count, gstr1.b2cl_taxable, gstr1.b2cl_tax));
                ui.label(format!("B2CS Invoices ({}): Taxable ₹ {:.2} | Tax ₹ {:.2}", gstr1.b2cs_count, gstr1.b2cs_taxable, gstr1.b2cs_tax));
                ui.label(format!("Credit/Debit Notes ({}): Taxable ₹ {:.2} | Tax ₹ {:.2}", gstr1.cdnr_count, gstr1.cdnr_taxable, gstr1.cdnr_tax));
                if !gstr1.incomplete_vouchers.is_empty() {
                    ui.separator();
                    ui.colored_label(Color32::from_rgb(220, 38, 38), "Incomplete / Mismatched Vouchers:");
                    for err in &gstr1.incomplete_vouchers {
                        ui.label(format!("• {}", err));
                    }
                }
                ui.add_space(6.0);
                if ui.button("Export GSTR-1 JSON").clicked() {
                    let p = PathBuf::from(&self.export_dir).join("GSTR1_export.json");
                    if let Ok(j) = serde_json::to_string_pretty(&gstr1) {
                        match std::fs::write(&p, j) {
                            Ok(()) => self.set_status(format!("Exported GSTR-1 JSON to {}", p.display()), false),
                            Err(e) => self.set_status(format!("Export failed: {}", e), true),
                        }
                    }
                }
            });

            egui::Frame::group(cols[1].style()).fill(Color32::WHITE).inner_margin(10.0).show(&mut cols[1], |ui| {
                ui.label(RichText::new("GSTR-3B (Monthly Tax & ITC Summary)").strong().size(14.0));
                ui.separator();
                ui.label(format!("3.1 Outward Taxable: ₹ {:.2}", gstr3b.outward_taxable));
                ui.label(format!("    IGST: ₹ {:.2} | CGST: ₹ {:.2} | SGST: ₹ {:.2}", gstr3b.outward_igst, gstr3b.outward_cgst, gstr3b.outward_sgst));
                ui.separator();
                ui.label("4. Eligible ITC (Purchases):");
                ui.label(format!("    IGST: ₹ {:.2} | CGST: ₹ {:.2} | SGST: ₹ {:.2}", gstr3b.itc_igst, gstr3b.itc_cgst, gstr3b.itc_sgst));
                ui.separator();
                ui.label(RichText::new("6.1 Net Tax Payable (After ITC):").strong());
                ui.label(
                    RichText::new(format!(
                        "IGST: ₹ {:.2} | CGST: ₹ {:.2} | SGST: ₹ {:.2} | Cess: ₹ {:.2}",
                        gstr3b.net_payable_igst, gstr3b.net_payable_cgst, gstr3b.net_payable_sgst, gstr3b.net_payable_cess
                    ))
                    .strong()
                    .color(Color32::from_rgb(180, 83, 9)),
                );
            });
        });

        ui.add_space(10.0);
        ui.label(RichText::new("HSN-wise Summary of Outward Supplies").strong());
        egui::Grid::new("hsn_grid").striped(true).num_columns(7).spacing([12.0, 4.0]).show(ui, |ui| {
            ui.label(RichText::new("HSN/SAC").strong());
            ui.label(RichText::new("Qty").strong());
            ui.label(RichText::new("GST%").strong());
            ui.label(RichText::new("Taxable").strong());
            ui.label(RichText::new("CGST").strong());
            ui.label(RichText::new("SGST").strong());
            ui.label(RichText::new("IGST").strong());
            ui.end_row();
            for r in &gstr1.hsn_rows {
                ui.label(&r.hsn_sac);
                ui.label(format!("{:.1} {}", r.total_qty, r.uqc));
                ui.label(format!("{:.0}%", r.gst_rate));
                ui.label(format!("{:.2}", r.taxable_value));
                ui.label(format!("{:.2}", r.cgst));
                ui.label(format!("{:.2}", r.sgst));
                ui.label(format!("{:.2}", r.igst));
                ui.end_row();
            }
        });
    }

}
