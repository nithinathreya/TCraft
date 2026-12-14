//! Phase 1 Finance, Accounting & India GST Screens:
//! Fixed Assets, Deferred Entries & Loans, Ind AS 7 Cash Flow Statement,
//! Analytic Plans / Fiscal Positions / Payment Terms, GSTR-2B Reconciliation & Annual GST, Bill of Entry.

use super::TCraftApp;
use crate::accounting::{
    compute_cash_flow_statement, post_due_deferred_entries, post_due_depreciation_entries,
    post_due_loan_entries,
};
use crate::gst::{
    compute_cmp08_summary, compute_gstr4_summary, compute_gstr9_summary, reconcile_gstr2b,
};
use crate::models::{dec, next_unique_id, Decimal, Voucher, VoucherType};
use crate::ui_engine::{
    data_table, drag_decimal, empty_state_card, kpi_card, primary_button, status_badge,
    TableColumn, UiPalette, UiTone,
};
use eframe::egui::{self, Context, RichText, Ui};
use tcraft_accounting::{
    compute_disposal_gain_loss, generate_deferred_schedule, generate_depreciation_schedule,
    generate_loan_schedule, round2_dec, AnalyticAccount, AnalyticPlan, AnalyticPlanKind,
    BillOfEntry, BillOfEntryLine, CashFlowMethod, DeferredKind, DeferredSchedule,
    DepreciationMethod, FixedAsset, Gstr2bMatchStatus, LoanRecord,
};

impl TCraftApp {
    pub fn draw_fixed_assets(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Fixed Assets & Depreciation Register").size(pal.heading_font_size).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if primary_button(ui, &pal, "Post Due Entries").clicked() {
                    let today = self.active_date.clone();
                    let count = post_due_depreciation_entries(self.active_company_mut(), &today);
                    self.status_msg = format!("Posted {count} depreciation journal voucher(s) up to {today}.");
                    self.status_is_err = false;
                }
            });
        });
        ui.separator();

        let comp = self.active_company().clone();
        let gross_block: Decimal = comp.fixed_assets.iter().filter(|a| !a.disposed).map(|a| a.original_value).sum();
        let acc_dep: Decimal = comp
            .fixed_assets
            .iter()
            .filter(|a| !a.disposed)
            .flat_map(|a| a.depreciation_lines.iter().filter(|l| l.posted))
            .map(|l| l.amount)
            .sum();
        let nbv = round2_dec(gross_block - acc_dep);

        ui.horizontal(|ui| {
            kpi_card(ui, &pal, "Gross Block", &format!("₹{gross_block:.2}"), None, UiTone::Primary);
            kpi_card(ui, &pal, "Accumulated Dep.", &format!("₹{acc_dep:.2}"), None, UiTone::Warning);
            kpi_card(ui, &pal, "Net Book Value", &format!("₹{nbv:.2}"), None, UiTone::Success);
        });
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.phase1_fa_tab, 0, "Asset Register");
            ui.selectable_value(&mut self.phase1_fa_tab, 1, "+ Add Fixed Asset");
        });
        ui.separator();

        if self.phase1_fa_tab == 1 {
            ui.group(|ui| {
                ui.label(RichText::new("Register New Fixed Asset").strong());
                ui.horizontal(|ui| {
                    ui.label("Name:");
                    ui.text_edit_singleline(&mut self.fa_name_draft);
                    ui.label("Code:");
                    ui.text_edit_singleline(&mut self.fa_code_draft);
                });
                ui.horizontal(|ui| {
                    ui.label("Category:");
                    ui.text_edit_singleline(&mut self.fa_cat_draft);
                    ui.label("Acq. Date:");
                    ui.text_edit_singleline(&mut self.fa_acq_date_draft);
                });
                ui.horizontal(|ui| {
                    ui.label("Original Value (₹):");
                    drag_decimal(ui, &mut self.fa_val_draft, 100.0, 0.0..=1e10, "");
                    ui.label("Salvage (₹):");
                    drag_decimal(ui, &mut self.fa_salvage_draft, 50.0, 0.0..=1e9, "");
                    ui.label("Life (months):");
                    ui.add(egui::DragValue::new(&mut self.fa_months_draft).range(1..=600));
                });
                ui.horizontal(|ui| {
                    ui.label("Method:");
                    ui.selectable_value(&mut self.fa_degressive_draft, false, "Linear (SLM)");
                    ui.selectable_value(&mut self.fa_degressive_draft, true, "Degressive (WDV)");
                });
                if primary_button(ui, &pal, "Create Asset & Generate Schedule").clicked() {
                    let asset_name = if self.fa_name_draft.trim().is_empty() {
                        format!("New Asset #{}", comp.fixed_assets.len() + 1)
                    } else {
                        self.fa_name_draft.trim().to_string()
                    };
                    let mut fa = FixedAsset {
                        id: next_unique_id("fa"),
                        name: asset_name,
                        code: if self.fa_code_draft.trim().is_empty() {
                            format!("FA-{}", comp.fixed_assets.len() + 1)
                        } else {
                            self.fa_code_draft.trim().to_string()
                        },
                        category: self.fa_cat_draft.trim().to_string(),
                        acquisition_date: self.fa_acq_date_draft.clone(),
                        original_value: self.fa_val_draft,
                        salvage_value: self.fa_salvage_draft,
                        method: if self.fa_degressive_draft {
                            DepreciationMethod::Degressive
                        } else {
                            DepreciationMethod::Linear
                        },
                        useful_life_months: self.fa_months_draft.max(1),
                        asset_ledger_id: "l_machinery".into(),
                        depreciation_ledger_id: "l_acc_dep".into(),
                        expense_ledger_id: "l_dep_exp".into(),
                        disposed: false,
                        disposal_date: None,
                        disposal_proceeds: Decimal::ZERO,
                        depreciation_lines: Vec::new(),
                    };
                    generate_depreciation_schedule(&mut fa);
                    self.active_company_mut().fixed_assets.push(fa);
                    self.persist();
                    self.fa_name_draft.clear();
                    self.fa_code_draft.clear();
                    self.phase1_fa_tab = 0;
                    self.status_msg = "Fixed Asset created with monthly depreciation schedule.".into();
                    self.status_is_err = false;
                }
            });
            return;
        }

        if comp.fixed_assets.is_empty() {
            empty_state_card(ui, &pal, "No Fixed Assets", "Add a fixed asset to track SLM/WDV depreciation schedules.", "");
            return;
        }

        let cols = [
            TableColumn { header: "Code", numeric: false, width: 90.0 },
            TableColumn { header: "Asset Name", numeric: false, width: 200.0 },
            TableColumn { header: "Category", numeric: false, width: 130.0 },
            TableColumn { header: "Original", numeric: true, width: 110.0 },
            TableColumn { header: "Method", numeric: false, width: 90.0 },
            TableColumn { header: "Status", numeric: false, width: 95.0 },
        ];
        let rows: Vec<Vec<String>> = comp
            .fixed_assets
            .iter()
            .map(|a| {
                vec![
                    a.code.clone(),
                    a.name.clone(),
                    a.category.clone(),
                    format!("₹{:.2}", a.original_value),
                    match a.method {
                        DepreciationMethod::Linear => "SLM".into(),
                        DepreciationMethod::Degressive => "WDV".into(),
                    },
                    if a.disposed { "Disposed".into() } else { "Active".into() },
                ]
            })
            .collect();
        data_table(ui, &pal, "fa_table", &cols, &rows, &mut self.selected_fa_idx, None);

        if let Some(idx) = self.selected_fa_idx {
            if idx < self.active_company().fixed_assets.len() {
                ui.add_space(8.0);
                let mut fa_dirty = false;
                let mut delete_fa = false;
                ui.group(|ui| {
                    let disposed = self.active_company().fixed_assets[idx].disposed;
                    let active_dt = self.active_date.clone();
                    ui.horizontal_wrapped(|ui| {
                        let a = &mut self.active_company_mut().fixed_assets[idx];
                        ui.label("Name:");
                        if ui.add(egui::TextEdit::singleline(&mut a.name).desired_width(180.0)).lost_focus() {
                            fa_dirty = true;
                        }
                        ui.label("Code:");
                        if ui.add(egui::TextEdit::singleline(&mut a.code).desired_width(90.0)).lost_focus() {
                            fa_dirty = true;
                        }
                        ui.label("Category:");
                        if ui.add(egui::TextEdit::singleline(&mut a.category).desired_width(130.0)).lost_focus() {
                            fa_dirty = true;
                        }
                        status_badge(
                            ui,
                            &pal,
                            if disposed { "Disposed" } else { "Active" },
                            if disposed { UiTone::Neutral } else { UiTone::Success },
                        );
                        if !disposed && ui.button("Dispose at NBV").clicked() {
                            let gl = compute_disposal_gain_loss(a);
                            a.disposed = true;
                            a.disposal_date = Some(active_dt.clone());
                            self.status_msg = format!("Asset disposed. Gain/Loss: ₹{gl:.2}");
                            fa_dirty = true;
                        }
                        if ui.button("🗑 Delete Asset").clicked() {
                            delete_fa = true;
                        }
                    });
                    egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                        for line in &self.active_company().fixed_assets[idx].depreciation_lines {
                            ui.horizontal(|ui| {
                                ui.label(&line.period_date);
                                ui.label(format!("Dep: ₹{:.2}", line.amount));
                                ui.label(format!("Acc: ₹{:.2}", line.accumulated));
                                ui.label(format!("NBV: ₹{:.2}", line.book_value));
                                status_badge(
                                    ui,
                                    &pal,
                                    if line.posted { "Posted" } else { "Scheduled" },
                                    if line.posted { UiTone::Success } else { UiTone::Neutral },
                                );
                            });
                        }
                    });
                });
                if delete_fa {
                    self.active_company_mut().fixed_assets.remove(idx);
                    self.selected_fa_idx = None;
                    fa_dirty = true;
                }
                if fa_dirty {
                    self.persist();
                }
            }
        }
    }

    pub fn draw_deferred_entries(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Deferred Revenue / Expense & Loan Schedules").size(pal.heading_font_size).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if primary_button(ui, &pal, "Post Due Entries").clicked() {
                    let dt = self.active_date.clone();
                    let d_cnt = post_due_deferred_entries(self.active_company_mut(), &dt);
                    let l_cnt = post_due_loan_entries(self.active_company_mut(), &dt);
                    self.status_msg = format!("Posted {d_cnt} deferred and {l_cnt} loan EMI voucher(s) up to {dt}.");
                    self.status_is_err = false;
                    self.persist();
                }
            });
        });
        ui.separator();

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.phase1_def_tab, 0, "Deferred Revenue");
            ui.selectable_value(&mut self.phase1_def_tab, 1, "Deferred Expense");
            ui.selectable_value(&mut self.phase1_def_tab, 2, "Loans & EMI Amortization");
        });
        ui.separator();

        if self.phase1_def_tab == 2 {
            ui.group(|ui| {
                ui.label(RichText::new("+ Add Loan / EMI Record").strong());
                ui.horizontal(|ui| {
                    ui.label("Loan Name:");
                    ui.text_edit_singleline(&mut self.loan_name_draft);
                    ui.label("Lender:");
                    ui.text_edit_singleline(&mut self.loan_lender_draft);
                });
                ui.horizontal(|ui| {
                    ui.label("Principal (₹):");
                    drag_decimal(ui, &mut self.loan_principal_draft, 1000.0, 0.0..=1e10, "");
                    ui.label("Rate % p.a.:");
                    drag_decimal(ui, &mut self.loan_rate_draft, 0.25, 0.0..=50.0, "%");
                    ui.label("Tenure (months):");
                    ui.add(egui::DragValue::new(&mut self.loan_months_draft).range(1..=360));
                    if primary_button(ui, &pal, "Create Loan Schedule").clicked() {
                        let loan_name = if self.loan_name_draft.trim().is_empty() {
                            format!("New Loan #{}", self.active_company().loan_records.len() + 1)
                        } else {
                            self.loan_name_draft.trim().to_string()
                        };
                        let mut loan = LoanRecord {
                            id: next_unique_id("loan"),
                            name: loan_name,
                            lender: self.loan_lender_draft.trim().to_string(),
                            start_date: self.active_date.clone(),
                            principal: self.loan_principal_draft,
                            annual_rate_pct: self.loan_rate_draft,
                            tenure_months: self.loan_months_draft.max(1),
                            loan_ledger_id: "l_loan".into(),
                            interest_ledger_id: "l_interest".into(),
                            bank_ledger_id: "l_bank".into(),
                            schedule: Vec::new(),
                        };
                        generate_loan_schedule(&mut loan);
                        self.active_company_mut().loan_records.push(loan);
                        self.persist();
                        self.loan_name_draft.clear();
                        self.status_msg = "Loan EMI schedule generated.".into();
                    }
                });
            });
            ui.add_space(6.0);
            let comp = self.active_company().clone();
            for loan in &comp.loan_records {
                ui.group(|ui| {
                    ui.label(RichText::new(format!("{} — {} (₹{:.2} @ {}% for {}m)", loan.name, loan.lender, loan.principal, loan.annual_rate_pct, loan.tenure_months)).strong());
                    egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                        for row in &loan.schedule {
                            ui.horizontal(|ui| {
                                ui.label(format!("#{}", row.installment_no));
                                ui.label(&row.due_date);
                                ui.label(format!("EMI: ₹{:.2}", row.emi));
                                ui.label(format!("Prin: ₹{:.2}", row.principal));
                                ui.label(format!("Int: ₹{:.2}", row.interest));
                                ui.label(format!("Bal: ₹{:.2}", row.closing_balance));
                                status_badge(ui, &pal, if row.posted { "Posted" } else { "Due" }, if row.posted { UiTone::Success } else { UiTone::Neutral });
                            });
                        }
                    });
                });
            }
            return;
        }

        let target_kind = if self.phase1_def_tab == 0 {
            DeferredKind::Revenue
        } else {
            DeferredKind::Expense
        };

        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("Schedule Name:");
                ui.text_edit_singleline(&mut self.def_name_draft);
                ui.label("Amount (₹):");
                drag_decimal(ui, &mut self.def_amount_draft, 500.0, 0.0..=1e10, "");
                ui.label("Months:");
                ui.add(egui::DragValue::new(&mut self.def_months_draft).range(1..=120));
                if primary_button(ui, &pal, "Add Schedule").clicked() {
                    let sched_name = if self.def_name_draft.trim().is_empty() {
                        format!(
                            "New Deferred Schedule #{}",
                            self.active_company().deferred_schedules.len() + 1
                        )
                    } else {
                        self.def_name_draft.trim().to_string()
                    };
                    let mut ds = DeferredSchedule {
                        id: next_unique_id("def"),
                        name: sched_name,
                        kind: target_kind,
                        start_date: self.active_date.clone(),
                        months: self.def_months_draft.max(1),
                        total_amount: self.def_amount_draft,
                        deferred_ledger_id: "l_deferred".into(),
                        recognition_ledger_id: "l_recognition".into(),
                        source_voucher_id: None,
                        lines: Vec::new(),
                    };
                    generate_deferred_schedule(&mut ds);
                    self.active_company_mut().deferred_schedules.push(ds);
                    self.persist();
                    self.def_name_draft.clear();
                    self.status_msg = "Deferred recognition schedule added.".into();
                }
            });
        });
        ui.add_space(6.0);

        let comp = self.active_company().clone();
        let filtered: Vec<&DeferredSchedule> = comp
            .deferred_schedules
            .iter()
            .filter(|s| s.kind == target_kind)
            .collect();
        if filtered.is_empty() {
            empty_state_card(ui, &pal, "No Deferred Schedules", "Create a deferred revenue or expense schedule above.", "");
            return;
        }
        for sched in filtered {
            ui.group(|ui| {
                ui.label(RichText::new(format!("{} — Total ₹{:.2} ({} months)", sched.name, sched.total_amount, sched.months)).strong());
                for line in &sched.lines {
                    ui.horizontal(|ui| {
                        ui.label(&line.period_date);
                        ui.label(format!("₹{:.2}", line.amount));
                        status_badge(
                            ui,
                            &pal,
                            if line.posted { "Posted" } else { "Pending" },
                            if line.posted { UiTone::Success } else { UiTone::Neutral },
                        );
                    });
                }
            });
        }
    }

    pub fn draw_cash_flow_statement(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Cash Flow Statement (Ind AS 7)").size(pal.heading_font_size).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.selectable_value(&mut self.cf_method, CashFlowMethod::Indirect, "Indirect Method");
                ui.selectable_value(&mut self.cf_method, CashFlowMethod::Direct, "Direct Method");
            });
        });
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("From:");
            ui.add(egui::TextEdit::singleline(&mut self.cf_from_date).desired_width(100.0));
            ui.label("To:");
            ui.add(egui::TextEdit::singleline(&mut self.cf_to_date).desired_width(100.0));
        });
        ui.add_space(6.0);

        let comp = self.active_company().clone();
        let cf = compute_cash_flow_statement(&comp, &self.cf_from_date, &self.cf_to_date, self.cf_method);

        ui.horizontal(|ui| {
            kpi_card(ui, &pal, "Operating", &format!("₹{:.2}", cf.operating_total), None, UiTone::Primary);
            kpi_card(ui, &pal, "Investing", &format!("₹{:.2}", cf.investing_total), None, UiTone::Warning);
            kpi_card(ui, &pal, "Financing", &format!("₹{:.2}", cf.financing_total), None, UiTone::Neutral);
            kpi_card(ui, &pal, "Closing Cash", &format!("₹{:.2}", cf.closing_cash), Some(&format!("Open: ₹{:.2}", cf.opening_cash)), UiTone::Success);
        });
        ui.add_space(8.0);

        let sections = [
            ("A. Cash Flows from Operating Activities", &cf.operating_lines, cf.operating_total),
            ("B. Cash Flows from Investing Activities", &cf.investing_lines, cf.investing_total),
            ("C. Cash Flows from Financing Activities", &cf.financing_lines, cf.financing_total),
        ];
        for (title, lines, total) in sections {
            egui::CollapsingHeader::new(RichText::new(format!("{title} — ₹{total:.2}")).strong())
                .default_open(true)
                .show(ui, |ui| {
                    for line in lines {
                        ui.horizontal(|ui| {
                            ui.label(&line.label);
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format!("₹{:.2}", line.amount)).monospace());
                                if !line.voucher_ids.is_empty() {
                                    ui.label(RichText::new(format!("({} vch)", line.voucher_ids.len())).small().color(pal.muted));
                                }
                            });
                        });
                    }
                });
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Net Increase / (Decrease) in Cash & Equivalents:").strong());
            ui.label(RichText::new(format!("₹{:.2}", cf.net_change)).strong().monospace());
        });
        ui.add_space(6.0);
        ui.collapsing("Funds Flow & 3-Month Cash Flow Projection", |ui| {
            let sources = [cf.operating_total.max(Decimal::ZERO), cf.financing_total.max(Decimal::ZERO)];
            let apps = [cf.investing_total.abs(), cf.operating_total.min(Decimal::ZERO).abs()];
            let ff = tcraft_acct_parity::compute_funds_flow(&sources, &apps);
            ui.horizontal_wrapped(|ui| {
                kpi_card(ui, &pal, "Funds Sources", &format!("₹{:.2}", ff.sources_total), None, UiTone::Success);
                kpi_card(ui, &pal, "Funds Applications", &format!("₹{:.2}", ff.applications_total), None, UiTone::Warning);
                kpi_card(ui, &pal, "Net Working Cap Δ", &format!("₹{:.2}", ff.net_working_capital_change), None, UiTone::Primary);
            });
            let est_in = (cf.operating_total.max(Decimal::ZERO) / Decimal::from(3)).round_dp(2);
            let est_out = (cf.investing_total.abs() / Decimal::from(3)).round_dp(2);
            let proj = tcraft_acct_parity::project_cash_flow(
                cf.closing_cash,
                &[(est_in, est_out), (est_in, est_out), (est_in, est_out)],
            );
            ui.label(format!(
                "Projected Closing Cash — M+1: ₹{:.2}  |  M+2: ₹{:.2}  |  M+3: ₹{:.2}",
                proj[0], proj[1], proj[2]
            ));
        });
    }

    pub fn draw_analytic_plans(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("Analytic Plans, Fiscal Positions & Payment Terms").size(pal.heading_font_size).strong());
        ui.separator();

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.phase1_analytic_tab, 0, "Analytic Plans & Accounts");
            ui.selectable_value(&mut self.phase1_analytic_tab, 1, "Fiscal Positions");
            ui.selectable_value(&mut self.phase1_analytic_tab, 2, "Payment Terms");
        });
        ui.separator();

        let comp = self.active_company().clone();
        match self.phase1_analytic_tab {
            0 => {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("New Analytic Account:");
                        ui.text_edit_singleline(&mut self.aa_name_draft);
                        ui.label("Code:");
                        ui.text_edit_singleline(&mut self.aa_code_draft);
                        if primary_button(ui, &pal, "Add Account").clicked() {
                            let acct_name = if self.aa_name_draft.trim().is_empty() {
                                format!("New Analytic #{}", comp.analytic_accounts.len() + 1)
                            } else {
                                self.aa_name_draft.trim().to_string()
                            };
                            let plan_id = comp.analytic_plans.first().map(|p| p.id.clone()).unwrap_or_else(|| "ap_dept".into());
                            let aa = AnalyticAccount {
                                id: next_unique_id("aa"),
                                plan_id,
                                code: self.aa_code_draft.trim().to_string(),
                                name: acct_name,
                                active: true,
                            };
                            self.active_company_mut().analytic_accounts.push(aa);
                            self.persist();
                            self.aa_name_draft.clear();
                            self.aa_code_draft.clear();
                            self.status_msg = "Analytic account added.".into();
                        }
                    });
                });
                ui.add_space(6.0);
                for plan in &comp.analytic_plans {
                    ui.label(RichText::new(format!("Plan: {} ({:?})", plan.name, plan.kind)).strong());
                    for aa in comp.analytic_accounts.iter().filter(|a| a.plan_id == plan.id) {
                        ui.horizontal(|ui| {
                            ui.label(format!("  • [{}] {}", aa.code, aa.name));
                            status_badge(ui, &pal, if aa.active { "Active" } else { "Inactive" }, UiTone::Success);
                        });
                    }
                }
                if comp.analytic_plans.is_empty() && ui.button("Seed Default Department Plan").clicked() {
                    self.active_company_mut().analytic_plans.push(AnalyticPlan {
                        id: "ap_dept".into(),
                        name: "Department".into(),
                        kind: AnalyticPlanKind::Department,
                        parent_id: None,
                    });
                    self.persist();
                }
            }
            1 => {
                for fp in &comp.fiscal_positions {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&fp.name).strong());
                            status_badge(ui, &pal, if fp.auto_apply { "Auto" } else { "Manual" }, UiTone::Primary);
                        });
                        for tm in &fp.tax_mappings {
                            ui.label(format!("  Tax: {}% -> {}% ({})", tm.src_tax_rate, tm.dst_tax_rate, tm.label));
                        }
                    });
                }
            }
            _ => {
                for pt in &comp.payment_terms {
                    ui.group(|ui| {
                        ui.label(RichText::new(&pt.name).strong());
                        for l in &pt.lines {
                            ui.label(format!(
                                "  • {:?} {} | {} days{} | Early disc: {}% in {}d",
                                l.value_kind,
                                l.value,
                                l.days,
                                if l.end_of_month { " (EOM)" } else { "" },
                                l.early_discount_pct,
                                l.early_discount_days
                            ));
                        }
                    });
                }
            }
        }
    }

    pub fn draw_gstr2b_reconcile(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("GSTR-2B Reconciliation & Annual / Composition GST").size(pal.heading_font_size).strong());
        ui.separator();

        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.phase1_gst_tab, 0, "GSTR-2B vs Books");
            ui.selectable_value(&mut self.phase1_gst_tab, 1, "GSTR-4 / CMP-08 / GSTR-9 & RCM");
        });
        ui.separator();

        let comp = self.active_company().clone();
        let irp_res_k = egui::Id::new("acc_irp_sandbox_res");
        let mut irp_res = ui.ctx().data_mut(|d| d.get_temp::<String>(irp_res_k)).unwrap_or_default();
        egui::Frame::group(ui.style()).fill(pal.card).inner_margin(10.0).show(ui, |ui| {
            ui.label(RichText::new("Live India GST Sandbox (IRP e-Invoice v1.1 & E-Way Bill 2.0)").strong().color(pal.primary));
            ui.horizontal_wrapped(|ui| {
                if ui.button("Generate Sandbox IRN").clicked() {
                    use tcraft_accounting::IrpClient;
                    let mut cfg = comp.gsp_config.clone();
                    if cfg.gstin.is_empty() { cfg.gstin = comp.features.gstin.clone(); }
                    let inv_no = comp.vouchers.first().map(|v| v.voucher_number.clone()).unwrap_or_else(|| "INV/001".into());
                    match tcraft_accounting::SandboxIrpClient.generate_irn(&cfg, &tcraft_accounting::EInvoicePayload {
                        version: "1.1".into(),
                        supplier_gstin: cfg.gstin.clone(),
                        recipient_gstin: "27ABCDE1234F1Z5".into(),
                        doc_no: inv_no,
                        doc_date: "2026-12-12".into(),
                        taxable_value: dec(10000.0),
                        total_tax: dec(1800.0),
                        grand_total: dec(11800.0),
                    }) {
                        Ok(r) => irp_res = format!("IRN: {} | Ack: {}", r.irn, r.ack_no),
                        Err(e) => irp_res = format!("IRP Error: {}", e),
                    }
                }
                if ui.button("Generate Sandbox E-Way Bill").clicked() {
                    use tcraft_accounting::EwayBillClient;
                    let cfg = comp.gsp_config.clone();
                    match tcraft_accounting::SandboxEwayBillClient.generate_eway_bill(&cfg, &tcraft_accounting::EwayBillPartAB {
                        doc_no: "INV/001".into(),
                        doc_date: "2026-12-12".into(),
                        from_gstin: comp.features.gstin.clone(),
                        to_gstin: "27ABCDE1234F1Z5".into(),
                        vehicle_no: "MH12AB1234".into(),
                        transporter_id: String::new(),
                        distance_km: 120,
                        total_value: dec(65000.0),
                    }) {
                        Ok(r) => irp_res = format!("EWB: {} (Valid {})", r.ewb_no, r.valid_upto),
                        Err(e) => irp_res = format!("EWB Error: {}", e),
                    }
                }
                if ui.button("Live/Sandbox EWB v1.03").clicked() {
                    let sample_v = comp
                        .vouchers
                        .iter()
                        .find(|v| v.voucher_type == crate::models::VoucherType::Sales)
                        .cloned()
                        .unwrap_or_else(|| {
                            crate::models::Voucher::new_empty(crate::models::VoucherType::Sales, "2026-12-12")
                        });
                    match crate::gst::generate_live_eway_bill(
                        &comp,
                        &sample_v,
                        "27ABCDE1234F1Z5",
                        "MH12AB1234",
                        120,
                    ) {
                        Ok(ewb) => irp_res = format!("NIC EWB v1.03: {}", ewb),
                        Err(e) => irp_res = format!("EWB Error: {}", e),
                    }
                }
                if !irp_res.is_empty() {
                    status_badge(ui, &pal, &irp_res, UiTone::Success);
                }
            });
        });
        ui.ctx().data_mut(|d| d.insert_temp(irp_res_k, irp_res));
        ui.add_space(6.0);
        if self.phase1_gst_tab == 1 {
            let g4 = compute_gstr4_summary(&comp, "FY 2026-27", dec(1.0));
            let cmp = compute_cmp08_summary(&comp, "Q1 2026-27", dec(1.0));
            let g9 = compute_gstr9_summary(&comp, "FY 2026-27");
            ui.horizontal(|ui| {
                kpi_card(ui, &pal, "GSTR-4 Turnover", &format!("₹{:.2}", g4.outward_turnover), Some(&format!("Tax @1%: ₹{:.2}", g4.composition_tax_payable)), UiTone::Primary);
                kpi_card(ui, &pal, "CMP-08 Payable", &format!("₹{:.2}", cmp.total_payable), Some(&format!("RCM: ₹{:.2}", cmp.rcm_payable)), UiTone::Warning);
                kpi_card(ui, &pal, "GSTR-9 ITC Claimed", &format!("₹{:.2}", g9.table6_itc_claimed), Some(&format!("Out Tax: ₹{:.2}", g9.table4_total_tax)), UiTone::Success);
            });
            ui.add_space(8.0);
            ui.label(RichText::new("Reverse Charge (RCM) Self-Invoices").strong());
            for v in comp.vouchers.iter().filter(|v| v.reverse_charge && v.voucher_type == VoucherType::Purchase) {
                ui.horizontal(|ui| {
                    ui.label(format!("{} | {} | Taxable ₹{:.2}", v.voucher_number, v.date, v.total_taxable));
                    if ui.button("Generate RCM Self-Invoice").clicked() {
                        match crate::gst::generate_rcm_self_invoice(self.active_company_mut(), &v.id) {
                            Ok(id) => self.status_msg = format!("Created RCM Self-Invoice ({id})."),
                            Err(e) => {
                                self.status_msg = e;
                                self.status_is_err = true;
                            }
                        }
                    }
                });
            }
            return;
        }

        let rows = reconcile_gstr2b(&comp);
        if rows.is_empty() {
            empty_state_card(ui, &pal, "No GSTR-2B Records", "Import GSTR-2B JSON or add purchase bills to reconcile ITC.", "");
            return;
        }

        let matcher_books: Vec<tcraft_accounting::BooksPurchaseDoc> = comp
            .vouchers
            .iter()
            .filter(|v| v.voucher_type == VoucherType::Purchase)
            .map(|v| tcraft_accounting::BooksPurchaseDoc {
                voucher_id: v.id.clone(),
                supplier_gstin: String::new(),
                supplier_name: comp
                    .ledgers
                    .iter()
                    .find(|l| l.id == v.party_ledger_id)
                    .map(|l| l.name.clone())
                    .unwrap_or_default(),
                invoice_no: v.voucher_number.clone(),
                invoice_date: v.date.clone(),
                taxable_value: v.total_taxable,
                total_tax: v.total_cgst + v.total_sgst + v.total_igst,
            })
            .collect();
        let crate_rows = tcraft_accounting::Gstr2bMatcher::reconcile(&comp.gstr2b_records, &matcher_books, Decimal::ONE);
        let matched_cnt = crate_rows.iter().filter(|r| r.status == Gstr2bMatchStatus::Matched).count();
        let mismatch_cnt = crate_rows.iter().filter(|r| r.status == Gstr2bMatchStatus::ValueMismatch).count();
        let miss_books_cnt = crate_rows.iter().filter(|r| r.status == Gstr2bMatchStatus::MissingInBooks).count();
        let miss_2b_cnt = crate_rows.iter().filter(|r| r.status == Gstr2bMatchStatus::MissingIn2B).count();
        ui.horizontal_wrapped(|ui| {
            kpi_card(ui, &pal, "Matched", &matched_cnt.to_string(), None, UiTone::Success);
            kpi_card(ui, &pal, "Value Mismatch", &mismatch_cnt.to_string(), None, UiTone::Warning);
            kpi_card(ui, &pal, "Missing in Books", &miss_books_cnt.to_string(), None, UiTone::Danger);
            kpi_card(ui, &pal, "Missing in 2B", &miss_2b_cnt.to_string(), None, UiTone::Neutral);
        });
        ui.add_space(8.0);

        for row in &rows {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{} ({})", row.supplier_name, row.supplier_gstin)).strong());
                    ui.label(format!("Inv: {} | {}", row.invoice_no, row.invoice_date));
                    let tone = match row.status {
                        Gstr2bMatchStatus::Matched => UiTone::Success,
                        Gstr2bMatchStatus::ValueMismatch => UiTone::Warning,
                        _ => UiTone::Danger,
                    };
                    status_badge(ui, &pal, row.status.label(), tone);
                });
                ui.horizontal(|ui| {
                    ui.label(format!("2B Portal: Taxable ₹{:.2} / Tax ₹{:.2}", row.portal_taxable, row.portal_tax));
                    ui.label("  |  ");
                    ui.label(format!("Books: Taxable ₹{:.2} / Tax ₹{:.2}", row.books_taxable, row.books_tax));
                    if row.status == Gstr2bMatchStatus::MissingInBooks && ui.button("Create Draft Bill").clicked() {
                        let mut v = Voucher::new_empty(VoucherType::Purchase, &row.invoice_date);
                        v.voucher_number = row.invoice_no.clone();
                        v.total_taxable = row.portal_taxable;
                        v.total_igst = row.portal_tax;
                        v.grand_total = round2_dec(row.portal_taxable + row.portal_tax);
                        v.is_optional = true;
                        v.narration = format!("Draft from GSTR-2B ({})", row.supplier_name);
                        self.active_company_mut().vouchers.push(v);
                        self.status_msg = format!("Created Draft Purchase Bill for {}.", row.invoice_no);
                    }
                });
            });
        }
    }

    pub fn draw_bill_of_entry(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("Customs Bill of Entry (l10n_in_boe) & Landed Costs").size(pal.heading_font_size).strong());
        ui.separator();

        ui.group(|ui| {
            ui.label(RichText::new("New Bill of Entry").strong());
            ui.horizontal(|ui| {
                ui.label("BOE No:");
                ui.text_edit_singleline(&mut self.boe_no_draft);
                ui.label("Port Code:");
                ui.text_edit_singleline(&mut self.boe_port_draft);
                ui.label("Supplier:");
                ui.text_edit_singleline(&mut self.boe_supplier_draft);
            });
            ui.horizontal(|ui| {
                ui.label("Assessable Val (₹):");
                drag_decimal(ui, &mut self.boe_av_draft, 1000.0, 0.0..=1e10, "");
                ui.label("BCD %:");
                drag_decimal(ui, &mut self.boe_bcd_rate_draft, 0.5, 0.0..=100.0, "%");
                ui.label("IGST %:");
                drag_decimal(ui, &mut self.boe_igst_rate_draft, 1.0, 0.0..=40.0, "%");
                if primary_button(ui, &pal, "Save BOE & Compute Duty").clicked() && !self.boe_no_draft.trim().is_empty() {
                    let mut boe = BillOfEntry {
                        id: next_unique_id("boe"),
                        boe_number: self.boe_no_draft.trim().to_string(),
                        boe_date: self.active_date.clone(),
                        port_code: self.boe_port_draft.trim().to_string(),
                        supplier_name: self.boe_supplier_draft.trim().to_string(),
                        assessable_value: Decimal::ZERO,
                        bcd_amount: Decimal::ZERO,
                        sws_amount: Decimal::ZERO,
                        igst_amount: Decimal::ZERO,
                        total_customs_duty: Decimal::ZERO,
                        landed_cost_linked: false,
                        items: vec![BillOfEntryLine {
                            item_id: "imported_goods".into(),
                            item_name: "Imported Consignment".into(),
                            hsn: "8471".into(),
                            assessable_value: self.boe_av_draft,
                            bcd_rate: self.boe_bcd_rate_draft,
                            bcd_amount: Decimal::ZERO,
                            sws_amount: Decimal::ZERO,
                            igst_rate: self.boe_igst_rate_draft,
                            igst_amount: Decimal::ZERO,
                        }],
                    };
                    boe.recompute_totals();
                    self.active_company_mut().bills_of_entry.push(boe);
                    self.persist();
                    self.boe_no_draft.clear();
                    self.status_msg = "Bill of Entry recorded with BCD, 10% SWS & IGST.".into();
                }
            });
        });
        ui.add_space(8.0);

        let comp = self.active_company().clone();
        if comp.bills_of_entry.is_empty() {
            empty_state_card(ui, &pal, "No Bills of Entry", "Record an import customs Bill of Entry above.", "");
            return;
        }
        for (i, boe) in comp.bills_of_entry.iter().enumerate() {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("BOE {} | Port {} | {}", boe.boe_number, boe.port_code, boe.supplier_name)).strong());
                    status_badge(
                        ui,
                        &pal,
                        if boe.landed_cost_linked { "Linked to Landed Cost" } else { "Pending Landed Cost" },
                        if boe.landed_cost_linked { UiTone::Success } else { UiTone::Warning },
                    );
                    if !boe.landed_cost_linked && ui.button("Link to Landed Costs").clicked() {
                        self.active_company_mut().bills_of_entry[i].landed_cost_linked = true;
                        self.status_msg = format!("BOE {} customs duty ₹{:.2} linked to Landed Costs.", boe.boe_number, boe.total_customs_duty);
                    }
                });
                ui.label(format!(
                    "Assessable: ₹{:.2}  |  BCD: ₹{:.2}  |  SWS (10%): ₹{:.2}  |  IGST: ₹{:.2}  |  Total Duty: ₹{:.2}",
                    boe.assessable_value, boe.bcd_amount, boe.sws_amount, boe.igst_amount, boe.total_customs_duty
                ));
            });
        }
    }
}
