//! Frontend UI/UX screens wiring all `tcraft-acct-parity` backend features.

use super::TCraftApp;
use crate::models::{DrCr, Voucher, VoucherLedgerEntry, VoucherMode, VoucherType};
use crate::ui_engine::{primary_button, UiPalette};
use chrono::NaiveDate;
use eframe::egui::{self, Color32, Context, RichText, ScrollArea, Ui};
use rust_decimal::prelude::FromStr;
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use tcraft_acct_parity::{
    allocate_by_cost_class, build_gstr3b_portal_json, build_gstr9_summary, build_launchd_plist,
    build_systemd_timer, builtin_report_entries, cancel_voucher_and_statutory, classify_movement,
    compute_forex_adjustment_journal, compute_scenario_pnl, compute_stock_ageing_buckets,
    compute_stock_valuation, compute_version_diff, compute_voucher_class_entries, cts2010_preset,
    detect_gst_uncertain_vouchers, detect_invalid_gstin, detect_negative_ledgers,
    detect_negative_stock, encode_recovery_key, evaluate_msme_43bh, format_bank_epayment_batch,
    format_tds_fvu_csv, lookup_slab_rate, project_pdc_bank_balance, search_workspace_entries,
    validate_ims_action_and_itc, AutoLedgerCalcMode, BackupFrequency, BackupScheduleSpec,
    BankBatchFormat, BankPaymentRow, CancelReasonCode, CostCategory, CostCentreAllocationRule,
    CostCentreClass, ErpScenario, ImsAction, Msme43bhStatus, PriceSlab, ScenarioVoucher,
    ScenarioVoucherKind, SearchEntityKind, StockLotMove, StockValuationMethod, TdsDeducteeRow,
    TdsReturnType, VoucherClass, VoucherClassLine, WorkspaceSearchEntry,
};

fn parse_dec(s: &str) -> Decimal {
    Decimal::from_str(s.trim()).unwrap_or(Decimal::ZERO)
}

#[derive(Default)]
pub struct ParityUiState {
    pub acct_tab: usize,
    pub inv_tab: usize,
    pub gst_tab: usize,
    pub bank_tab: usize,
    pub tools_tab: usize,

    // Voucher Class draft
    pub vc_name: String,
    pub vc_vtype: String,
    pub vc_ledger_id: String,
    pub vc_rate_pct: String,

    // Scenario draft
    pub sc_name: String,
    pub sc_include_actuals: bool,
    pub sc_include_optional: bool,
    pub sc_include_reversing: bool,
    pub sc_include_memo: bool,

    // Cost Categories & Cost Centre Class draft
    pub cc_cat_name: String,
    pub cc_alloc_rev: bool,
    pub cc_alloc_non_rev: bool,
    pub cc_class_cat_id: String,
    pub cc_class_name: String,
    pub cc_class_rules_raw: String,
    pub cc_preview_amount: String,

    // Forex Adjustment draft
    pub fx_party_ledger_id: String,
    pub fx_gain_loss_ledger_id: String,
    pub fx_foreign_amount: String,
    pub fx_booked_rate: String,
    pub fx_closing_rate: String,
    pub fx_is_receivable: bool,
    pub fx_date: String,

    // Columnar & Cash/Bank selection
    pub columnar_is_purchase: bool,
    pub cash_bank_ledger_id: String,

    // MSME 43B(h) quick checker
    pub msme_type_idx: usize,
    pub msme_written_agreement: bool,
    pub msme_bill_date: String,
    pub msme_unpaid_amt: String,

    // Price List draft
    pub pl_level: String,
    pub pl_item_id: String,
    pub pl_from_qty: String,
    pub pl_rate: String,
    pub pl_disc_pct: String,
    pub price_slabs: Vec<PriceSlab>,

    // GST / IMS / Joint Cancel state
    pub gstr3b_period: String,
    pub gstin_filter_id: String,
    pub gstr2a_csv_input: String,
    pub gstin_lookup_input: String,
    pub gstin_lookup_result: String,
    pub ims_action_idx: usize,
    pub ims_supplier_tax: String,
    pub ims_declared_itc: String,
    pub ims_remarks: String,
    pub cancel_voucher_id: String,
    pub cancel_reason_idx: usize,
    pub cancel_remarks: String,

    // Banking & Cheque Print
    pub bank_batch_fmt_idx: usize,
    pub bank_search_query: String,
    pub cheque_bank_preset: String,
    pub cheque_date_ddmmyyyy: String,
    pub cheque_payee: String,
    pub cheque_amount: String,
    pub reverse_file_csv: String,
    pub stmt_raw_input: String,
    pub stmt_fmt_idx: usize,
    pub pdc_received: String,
    pub pdc_issued: String,
    pub tds_form_idx: usize,
    pub fy2526_gross_salary: String,
    pub gratuity_basic_da: String,
    pub gratuity_years: String,
    pub form16_emp_name: String,
    pub form16_emp_pan: String,
    pub form16_tds_deducted: String,

    // PayHead CRUD draft
    pub ph_name: String,
    pub ph_type_idx: usize,
    pub ph_calc_idx: usize,
    pub ph_rate: String,
    pub ph_basic_preview: String,
    pub ph_days_present: String,
    pub ph_total_days: String,

    // UAE / GCC e-Invoice draft
    pub gcc_country_idx: usize,
    pub gcc_seller_trn: String,
    pub gcc_inv_no: String,
    pub gcc_taxable: String,

    // Edit Log, Cross Search & OS Backup
    pub edit_log_user_filter: String,
    pub cross_search_query: String,
    pub backup_exec_path: String,
    pub db_encrypt_passphrase: String,
    pub generated_output_preview: String,

    // OAuth Mail, .xlsx Import & PO PDF
    pub oauth_provider_idx: usize,
    pub oauth_to: String,
    pub oauth_subject: String,
    pub oauth_body: String,
    pub oauth_attachment: String,
    pub xlsx_import_path: String,
    pub xlsx_imported_rows: Vec<Vec<String>>,
    pub xlsx_map_is_vouchers: bool,
    pub xlsx_skip_header: bool,
    pub xlsx_col_a: usize,
    pub xlsx_col_b: usize,
    pub xlsx_col_c: usize,
    pub po_pdf_vendor: String,
    pub po_pdf_gstin: String,
    pub po_pdf_number: String,
    pub po_pdf_desc: String,
    pub po_pdf_qty: String,
    pub po_pdf_rate: String,
}

impl TCraftApp {
    // =========================================================================
    // SCREEN 1: ACCOUNTING PARITY HUB
    // =========================================================================
    pub fn draw_parity_accounting(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(
            RichText::new("Accounting & Statutory Parity Hub")
                .size(pal.heading_font_size)
                .strong(),
        );
        {
            let comp = self.active_company();
            let fin = crate::accounting::compute_financials(comp, self.include_post_dated);
            let active_v = comp.vouchers.iter().filter(|v| !v.is_cancelled && !v.is_optional).count();
            let prov_v = comp
                .vouchers
                .iter()
                .filter(|v| {
                    !v.is_cancelled
                        && (v.is_optional
                            || matches!(
                                v.voucher_type,
                                VoucherType::ReversingJournal | VoucherType::Memorandum
                            ))
                })
                .count();
            egui::Frame::group(ui.style())
                .fill(pal.card)
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong("TCraft vs ERP:");
                        ui.label(format!("Sales ₹{:.2}", fin.sales_total));
                        ui.separator();
                        ui.label(format!("Net Profit ₹{:.2}", fin.net_profit));
                        ui.separator();
                        ui.label(format!("Posted Vch: {active_v} | Provisional/Memo: {prov_v}"));
                        ui.separator();
                        ui.label(format!(
                            "Classes: {} | Cost Cats: {} | Scenarios: {}",
                            comp.voucher_classes.len(),
                            comp.cost_categories.len(),
                            comp.erp_scenarios.len()
                        ));
                    });
                });
        }
        ui.horizontal_wrapped(|ui| {
            for (idx, lbl) in [
                "Voucher Classes",
                "Scenarios (What-If)",
                "Exception Reports",
                "Columnar Register",
                "Cash/Bank Book",
                "Schedule III",
                "MSME 43B(h)",
                "Cost Categories",
                "Forex Adjustment",
            ]
            .iter()
            .enumerate()
            {
                ui.selectable_value(&mut self.parity_ui.acct_tab, idx, *lbl);
            }
        });
        ui.separator();

        match self.parity_ui.acct_tab {
            0 => self.draw_voucher_classes_tab(ui, &pal),
            1 => self.draw_scenarios_tab(ui, &pal),
            2 => self.draw_exceptions_tab(ui),
            3 => self.draw_columnar_register_tab(ui),
            4 => self.draw_cash_bank_book_tab(ui),
            5 => self.draw_schedule_iii_tab(ui),
            6 => self.draw_msme_43bh_tab(ui),
            7 => self.draw_cost_categories_tab(ui, &pal),
            _ => self.draw_forex_adjustment_tab(ui, &pal),
        }
    }

    fn draw_voucher_classes_tab(&mut self, ui: &mut Ui, pal: &UiPalette) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Class:");
            ui.add(egui::TextEdit::singleline(&mut self.parity_ui.vc_name).hint_text("GST 18% Local").desired_width(130.0));
            ui.label("Type:");
            ui.add(egui::TextEdit::singleline(&mut self.parity_ui.vc_vtype).hint_text("Sales").desired_width(80.0));
            ui.label("Ledger:");
            ui.add(egui::TextEdit::singleline(&mut self.parity_ui.vc_ledger_id).hint_text("output_gst").desired_width(105.0));
            ui.label("Rate %:");
            ui.add(egui::TextEdit::singleline(&mut self.parity_ui.vc_rate_pct).hint_text("18").desired_width(52.0));
            if primary_button(ui, pal, "Add Class").clicked() {
                let nm = if self.parity_ui.vc_name.trim().is_empty() {
                    format!("Class {}", self.active_company().voucher_classes.len() + 1)
                } else {
                    self.parity_ui.vc_name.trim().to_string()
                };
                let vc = VoucherClass {
                    id: crate::models::next_unique_id("vc"),
                    voucher_type: if self.parity_ui.vc_vtype.trim().is_empty() {
                        "Sales".into()
                    } else {
                        self.parity_ui.vc_vtype.trim().into()
                    },
                    name: nm,
                    default_party_group: Some("Sundry Debtors".into()),
                    auto_ledgers: vec![
                        VoucherClassLine {
                            ledger_id: if self.parity_ui.vc_ledger_id.trim().is_empty() {
                                "tax_ledger".into()
                            } else {
                                self.parity_ui.vc_ledger_id.trim().into()
                            },
                            calc_mode: AutoLedgerCalcMode::PercentOnSubtotal,
                            rate: parse_dec(&self.parity_ui.vc_rate_pct),
                        },
                        VoucherClassLine {
                            ledger_id: "round_off".into(),
                            calc_mode: AutoLedgerCalcMode::RoundOff,
                            rate: Decimal::ZERO,
                        },
                    ],
                };
                self.active_company_mut().voucher_classes.push(vc);
                self.persist();
                self.parity_ui.vc_name.clear();
                self.set_status("Voucher class saved.", false);
            }
        });
        ui.separator();

        let classes = self.active_company().voucher_classes.clone();
        let mut del_idx = None;
        egui::Grid::new("vc_list_grid").striped(true).show(ui, |ui| {
            ui.strong("Name");
            ui.strong("Voucher Type");
            ui.strong("Auto Lines");
            ui.strong("Preview on ₹10,000.50");
            ui.strong("");
            ui.end_row();
            for (idx, vc) in classes.iter().enumerate() {
                let preview = compute_voucher_class_entries(vc, Decimal::new(1000050, 2));
                ui.label(&vc.name);
                ui.label(&vc.voucher_type);
                ui.label(format!("{} line(s)", vc.auto_ledgers.len()));
                let summary: Vec<String> = preview.iter().map(|(l, a)| format!("{l}: ₹{a}")).collect();
                ui.label(summary.join(" | "));
                if ui.small_button("🗑").clicked() {
                    del_idx = Some(idx);
                }
                ui.end_row();
            }
        });
        if let Some(di) = del_idx {
            self.active_company_mut().voucher_classes.remove(di);
            self.persist();
        }
    }

    fn draw_scenarios_tab(&mut self, ui: &mut Ui, pal: &UiPalette) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Scenario:");
            ui.add(egui::TextEdit::singleline(&mut self.parity_ui.sc_name).hint_text("Q4 Forecast").desired_width(140.0));
            ui.checkbox(&mut self.parity_ui.sc_include_actuals, "Actuals");
            ui.checkbox(&mut self.parity_ui.sc_include_optional, "Optional");
            ui.checkbox(&mut self.parity_ui.sc_include_reversing, "Reversing");
            ui.checkbox(&mut self.parity_ui.sc_include_memo, "Memorandum");
            if primary_button(ui, pal, "Save Scenario").clicked() {
                let mut kinds = Vec::new();
                if self.parity_ui.sc_include_optional {
                    kinds.push(ScenarioVoucherKind::Optional);
                }
                if self.parity_ui.sc_include_reversing {
                    kinds.push(ScenarioVoucherKind::ReversingJournal);
                }
                if self.parity_ui.sc_include_memo {
                    kinds.push(ScenarioVoucherKind::Memorandum);
                }
                let nm = if self.parity_ui.sc_name.trim().is_empty() {
                    format!("Scenario {}", self.active_company().erp_scenarios.len() + 1)
                } else {
                    self.parity_ui.sc_name.trim().to_string()
                };
                let inc_actuals = self.parity_ui.sc_include_actuals;
                self.active_company_mut().erp_scenarios.push(ErpScenario {
                    id: crate::models::next_unique_id("sc"),
                    name: nm,
                    include_actuals: inc_actuals,
                    include_kinds: kinds,
                });
                self.persist();
                self.parity_ui.sc_name.clear();
            }
        });
        ui.separator();

        let comp = self.active_company().clone();
        let fin = crate::accounting::compute_financials(&comp, false);
        let actual_rev = fin.sales_total + fin.direct_income + fin.indirect_income;
        let actual_exp = fin.purchase_total + fin.direct_expense + fin.indirect_expense;
        let sv: Vec<ScenarioVoucher> = comp
            .vouchers
            .iter()
            .filter(|v| {
                !v.is_cancelled
                    && (v.is_optional
                        || v.is_post_dated
                        || matches!(
                            v.voucher_type,
                            VoucherType::ReversingJournal | VoucherType::Memorandum
                        ))
            })
            .map(|v| {
                let kind = match v.voucher_type {
                    VoucherType::ReversingJournal => ScenarioVoucherKind::ReversingJournal,
                    VoucherType::Memorandum => ScenarioVoucherKind::Memorandum,
                    _ => ScenarioVoucherKind::Optional,
                };
                ScenarioVoucher {
                    id: v.id.clone(),
                    kind,
                    revenue_delta: if v.voucher_type == VoucherType::Sales {
                        v.total_taxable
                    } else {
                        Decimal::ZERO
                    },
                    expense_delta: if v.voucher_type != VoucherType::Sales {
                        v.total_taxable
                    } else {
                        Decimal::ZERO
                    },
                }
            })
            .collect();

        let mut del_idx = None;
        for (idx, sc) in comp.erp_scenarios.iter().enumerate() {
            let res = compute_scenario_pnl(sc, actual_rev, actual_exp, &sv);
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.strong(&sc.name);
                    if ui.small_button("🗑").clicked() {
                        del_idx = Some(idx);
                    }
                });
                ui.label(format!(
                    "Projected Revenue: ₹{}  |  Expense: ₹{}  |  Net Profit: ₹{}",
                    res.total_revenue.round_dp(2),
                    res.total_expense.round_dp(2),
                    res.net_profit.round_dp(2)
                ));
            });
        }
        if let Some(di) = del_idx {
            self.active_company_mut().erp_scenarios.remove(di);
            self.persist();
        }
    }

    fn draw_exceptions_tab(&mut self, ui: &mut Ui) {
        let comp = self.active_company();
        let fin = crate::accounting::compute_financials(comp, false);
        let stock_in: Vec<(String, String, Decimal, Decimal)> = fin
            .stock_summary
            .iter()
            .map(|s| (s.item_id.clone(), s.name.clone(), s.closing_qty, s.closing_value))
            .collect();
        let ledger_in: Vec<(String, String, Decimal)> = fin
            .trial_balance
            .iter()
            .map(|l| (l.ledger_id.clone(), l.ledger_name.clone(), l.closing_dr - l.closing_cr))
            .collect();
        let party_in: Vec<(String, String, String)> = comp
            .ledgers
            .iter()
            .map(|l| (l.id.clone(), l.name.clone(), l.gstin.clone()))
            .collect();

        let mut rows = detect_negative_stock(&stock_in);
        rows.extend(detect_negative_ledgers(&ledger_in));
        rows.extend(detect_invalid_gstin(&party_in));

        if rows.is_empty() {
            ui.colored_label(
                Color32::DARK_GREEN,
                "No negative stock, negative ledgers, or invalid GSTINs found.",
            );
            return;
        }
        ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("exceptions_grid").striped(true).show(ui, |ui| {
                ui.strong("Exception Type");
                ui.strong("Entity / Details");
                ui.strong("Amount");
                ui.end_row();
                for r in &rows {
                    ui.colored_label(Color32::RED, format!("{:?}", r.kind));
                    ui.label(&r.label);
                    ui.label(format!("₹ {}", r.amount.round_dp(2)));
                    ui.end_row();
                }
            });
        });
    }

    fn draw_columnar_register_tab(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.parity_ui.columnar_is_purchase, false, "Sales Columnar Register");
            ui.selectable_value(&mut self.parity_ui.columnar_is_purchase, true, "Purchase Columnar Register");
        });
        let vtype = if self.parity_ui.columnar_is_purchase {
            VoucherType::Purchase
        } else {
            VoucherType::Sales
        };
        let comp = self.active_company();
        ScrollArea::both().show(ui, |ui| {
            egui::Grid::new("columnar_reg_grid").striped(true).show(ui, |ui| {
                for h in ["Date", "Vch No", "Party", "Taxable", "CGST", "SGST", "IGST", "Cess", "Total"] {
                    ui.strong(h);
                }
                ui.end_row();
                for v in comp.vouchers.iter().filter(|v| !v.is_cancelled && v.voucher_type == vtype) {
                    let party = comp
                        .ledgers
                        .iter()
                        .find(|l| l.id == v.party_ledger_id)
                        .map(|l| l.name.as_str())
                        .unwrap_or(&v.party_ledger_id);
                    ui.label(&v.date);
                    ui.label(&v.voucher_number);
                    ui.label(party);
                    ui.label(v.total_taxable.round_dp(2).to_string());
                    ui.label(v.total_cgst.round_dp(2).to_string());
                    ui.label(v.total_sgst.round_dp(2).to_string());
                    ui.label(v.total_igst.round_dp(2).to_string());
                    ui.label(v.total_cess.round_dp(2).to_string());
                    ui.strong(v.grand_total.round_dp(2).to_string());
                    ui.end_row();
                }
            });
        });
    }

    fn draw_cash_bank_book_tab(&mut self, ui: &mut Ui) {
        let comp = self.active_company().clone();
        let bank_ledgers: Vec<_> = comp
            .ledgers
            .iter()
            .filter(|l| l.group.to_lowercase().contains("bank") || l.group.to_lowercase().contains("cash"))
            .collect();
        if self.parity_ui.cash_bank_ledger_id.is_empty() {
            if let Some(first) = bank_ledgers.first() {
                self.parity_ui.cash_bank_ledger_id = first.id.clone();
            }
        }
        egui::ComboBox::from_label("Cash / Bank Account")
            .selected_text(
                bank_ledgers
                    .iter()
                    .find(|l| l.id == self.parity_ui.cash_bank_ledger_id)
                    .map(|l| l.name.as_str())
                    .unwrap_or("Select Account"),
            )
            .show_ui(ui, |ui| {
                for l in &bank_ledgers {
                    ui.selectable_value(&mut self.parity_ui.cash_bank_ledger_id, l.id.clone(), &l.name);
                }
            });

        let mut monthly: BTreeMap<String, (Decimal, Decimal)> = BTreeMap::new();
        for v in comp.vouchers.iter().filter(|v| !v.is_cancelled) {
            let month = v.date.get(0..7).unwrap_or("Unknown").to_string();
            for le in &v.entries {
                if le.ledger_id == self.parity_ui.cash_bank_ledger_id {
                    let e = monthly.entry(month.clone()).or_insert((Decimal::ZERO, Decimal::ZERO));
                    if le.drcr == crate::models::DrCr::Dr {
                        e.0 += le.amount;
                    } else {
                        e.1 += le.amount;
                    }
                }
            }
        }
        let mut running = Decimal::ZERO;
        egui::Grid::new("cash_bank_monthly_grid").striped(true).show(ui, |ui| {
            ui.strong("Month");
            ui.strong("Receipts (Dr)");
            ui.strong("Payments (Cr)");
            ui.strong("Closing");
            ui.end_row();
            for (m, (dr, cr)) in monthly {
                running += dr - cr;
                ui.label(m);
                ui.label(format!("₹ {}", dr.round_dp(2)));
                ui.label(format!("₹ {}", cr.round_dp(2)));
                ui.strong(format!("₹ {}", running.round_dp(2)));
                ui.end_row();
            }
        });
    }

    fn draw_schedule_iii_tab(&mut self, ui: &mut Ui) {
        let fin = crate::accounting::compute_financials(self.active_company(), false);
        let rows = [
            ("I", "Share Capital / Owner Equity", fin.capital_total),
            ("II", "Total Liabilities", fin.total_liabilities),
            ("III", "Current Liabilities", fin.current_liabilities),
            ("IV", "Total Assets", fin.total_assets),
            ("V", "Current Assets", fin.current_assets),
            ("VI", "Trade Receivables (Debtors)", fin.debtors_total),
            ("VII", "Trade Payables (Creditors)", fin.creditors_total),
            ("VIII", "Cash & Bank Balances", fin.cash_and_bank),
            ("IX", "Revenue from Operations", fin.sales_total),
            ("X", "Profit / (Loss) for the Period", fin.net_profit),
        ];
        egui::Grid::new("sch_iii_grid").striped(true).show(ui, |ui| {
            ui.strong("Note");
            ui.strong("Schedule III Division I Head");
            ui.strong("Current Year (₹)");
            ui.end_row();
            for (note, head, amt) in rows {
                ui.label(note);
                ui.label(head);
                ui.strong(format!("₹ {}", amt.round_dp(2)));
                ui.end_row();
            }
        });
    }

    fn draw_msme_43bh_tab(&mut self, ui: &mut Ui) {
        if self.parity_ui.msme_bill_date.is_empty() {
            self.parity_ui.msme_bill_date = "2026-11-01".into();
        }
        if self.parity_ui.msme_unpaid_amt.is_empty() {
            self.parity_ui.msme_unpaid_amt = "50000".into();
        }
        let as_of = chrono::Local::now().date_naive();
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.parity_ui.msme_type_idx, 0, "Micro");
            ui.selectable_value(&mut self.parity_ui.msme_type_idx, 1, "Small");
            ui.selectable_value(&mut self.parity_ui.msme_type_idx, 2, "Medium");
            ui.checkbox(&mut self.parity_ui.msme_written_agreement, "45-Day Written Agreement");
            ui.label("Bill Date:");
            ui.add(egui::TextEdit::singleline(&mut self.parity_ui.msme_bill_date).desired_width(92.0));
            ui.label("Unpaid ₹:");
            ui.add(egui::TextEdit::singleline(&mut self.parity_ui.msme_unpaid_amt).desired_width(88.0));
        });
        let mtype = match self.parity_ui.msme_type_idx {
            0 => "Micro",
            1 => "Small",
            _ => "Medium",
        };
        if let Ok(bdate) = NaiveDate::parse_from_str(self.parity_ui.msme_bill_date.trim(), "%Y-%m-%d") {
            let st = evaluate_msme_43bh(
                mtype,
                self.parity_ui.msme_written_agreement,
                bdate,
                as_of,
                parse_dec(&self.parity_ui.msme_unpaid_amt),
            );
            ui.add_space(6.0);
            match st {
                Msme43bhStatus::DisallowedOverdue { due_date, overdue_days } => {
                    ui.colored_label(
                        Color32::RED,
                        format!("DISALLOWED u/s 43B(h) — OVERDUE by {overdue_days} day(s) (Due {due_date})"),
                    );
                }
                Msme43bhStatus::WithinDueDate { due_date, days_left } => {
                    ui.colored_label(
                        Color32::DARK_GREEN,
                        format!("Within Due Date — {days_left} day(s) left (Due {due_date})"),
                    );
                }
                Msme43bhStatus::NotApplicable => {
                    ui.label("Not applicable (only unpaid Micro/Small enterprise invoices).");
                }
            }
        }
    }

    fn draw_cost_categories_tab(&mut self, ui: &mut Ui, pal: &UiPalette) {
        ui.strong("Cost Categories");
        ui.horizontal_wrapped(|ui| {
            ui.label("Name:");
            ui.add(
                egui::TextEdit::singleline(&mut self.parity_ui.cc_cat_name)
                    .hint_text("Departments")
                    .desired_width(140.0),
            );
            ui.checkbox(&mut self.parity_ui.cc_alloc_rev, "Allocate Revenue");
            ui.checkbox(&mut self.parity_ui.cc_alloc_non_rev, "Allocate Non-Revenue");
            if primary_button(ui, pal, "Add Category").clicked() {
                let nm = if self.parity_ui.cc_cat_name.trim().is_empty() {
                    format!("Category {}", self.active_company().cost_categories.len() + 1)
                } else {
                    self.parity_ui.cc_cat_name.trim().to_string()
                };
                let alloc_rev = self.parity_ui.cc_alloc_rev;
                let alloc_non_rev = self.parity_ui.cc_alloc_non_rev;
                let id = crate::models::next_unique_id("ccat");
                self.active_company_mut().cost_categories.push(CostCategory {
                    id: id.clone(),
                    name: nm,
                    allocate_revenue_items: alloc_rev,
                    allocate_non_revenue_items: alloc_non_rev,
                });
                if self.parity_ui.cc_class_cat_id.is_empty() {
                    self.parity_ui.cc_class_cat_id = id;
                }
                self.parity_ui.cc_cat_name.clear();
                self.persist();
                self.set_status("Cost category added.", false);
            }
        });

        let cats = self.active_company().cost_categories.clone();
        let mut del_cat = None;
        if !cats.is_empty() {
            egui::Grid::new("cost_cat_grid").striped(true).show(ui, |ui| {
                ui.strong("Category");
                ui.strong("Revenue");
                ui.strong("Non-Revenue");
                ui.strong("");
                ui.end_row();
                for (i, c) in cats.iter().enumerate() {
                    ui.label(&c.name);
                    ui.label(if c.allocate_revenue_items { "Yes" } else { "No" });
                    ui.label(if c.allocate_non_revenue_items { "Yes" } else { "No" });
                    if ui.small_button("🗑").clicked() {
                        del_cat = Some(i);
                    }
                    ui.end_row();
                }
            });
        }
        if let Some(i) = del_cat {
            self.active_company_mut().cost_categories.remove(i);
            self.persist();
        }

        ui.separator();
        ui.strong("Cost Centre Classes (Auto-Allocation Rules)");
        ui.horizontal_wrapped(|ui| {
            let selected_cat_label = cats
                .iter()
                .find(|c| c.id == self.parity_ui.cc_class_cat_id)
                .map(|c| c.name.as_str())
                .unwrap_or("Select Category");
            egui::ComboBox::from_id_salt("cc_class_cat_combo")
                .selected_text(selected_cat_label)
                .show_ui(ui, |ui| {
                    for c in &cats {
                        ui.selectable_value(&mut self.parity_ui.cc_class_cat_id, c.id.clone(), &c.name);
                    }
                });
            ui.label("Class:");
            ui.add(
                egui::TextEdit::singleline(&mut self.parity_ui.cc_class_name)
                    .hint_text("HQ Split")
                    .desired_width(120.0),
            );
            ui.label("Rules (id:pct, ...):");
            ui.add(
                egui::TextEdit::singleline(&mut self.parity_ui.cc_class_rules_raw)
                    .hint_text("cc_sales:60, cc_ops:40")
                    .desired_width(180.0),
            );
            ui.label("Preview ₹:");
            ui.add(
                egui::TextEdit::singleline(&mut self.parity_ui.cc_preview_amount)
                    .hint_text("10000")
                    .desired_width(80.0),
            );
            if primary_button(ui, pal, "Add Class").clicked() {
                let mut rules = Vec::new();
                for pair in self.parity_ui.cc_class_rules_raw.split(',') {
                    let mut parts = pair.split(':');
                    if let (Some(cid), Some(pct)) = (parts.next(), parts.next()) {
                        let cid = cid.trim();
                        if !cid.is_empty() {
                            rules.push(CostCentreAllocationRule {
                                cost_centre_id: cid.to_string(),
                                percentage: parse_dec(pct),
                            });
                        }
                    }
                }
                if rules.is_empty() {
                    self.set_status("Provide at least one rule in format cost_centre:pct.", true);
                } else {
                    let test_amt = {
                        let a = parse_dec(&self.parity_ui.cc_preview_amount);
                        if a > Decimal::ZERO { a } else { Decimal::from(10000) }
                    };
                    let nm = if self.parity_ui.cc_class_name.trim().is_empty() {
                        format!("Class {}", self.active_company().cost_centre_classes.len() + 1)
                    } else {
                        self.parity_ui.cc_class_name.trim().to_string()
                    };
                    let cls = CostCentreClass {
                        id: crate::models::next_unique_id("ccls"),
                        category_id: self.parity_ui.cc_class_cat_id.clone(),
                        name: nm,
                        rules,
                    };
                    match allocate_by_cost_class(&cls, test_amt) {
                        Ok(_) => {
                            self.active_company_mut().cost_centre_classes.push(cls);
                            self.parity_ui.cc_class_name.clear();
                            self.parity_ui.cc_class_rules_raw.clear();
                            self.persist();
                            self.set_status("Cost centre class saved.", false);
                        }
                        Err(e) => self.set_status(e, true),
                    }
                }
            }
        });

        let classes = self.active_company().cost_centre_classes.clone();
        let preview_amt = {
            let a = parse_dec(&self.parity_ui.cc_preview_amount);
            if a > Decimal::ZERO { a } else { Decimal::from(10000) }
        };
        let mut del_cls = None;
        if !classes.is_empty() {
            egui::Grid::new("cost_cls_grid").striped(true).show(ui, |ui| {
                ui.strong("Class");
                ui.strong("Category");
                ui.strong(format!("Allocation Preview (₹{preview_amt})"));
                ui.strong("");
                ui.end_row();
                for (i, cls) in classes.iter().enumerate() {
                    let cat_name = cats
                        .iter()
                        .find(|c| c.id == cls.category_id)
                        .map(|c| c.name.as_str())
                        .unwrap_or("—");
                    ui.label(&cls.name);
                    ui.label(cat_name);
                    match allocate_by_cost_class(cls, preview_amt) {
                        Ok(splits) => {
                            let s: Vec<String> = splits.iter().map(|(k, v)| format!("{k}: ₹{v}")).collect();
                            ui.label(s.join(" | "));
                        }
                        Err(e) => {
                            ui.colored_label(Color32::RED, e);
                        }
                    }
                    if ui.small_button("🗑").clicked() {
                        del_cls = Some(i);
                    }
                    ui.end_row();
                }
            });
        }
        if let Some(i) = del_cls {
            self.active_company_mut().cost_centre_classes.remove(i);
            self.persist();
        }
    }

    fn draw_forex_adjustment_tab(&mut self, ui: &mut Ui, pal: &UiPalette) {
        let ledgers: Vec<(String, String)> = self
            .active_company()
            .ledgers
            .iter()
            .map(|l| (l.id.clone(), l.name.clone()))
            .collect();
        if self.parity_ui.fx_party_ledger_id.is_empty() {
            if let Some((id, _)) = ledgers.first() {
                self.parity_ui.fx_party_ledger_id = id.clone();
            }
        }
        if self.parity_ui.fx_gain_loss_ledger_id.is_empty() {
            if let Some((id, _)) = ledgers
                .iter()
                .find(|(_, n)| {
                    let lo = n.to_lowercase();
                    lo.contains("forex") || lo.contains("exchange")
                })
                .or_else(|| ledgers.get(1))
                .or_else(|| ledgers.first())
            {
                self.parity_ui.fx_gain_loss_ledger_id = id.clone();
            }
        }
        if self.parity_ui.fx_date.is_empty() {
            self.parity_ui.fx_date = self.active_date.clone();
        }

        ui.strong("Unrealized Forex Gain / Loss Adjustment Journal");
        ui.horizontal_wrapped(|ui| {
            let p_name = ledgers
                .iter()
                .find(|(id, _)| *id == self.parity_ui.fx_party_ledger_id)
                .map(|(_, n)| n.as_str())
                .unwrap_or("Party Ledger");
            egui::ComboBox::from_id_salt("fx_party_combo")
                .selected_text(p_name)
                .show_ui(ui, |ui| {
                    for (id, n) in &ledgers {
                        ui.selectable_value(&mut self.parity_ui.fx_party_ledger_id, id.clone(), n);
                    }
                });

            let gl_name = ledgers
                .iter()
                .find(|(id, _)| *id == self.parity_ui.fx_gain_loss_ledger_id)
                .map(|(_, n)| n.as_str())
                .unwrap_or("Forex Gain/Loss Ledger");
            egui::ComboBox::from_id_salt("fx_gl_combo")
                .selected_text(gl_name)
                .show_ui(ui, |ui| {
                    for (id, n) in &ledgers {
                        ui.selectable_value(&mut self.parity_ui.fx_gain_loss_ledger_id, id.clone(), n);
                    }
                });

            ui.checkbox(&mut self.parity_ui.fx_is_receivable, "Receivable");
            ui.label("Date:");
            ui.add(egui::TextEdit::singleline(&mut self.parity_ui.fx_date).desired_width(92.0));
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("Foreign Amt:");
            ui.add(
                egui::TextEdit::singleline(&mut self.parity_ui.fx_foreign_amount)
                    .hint_text("1000")
                    .desired_width(88.0),
            );
            ui.label("Booked Rate:");
            ui.add(
                egui::TextEdit::singleline(&mut self.parity_ui.fx_booked_rate)
                    .hint_text("83.00")
                    .desired_width(72.0),
            );
            ui.label("Closing Rate:");
            ui.add(
                egui::TextEdit::singleline(&mut self.parity_ui.fx_closing_rate)
                    .hint_text("84.50")
                    .desired_width(72.0),
            );
        });

        let amt = parse_dec(&self.parity_ui.fx_foreign_amount);
        let booked = parse_dec(&self.parity_ui.fx_booked_rate);
        let closing = parse_dec(&self.parity_ui.fx_closing_rate);
        let preview = compute_forex_adjustment_journal(
            &self.parity_ui.fx_party_ledger_id,
            &self.parity_ui.fx_gain_loss_ledger_id,
            amt,
            booked,
            closing,
            self.parity_ui.fx_is_receivable,
        );

        ui.add_space(6.0);
        match preview {
            None => {
                ui.label("No unrealized forex difference at the given rates.");
            }
            Some(lines) => {
                egui::Grid::new("fx_preview_grid").striped(true).show(ui, |ui| {
                    ui.strong("Ledger");
                    ui.strong("Debit (₹)");
                    ui.strong("Credit (₹)");
                    ui.end_row();
                    for ln in &lines {
                        let lname = ledgers
                            .iter()
                            .find(|(id, _)| *id == ln.ledger_id)
                            .map(|(_, n)| n.as_str())
                            .unwrap_or(&ln.ledger_id);
                        ui.label(lname);
                        ui.label(ln.debit.round_dp(2).to_string());
                        ui.label(ln.credit.round_dp(2).to_string());
                        ui.end_row();
                    }
                });
                ui.add_space(6.0);
                if primary_button(ui, pal, "Post Forex Journal").clicked() {
                    let total = lines[0].debit.max(lines[0].credit);
                    let count = self
                        .active_company()
                        .vouchers
                        .iter()
                        .filter(|v| v.voucher_type == VoucherType::Journal)
                        .count()
                        + 1;
                    let vno = format!("FXJ/26-27/{count:03}");
                    let entries: Vec<VoucherLedgerEntry> = lines
                        .iter()
                        .map(|ln| {
                            let (drcr, amount) = if ln.debit > Decimal::ZERO {
                                (DrCr::Dr, ln.debit)
                            } else {
                                (DrCr::Cr, ln.credit)
                            };
                            VoucherLedgerEntry {
                                ledger_id: ln.ledger_id.clone(),
                                drcr,
                                amount,
                                cost_centre: String::new(),
                            }
                        })
                        .collect();
                    let v = Voucher {
                        id: crate::models::next_unique_id("v_fx"),
                        voucher_type: VoucherType::Journal,
                        voucher_number: vno.clone(),
                        date: self.parity_ui.fx_date.trim().to_string(),
                        mode: VoucherMode::AsVoucher,
                        entries,
                        total_taxable: total,
                        grand_total: total,
                        narration: format!(
                            "Unrealized forex adjustment ({amt} @ {booked} → {closing}, {})",
                            if self.parity_ui.fx_is_receivable { "Receivable" } else { "Payable" }
                        ),
                        ..Default::default()
                    };
                    self.active_company_mut().vouchers.push(v);
                    self.persist();
                    self.set_status(format!("Posted Forex Adjustment Journal {vno} (₹{total})."), false);
                }
            }
        }
    }

    // =========================================================================
    // SCREEN 2: INVENTORY PARITY HUB
    // =========================================================================
    pub fn draw_parity_inventory(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(
            RichText::new("Inventory Parity: Valuation, Ageing & Price Lists")
                .size(pal.heading_font_size)
                .strong(),
        );
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.parity_ui.inv_tab, 0, "Stock Valuation Comparison");
            ui.selectable_value(&mut self.parity_ui.inv_tab, 1, "Stock Ageing & Movement");
            ui.selectable_value(&mut self.parity_ui.inv_tab, 2, "Slab Price Lists");
        });
        ui.separator();

        let comp = self.active_company().clone();
        match self.parity_ui.inv_tab {
            0 => {
                egui::Grid::new("val_comp_grid").striped(true).show(ui, |ui| {
                    for h in ["Stock Item", "Closing Qty", "FIFO (₹)", "LIFO (₹)", "Weighted Avg (₹)", "Last Purchase (₹)"] {
                        ui.strong(h);
                    }
                    ui.end_row();
                    for item in &comp.stock_items {
                        let mut moves = vec![StockLotMove {
                            is_inward: true,
                            actual_qty: item.opening_qty,
                            billed_qty: item.opening_qty,
                            unit_rate: item.opening_rate,
                        }];
                        for v in comp.vouchers.iter().filter(|v| !v.is_cancelled) {
                            let is_in = matches!(
                                v.voucher_type,
                                VoucherType::Purchase | VoucherType::ReceiptNote | VoucherType::CreditNote
                            );
                            for line in &v.items {
                                if line.stock_item_id == item.id {
                                    moves.push(StockLotMove {
                                        is_inward: is_in,
                                        actual_qty: line.qty,
                                        billed_qty: line.qty,
                                        unit_rate: line.rate,
                                    });
                                }
                            }
                        }
                        let (q, fifo) = compute_stock_valuation(StockValuationMethod::Fifo, &moves);
                        let (_, lifo) = compute_stock_valuation(StockValuationMethod::Lifo, &moves);
                        let (_, wavg) = compute_stock_valuation(StockValuationMethod::WeightedAverage, &moves);
                        let (_, lpc) = compute_stock_valuation(StockValuationMethod::LastPurchaseCost, &moves);
                        ui.label(&item.name);
                        ui.label(q.round_dp(2).to_string());
                        ui.label(fifo.round_dp(2).to_string());
                        ui.label(lifo.round_dp(2).to_string());
                        ui.label(wavg.round_dp(2).to_string());
                        ui.label(lpc.round_dp(2).to_string());
                        ui.end_row();
                    }
                });
            }
            1 => {
                let today = chrono::Local::now().date_naive();
                let mut lots_by_age: Vec<(NaiveDate, Decimal)> = Vec::new();
                for v in comp.vouchers.iter().filter(|v| !v.is_cancelled && v.voucher_type == VoucherType::Purchase) {
                    if let Ok(d) = NaiveDate::parse_from_str(&v.date, "%Y-%m-%d") {
                        lots_by_age.push((d, v.total_taxable));
                    }
                }
                let buckets = compute_stock_ageing_buckets(&lots_by_age, today);
                let mov = classify_movement(Decimal::from(comp.vouchers.len() as i64), Decimal::from(10));
                ui.label(format!(
                    "0–30d: ₹{}  |  31–60d: ₹{}  |  61–90d: ₹{}  |  90+d: ₹{}  |  Total: ₹{}  |  Movement: {:?}",
                    buckets.days_0_30, buckets.days_31_60, buckets.days_61_90, buckets.days_over_90, buckets.total(), mov
                ));
            }
            _ => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Level:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.pl_level).hint_text("Wholesale").desired_width(90.0));
                    ui.label("Item ID:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.pl_item_id).hint_text("item_1").desired_width(90.0));
                    ui.label("From Qty:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.pl_from_qty).hint_text("10").desired_width(58.0));
                    ui.label("Rate ₹:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.pl_rate).hint_text("95").desired_width(68.0));
                    ui.label("Disc %:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.pl_disc_pct).hint_text("5").desired_width(48.0));
                    if primary_button(ui, &pal, "Add Slab").clicked() {
                        self.parity_ui.price_slabs.push(PriceSlab {
                            price_level: if self.parity_ui.pl_level.trim().is_empty() { "Wholesale".into() } else { self.parity_ui.pl_level.trim().into() },
                            stock_item_id: self.parity_ui.pl_item_id.trim().into(),
                            effective_from: chrono::Local::now().date_naive(),
                            from_qty: parse_dec(&self.parity_ui.pl_from_qty),
                            to_qty: None,
                            rate: parse_dec(&self.parity_ui.pl_rate),
                            discount_pct: parse_dec(&self.parity_ui.pl_disc_pct),
                        });
                    }
                });
                ui.separator();
                let mut del_idx = None;
                for (idx, s) in self.parity_ui.price_slabs.iter().enumerate() {
                    let hit = lookup_slab_rate(&self.parity_ui.price_slabs, &s.price_level, &s.stock_item_id, chrono::Local::now().date_naive(), s.from_qty);
                    ui.horizontal(|ui| {
                        ui.label(format!("[{}] Item={} FromQty={} Rate=₹{} Disc={}% (Lookup: {:?})", s.price_level, s.stock_item_id, s.from_qty, s.rate, s.discount_pct, hit));
                        if ui.small_button("🗑").clicked() {
                            del_idx = Some(idx);
                        }
                    });
                }
                if let Some(di) = del_idx {
                    self.parity_ui.price_slabs.remove(di);
                }
            }
        }
    }

    // =========================================================================
    // SCREEN 3: GST & IMS COMPLIANCE HUB
    // =========================================================================
    pub fn draw_parity_gst_compliance(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(
            RichText::new("GST, IMS & Joint Cancellation Hub")
                .size(pal.heading_font_size)
                .strong(),
        );
        {
            let (gst_regs, g1_cdnr, g1_11a, g1_11b, g1_eco, out_tax, itc, net_pay, matched_v) = {
                let comp = self.active_company();
                let g1 = crate::gst::compute_gstr1(comp, &self.gst_period);
                let g3 = crate::gst::compute_gstr3b(comp, &self.gst_period);
                let mv = if self.parity_ui.gstin_filter_id.is_empty() {
                    0
                } else {
                    tcraft_acct_parity::filter_by_gstin(
                        &comp.vouchers,
                        &self.parity_ui.gstin_filter_id,
                        |v| v.gstin_id.as_deref().unwrap_or(""),
                    )
                    .len()
                };
                (
                    comp.gst_registrations.clone(),
                    g1.cdnr_count,
                    g1.adv_11a_count,
                    g1.adv_11b_count,
                    g1.eco_9_5_count,
                    g3.outward_cgst + g3.outward_sgst + g3.outward_igst + g3.outward_cess,
                    g3.itc_cgst + g3.itc_sgst + g3.itc_igst + g3.itc_cess,
                    g3.net_payable_cgst + g3.net_payable_sgst + g3.net_payable_igst + g3.net_payable_cess,
                    mv,
                )
            };
            egui::Frame::group(ui.style())
                .fill(pal.card)
                .inner_margin(6.0)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong("TCraft Core ↔ ERP GST:");
                        ui.label(format!("Out Tax ₹{:.2}", out_tax));
                        ui.separator();
                        ui.label(format!("ITC ₹{:.2}", itc));
                        ui.separator();
                        ui.label(format!("Net ₹{:.2}", net_pay));
                        ui.separator();
                        ui.label(format!(
                            "CDNR: {} | 11A: {} | 11B: {} | ECO 9(5): {}",
                            g1_cdnr, g1_11a, g1_11b, g1_eco
                        ));
                        ui.separator();
                        if !gst_regs.is_empty() {
                            let cur_lbl = if self.parity_ui.gstin_filter_id.is_empty() {
                                "All GSTINs".to_string()
                            } else {
                                gst_regs
                                    .iter()
                                    .find(|g| g.id == self.parity_ui.gstin_filter_id)
                                    .map(|g| format!("{} ({})", g.state_code, g.gstin))
                                    .unwrap_or_else(|| "All GSTINs".to_string())
                            };
                            egui::ComboBox::from_id_salt("parity_gstin_filter_combo")
                                .selected_text(cur_lbl)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.parity_ui.gstin_filter_id, String::new(), "All GSTINs");
                                    for g in &gst_regs {
                                        ui.selectable_value(
                                            &mut self.parity_ui.gstin_filter_id,
                                            g.id.clone(),
                                            format!("{} ({})", g.state_code, g.gstin),
                                        );
                                    }
                                });
                            if !self.parity_ui.gstin_filter_id.is_empty() {
                                ui.label(format!("({matched_v} vch)"));
                            }
                        }
                        if ui.small_button("Open GSTR-1 / 3B").clicked() {
                            self.navigate(super::Screen::GstReturns);
                        }
                        if ui.small_button("Open GSTR-2B").clicked() {
                            self.navigate(super::Screen::Gstr2bReconcile);
                        }
                    });
                });
        }
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.parity_ui.gst_tab, 0, "GSTR-3B JSON & GSTR-9");
            ui.selectable_value(&mut self.parity_ui.gst_tab, 1, "IMS Action & ITC Reduction");
            ui.selectable_value(&mut self.parity_ui.gst_tab, 2, "Uncertain & Joint Cancel");
            ui.selectable_value(&mut self.parity_ui.gst_tab, 3, "GSTR-2A Recon & GSTIN Fetch");
            ui.selectable_value(&mut self.parity_ui.gst_tab, 4, "UAE / GCC e-Invoice");
        });
        ui.separator();

        match self.parity_ui.gst_tab {
            0 => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Period (MMYYYY):");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.gstr3b_period).hint_text("122026").desired_width(88.0));
                    if primary_button(ui, &pal, "Generate GSTR-3B Portal JSON").clicked() {
                        let comp = self.active_company();
                        let g3 = crate::gst::compute_gstr3b(comp, &self.parity_ui.gstr3b_period);
                        let out_tax = g3.outward_cgst + g3.outward_sgst + g3.outward_igst + g3.outward_cess;
                        let itc = g3.itc_cgst + g3.itc_sgst + g3.itc_igst + g3.itc_cess;
                        self.parity_ui.generated_output_preview = build_gstr3b_portal_json(
                            &comp.features.gstin,
                            &self.parity_ui.gstr3b_period,
                            g3.outward_taxable,
                            out_tax,
                            itc,
                            Decimal::ZERO,
                        );
                    }
                    if ui.button("Compute GSTR-9 Summary").clicked() {
                        let g3 = crate::gst::compute_gstr3b(self.active_company(), "");
                        let out_tax = g3.outward_cgst + g3.outward_sgst + g3.outward_igst + g3.outward_cess;
                        let itc = g3.itc_cgst + g3.itc_sgst + g3.itc_igst + g3.itc_cess;
                        let s9 = build_gstr9_summary(g3.outward_taxable, out_tax, itc);
                        self.parity_ui.generated_output_preview = format!("{s9:#?}");
                    }
                });
                ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.parity_ui.generated_output_preview)
                            .code_editor()
                            .desired_width(f32::INFINITY),
                    );
                });
            }
            1 => {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.parity_ui.ims_action_idx, 0, "Accept");
                    ui.selectable_value(&mut self.parity_ui.ims_action_idx, 1, "Reject");
                    ui.selectable_value(&mut self.parity_ui.ims_action_idx, 2, "Pending");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Supplier Tax ₹:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.ims_supplier_tax).desired_width(88.0));
                    ui.label("Declared ITC ₹:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.ims_declared_itc).desired_width(88.0));
                    ui.label("Remarks:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.ims_remarks).desired_width(150.0));
                    if primary_button(ui, &pal, "Validate IMS Action").clicked() {
                        let act = match self.parity_ui.ims_action_idx {
                            0 => ImsAction::Accept,
                            1 => ImsAction::Reject,
                            _ => ImsAction::Pending,
                        };
                        match validate_ims_action_and_itc(
                            act,
                            parse_dec(&self.parity_ui.ims_supplier_tax),
                            parse_dec(&self.parity_ui.ims_declared_itc),
                            &self.parity_ui.ims_remarks,
                        ) {
                            Ok(red) => self.set_status(format!("IMS action valid. ITC reduction: ₹{red}"), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                });
            }
            3 => {
                ui.strong("Portal GSTIN Checksum Verify & Decoder");
                ui.horizontal_wrapped(|ui| {
                    ui.label("GSTIN:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.parity_ui.gstin_lookup_input)
                            .hint_text("27ABCDE1234F1Z5")
                            .desired_width(160.0),
                    );
                    if primary_button(ui, &pal, "Fetch / Verify GSTIN").clicked() {
                        match crate::gst::fetch_gstin_portal_profile(&self.parity_ui.gstin_lookup_input) {
                            Ok(prof) => {
                                self.parity_ui.gstin_lookup_result = format!(
                                    "GSTIN: {}  |  State: {} ({})  |  PAN: {}  |  Type: {}  |  {} ({})",
                                    prof.gstin, prof.state_name, prof.state_code, prof.pan, prof.constitution, prof.status, prof.source
                                );
                                self.set_status("GSTIN verified.", false);
                            }
                            Err(e) => {
                                self.parity_ui.gstin_lookup_result = format!("Invalid GSTIN: {e}");
                                self.set_status(e, true);
                            }
                        }
                    }
                });
                if !self.parity_ui.gstin_lookup_result.is_empty() {
                    ui.label(&self.parity_ui.gstin_lookup_result);
                }

                ui.separator();
                ui.strong("GSTR-2A vs Books Reconciliation");
                ui.label("Paste rows as CSV: supplier_gstin,supplier_name,invoice_no,invoice_date,taxable_value,total_tax");
                ui.horizontal(|ui| {
                    if ui.small_button("Load Sample 2A Rows").clicked() {
                        self.parity_ui.gstr2a_csv_input =
                            "27ABCDE1234F1Z5,Acme Supplies,PUR/26-27/001,2026-12-01,10000,1800\n\
                             29PQRSX5678K1Z2,South Traders,PUR/26-27/999,2026-12-05,5000,900"
                                .to_string();
                    }
                });
                ui.add(
                    egui::TextEdit::multiline(&mut self.parity_ui.gstr2a_csv_input)
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .code_editor(),
                );
                let mut g2a_records = Vec::new();
                for line in self.parity_ui.gstr2a_csv_input.lines() {
                    let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                    if parts.len() >= 6 {
                        g2a_records.push(crate::gst::Gstr2aRecord {
                            supplier_gstin: parts[0].to_string(),
                            supplier_name: parts[1].to_string(),
                            invoice_no: parts[2].to_string(),
                            invoice_date: parts[3].to_string(),
                            taxable_value: parse_dec(parts[4]),
                            total_tax: parse_dec(parts[5]),
                        });
                    }
                }
                let filter_opt = if self.parity_ui.gstin_filter_id.is_empty() {
                    None
                } else {
                    Some(self.parity_ui.gstin_filter_id.as_str())
                };
                let recon = crate::gst::reconcile_gstr2a_against_books(
                    self.active_company(),
                    &g2a_records,
                    filter_opt,
                );
                ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    egui::Grid::new("gstr2a_recon_grid").striped(true).show(ui, |ui| {
                        for h in ["Invoice No", "Supplier", "2A Taxable", "2A Tax", "Books Taxable", "Books Tax", "Status"] {
                            ui.strong(h);
                        }
                        ui.end_row();
                        for r in &recon {
                            ui.label(&r.invoice_no);
                            ui.label(if r.supplier_gstin.is_empty() {
                                r.supplier_name.clone()
                            } else {
                                format!("{} ({})", r.supplier_name, r.supplier_gstin)
                            });
                            ui.label(r.portal_taxable.round_dp(2).to_string());
                            ui.label(r.portal_tax.round_dp(2).to_string());
                            ui.label(r.books_taxable.round_dp(2).to_string());
                            ui.label(r.books_tax.round_dp(2).to_string());
                            let col = match r.status {
                                crate::gst::Gstr2aReconStatus::Matched => Color32::DARK_GREEN,
                                crate::gst::Gstr2aReconStatus::ValueMismatch => Color32::from_rgb(217, 119, 6),
                                _ => Color32::RED,
                            };
                            ui.colored_label(col, r.status.label());
                            ui.end_row();
                        }
                    });
                });
            }
            4 => {
                use crate::gst::{build_gcc_einvoice_xml_and_qr, GccCountry, GccEInvoiceInput};
                let countries = [
                    GccCountry::Uae,
                    GccCountry::Ksa,
                    GccCountry::Bahrain,
                    GccCountry::Oman,
                    GccCountry::Kuwait,
                    GccCountry::Qatar,
                ];
                ui.horizontal_wrapped(|ui| {
                    for (i, c) in countries.iter().enumerate() {
                        ui.selectable_value(&mut self.parity_ui.gcc_country_idx, i, c.label());
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("TRN / VAT ID:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.gcc_seller_trn).hint_text("100123456789003").desired_width(140.0));
                    ui.label("Invoice #:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.gcc_inv_no).hint_text("AE-INV-001").desired_width(110.0));
                    ui.label("Taxable:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.gcc_taxable).hint_text("1000").desired_width(90.0));
                    if primary_button(ui, &pal, "Generate UBL 2.1 XML + TLV QR").clicked() {
                        let country = countries[self.parity_ui.gcc_country_idx.min(countries.len() - 1)];
                        let payload = build_gcc_einvoice_xml_and_qr(&GccEInvoiceInput {
                            country,
                            seller_name: &self.active_company().name,
                            seller_trn: self.parity_ui.gcc_seller_trn.trim(),
                            invoice_no: if self.parity_ui.gcc_inv_no.trim().is_empty() { "GCC-INV-001" } else { self.parity_ui.gcc_inv_no.trim() },
                            issue_date: &self.active_date,
                            taxable_amount: parse_dec(&self.parity_ui.gcc_taxable).max(Decimal::ZERO),
                            vat_rate_pct: country.default_vat_pct(),
                        });
                        self.parity_ui.generated_output_preview = format!(
                            "VAT: {} {:.2}  |  Total: {} {:.2}\nTLV Base64 QR: {}\n\n{}",
                            country.currency(),
                            payload.vat_amount,
                            country.currency(),
                            payload.total_with_vat,
                            payload.tlv_qr_base64,
                            payload.ubl_xml
                        );
                        self.set_status(format!("Generated {} e-Invoice UBL 2.1 XML + TLV QR.", country.currency()), false);
                    }
                });
                ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.parity_ui.generated_output_preview)
                            .code_editor()
                            .desired_width(f32::INFINITY),
                    );
                });
            }
            _ => {
                let comp = self.active_company();
                let v_tuples: Vec<(String, String, String, String)> = comp
                    .vouchers
                    .iter()
                    .filter(|v| !v.is_cancelled)
                    .map(|v| {
                        let gstin = comp.ledgers.iter().find(|l| l.id == v.party_ledger_id).map(|l| l.gstin.clone()).unwrap_or_default();
                        let hsn = v.items.first().map(|it| it.hsn_sac.clone()).unwrap_or_default();
                        (v.id.clone(), gstin, v.voucher_number.clone(), hsn)
                    })
                    .collect();
                let uncertain = detect_gst_uncertain_vouchers(&v_tuples);
                ui.label(format!("Duplicate / Uncertain GST Vouchers Detected: {}", uncertain.len()));
                for (vid, reason) in uncertain.iter().take(6) {
                    ui.colored_label(Color32::from_rgb(217, 119, 6), format!("• {vid}: {reason}"));
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label("Voucher ID:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.cancel_voucher_id).desired_width(120.0));
                    ui.label("Remarks:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.cancel_remarks).desired_width(160.0));
                    if primary_button(ui, &pal, "Joint Cancel").clicked() {
                        let vid = self.parity_ui.cancel_voucher_id.trim().to_string();
                        let reason = match self.parity_ui.cancel_reason_idx {
                            0 => CancelReasonCode::Duplicate,
                            1 => CancelReasonCode::DataEntryMistake,
                            2 => CancelReasonCode::OrderCancelled,
                            _ => CancelReasonCode::Others,
                        };
                        let remarks = self.parity_ui.cancel_remarks.clone();
                        let status_out: (String, bool) = if let Some(v) = self.active_company_mut().vouchers.iter_mut().find(|x| x.id == vid) {
                            let has_irn = !v.irn.trim().is_empty();
                            let has_ewb = !v.eway_bill_no.trim().is_empty();
                            match cancel_voucher_and_statutory(&v.id, has_irn, has_ewb, reason, &remarks) {
                                Ok(rec) => {
                                    v.is_cancelled = true;
                                    (format!("Joint cancel complete: IRN={}, EWB={}", rec.irn_cancelled, rec.ewb_cancelled), false)
                                }
                                Err(e) => (e, true),
                            }
                        } else {
                            (format!("Voucher '{vid}' not found."), true)
                        };
                        if !status_out.1 {
                            self.persist();
                        }
                        self.set_status(status_out.0, status_out.1);
                    }
                });
            }
        }
    }

    // =========================================================================
    // SCREEN 4: BANKING BATCHES, CTS-2010 CHEQUE PRINT & TDS FVU
    // =========================================================================
    pub fn draw_parity_banking_statutory(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(
            RichText::new("Banking Batches, Cheque Print & TDS FVU")
                .size(pal.heading_font_size)
                .strong(),
        );
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.parity_ui.bank_tab, 0, "e-Payment & 150 Banks");
            ui.selectable_value(&mut self.parity_ui.bank_tab, 1, "CTS-2010 Cheque PDF & PDC");
            ui.selectable_value(&mut self.parity_ui.bank_tab, 2, "TDS FVU (24Q/26Q/27EQ)");
            ui.selectable_value(&mut self.parity_ui.bank_tab, 3, "FY25-26 Tax & Gratuity");
            ui.selectable_value(&mut self.parity_ui.bank_tab, 4, "Reverse File & MT940/OFX");
            ui.selectable_value(&mut self.parity_ui.bank_tab, 5, "Pay Heads & Payroll");
        });
        ui.separator();

        match self.parity_ui.bank_tab {
            0 => {
                let all_banks = tcraft_acct_parity::connected_banks_directory();
                ui.horizontal_wrapped(|ui| {
                    for (i, name) in ["HDFC", "ICICI", "SBI", "Axis", "Generic NEFT"].iter().enumerate() {
                        ui.selectable_value(&mut self.parity_ui.bank_batch_fmt_idx, i, *name);
                    }
                    if primary_button(ui, &pal, "Generate Bank Batch CSV").clicked() {
                        let fmt = match self.parity_ui.bank_batch_fmt_idx {
                            0 => BankBatchFormat::Hdfc,
                            1 => BankBatchFormat::Icici,
                            2 => BankBatchFormat::Sbi,
                            3 => BankBatchFormat::Axis,
                            _ => BankBatchFormat::GenericNeft,
                        };
                        let comp = self.active_company();
                        let rows: Vec<BankPaymentRow> = comp
                            .vouchers
                            .iter()
                            .filter(|v| !v.is_cancelled && v.voucher_type == VoucherType::Payment)
                            .map(|v| {
                                let name = comp.ledgers.iter().find(|l| l.id == v.party_ledger_id).map(|l| l.name.clone()).unwrap_or_else(|| "Payee".into());
                                BankPaymentRow {
                                    beneficiary_name: name,
                                    account_no: "000000000000".into(),
                                    ifsc: "HDFC0000001".into(),
                                    amount: v.grand_total,
                                    narration: v.narration.clone(),
                                }
                            })
                            .collect();
                        self.parity_ui.generated_output_preview = format_bank_epayment_batch(fmt, &rows);
                    }
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("Connected Banks Directory ({} banks):", all_banks.len()));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.parity_ui.bank_search_query)
                            .hint_text("Search bank name / IFSC...")
                            .desired_width(190.0),
                    );
                });
                let q = self.parity_ui.bank_search_query.trim().to_ascii_lowercase();
                ScrollArea::vertical().id_salt("banks_dir_scroll").max_height(150.0).show(ui, |ui| {
                    egui::Grid::new("connected_banks_grid").striped(true).show(ui, |ui| {
                        for h in ["Code", "Bank Name", "IFSC", "Batch", "MT940", "OFX", "Rev File"] {
                            ui.strong(h);
                        }
                        ui.end_row();
                        for b in all_banks.iter().filter(|b| {
                            q.is_empty()
                                || b.name.to_ascii_lowercase().contains(&q)
                                || b.code.to_ascii_lowercase().contains(&q)
                                || b.ifsc_prefix.to_ascii_lowercase().contains(&q)
                        }) {
                            ui.label(b.code);
                            ui.label(b.name);
                            ui.label(b.ifsc_prefix);
                            ui.label(b.format.code());
                            ui.label(if b.supports_mt940 { "Yes" } else { "No" });
                            ui.label(if b.supports_ofx { "Yes" } else { "No" });
                            ui.label(if b.supports_reverse_file { "Yes" } else { "No" });
                            ui.end_row();
                        }
                    });
                });
            }
            1 => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Bank Preset:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.cheque_bank_preset).hint_text("HDFC").desired_width(88.0));
                    ui.label("Date (DDMMYYYY):");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.cheque_date_ddmmyyyy).hint_text("14122026").desired_width(92.0));
                    ui.label("Payee:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.cheque_payee).hint_text("Acme Suppliers Pvt Ltd").desired_width(160.0));
                    ui.label("Amount ₹:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.cheque_amount).hint_text("25000.00").desired_width(92.0));
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Apply CTS-2010 Preset").clicked() {
                        let cfg = cts2010_preset(&self.parity_ui.cheque_bank_preset);
                        self.parity_ui.generated_output_preview = format!("{cfg:#?}");
                        self.active_company_mut().cheque_print_configs.push(cfg);
                        self.persist();
                    }
                    if primary_button(ui, &pal, "Save CTS-2010 Cheque PDF").clicked() {
                        let cfg = cts2010_preset(&self.parity_ui.cheque_bank_preset);
                        let amt = parse_dec(&self.parity_ui.cheque_amount);
                        let words = crate::gst::amount_in_indian_words(amt, "Rupees", "Paise");
                        let date_s = if self.parity_ui.cheque_date_ddmmyyyy.trim().is_empty() {
                            "14122026"
                        } else {
                            self.parity_ui.cheque_date_ddmmyyyy.trim()
                        };
                        let payee_s = if self.parity_ui.cheque_payee.trim().is_empty() {
                            "Self"
                        } else {
                            self.parity_ui.cheque_payee.trim()
                        };
                        let pdf_bytes = tcraft_acct_parity::render_cts2010_cheque_pdf(
                            &cfg,
                            date_s,
                            payee_s,
                            &words,
                            amt,
                        );
                        let out_path = format!(
                            "/tmp/tcraft_cts2010_cheque_{}.pdf",
                            chrono::Utc::now().timestamp()
                        );
                        match std::fs::write(&out_path, &pdf_bytes) {
                            Ok(_) => {
                                self.parity_ui.generated_output_preview = format!(
                                    "Saved valid CTS-2010 PDF ({} bytes) to:\n{out_path}\n\nPayee: {payee_s}\nWords: {words}\nAmount: Rs. {amt:.2}",
                                    pdf_bytes.len()
                                );
                                self.set_status(format!("CTS-2010 cheque PDF saved to {out_path}"), false);
                            }
                            Err(e) => self.set_status(format!("PDF write failed: {e}"), true),
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("PDC Received ₹:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.pdc_received).desired_width(88.0));
                    ui.label("PDC Issued ₹:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.pdc_issued).desired_width(88.0));
                    let fin = crate::accounting::compute_financials(self.active_company(), false);
                    let proj = project_pdc_bank_balance(
                        fin.cash_and_bank,
                        parse_dec(&self.parity_ui.pdc_received),
                        parse_dec(&self.parity_ui.pdc_issued),
                    );
                    ui.strong(format!("Projected Post-PDC Balance: ₹{proj}"));
                });
            }
            4 => {
                ui.strong("Payment Reverse File Import (CSV)");
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("Load Sample Reverse File").clicked() {
                        self.parity_ui.reverse_file_csv =
                            "BatchRef,Beneficiary,AccountNo,Amount,UTR,Status,Reason\n\
                             BAT001,Acme Supplies,1234567890,15000.00,HDFC2612140001,PROCESSED,Credited\n\
                             BAT001,Beta Logistics,9876543210,8500.00,HDFC2612140002,REJECTED,Invalid IFSC"
                                .to_string();
                    }
                    if primary_button(ui, &pal, "Apply UTRs to Matching Payments").clicked() {
                        let rows = tcraft_acct_parity::parse_payment_reverse_file(&self.parity_ui.reverse_file_csv);
                        let mut updated = 0usize;
                        for r in rows.iter().filter(|r| {
                            r.status == tcraft_acct_parity::ReversePaymentStatus::Processed && !r.utr.is_empty()
                        }) {
                            if let Some(v) = self
                                .active_company_mut()
                                .vouchers
                                .iter_mut()
                                .find(|v| !v.is_cancelled && v.voucher_type == VoucherType::Payment && (v.grand_total - r.amount).abs() <= Decimal::ONE)
                            {
                                v.bank_ref = r.utr.clone();
                                updated += 1;
                            }
                        }
                        if updated > 0 {
                            self.persist();
                        }
                        self.set_status(format!("Updated bank_ref/UTR on {updated} payment voucher(s)."), false);
                    }
                });
                ui.add(
                    egui::TextEdit::multiline(&mut self.parity_ui.reverse_file_csv)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY)
                        .code_editor(),
                );
                let rev_rows = tcraft_acct_parity::parse_payment_reverse_file(&self.parity_ui.reverse_file_csv);
                if !rev_rows.is_empty() {
                    egui::Grid::new("rev_file_grid").striped(true).show(ui, |ui| {
                        for h in ["Batch", "Beneficiary", "Amount ₹", "UTR", "Status", "Reason"] {
                            ui.strong(h);
                        }
                        ui.end_row();
                        for r in &rev_rows {
                            ui.label(&r.batch_ref);
                            ui.label(&r.beneficiary);
                            ui.label(r.amount.round_dp(2).to_string());
                            ui.label(&r.utr);
                            let col = match r.status {
                                tcraft_acct_parity::ReversePaymentStatus::Processed => Color32::DARK_GREEN,
                                tcraft_acct_parity::ReversePaymentStatus::Rejected => Color32::RED,
                                tcraft_acct_parity::ReversePaymentStatus::Pending => Color32::from_rgb(217, 119, 6),
                            };
                            ui.colored_label(col, r.status.label());
                            ui.label(&r.reason);
                            ui.end_row();
                        }
                    });
                }

                ui.separator();
                ui.strong("Bank Statement Parser (SWIFT MT940 / OFX)");
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.parity_ui.stmt_fmt_idx, 0, "MT940");
                    ui.selectable_value(&mut self.parity_ui.stmt_fmt_idx, 1, "OFX");
                    if ui.small_button("Load Sample Statement").clicked() {
                        if self.parity_ui.stmt_fmt_idx == 0 {
                            self.parity_ui.stmt_raw_input =
                                ":61:2612141214C25000,00NTRFNONREF//NEFT-INV001\n\
                                 :86:Payment received from Acme Corp\n\
                                 :61:2612141214D4200,50NTRFNONREF//CHQ-8821\n\
                                 :86:Office rent payment"
                                    .to_string();
                        } else {
                            self.parity_ui.stmt_raw_input =
                                "<OFX><BANKMSGSRSV1><STMTTRN>\n\
                                 <TRNTYPE>CREDIT<DTPOSTED>20261214<TRNAMT>25000.00<FITID>FIT001<NAME>Acme Corp<MEMO>NEFT INV001</STMTTRN>\n\
                                 <STMTTRN><TRNTYPE>DEBIT<DTPOSTED>20261214<TRNAMT>-4200.50<FITID>FIT002<NAME>Landlord<MEMO>Rent</STMTTRN></OFX>"
                                    .to_string();
                        }
                    }
                });
                ui.add(
                    egui::TextEdit::multiline(&mut self.parity_ui.stmt_raw_input)
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .code_editor(),
                );
                let parsed = if self.parity_ui.stmt_fmt_idx == 0 {
                    tcraft_acct_parity::parse_mt940(&self.parity_ui.stmt_raw_input)
                } else {
                    tcraft_acct_parity::parse_ofx(&self.parity_ui.stmt_raw_input)
                };
                if !parsed.is_empty() {
                    let tot_cr: Decimal = parsed.iter().filter(|l| l.is_credit).map(|l| l.amount).sum();
                    let tot_dr: Decimal = parsed.iter().filter(|l| !l.is_credit).map(|l| l.amount).sum();
                    ui.label(format!("Parsed {} line(s) | Credits: ₹{tot_cr} | Debits: ₹{tot_dr} | Net: ₹{}", parsed.len(), tot_cr - tot_dr));
                    egui::Grid::new("stmt_parse_grid").striped(true).show(ui, |ui| {
                        for h in ["Date", "Type", "Amount ₹", "Reference", "Narration"] {
                            ui.strong(h);
                        }
                        ui.end_row();
                        for l in &parsed {
                            ui.label(&l.date);
                            ui.colored_label(
                                if l.is_credit { Color32::DARK_GREEN } else { Color32::RED },
                                if l.is_credit { "CR" } else { "DR" },
                            );
                            ui.label(l.amount.round_dp(2).to_string());
                            ui.label(&l.reference);
                            ui.label(&l.narration);
                            ui.end_row();
                        }
                    });
                }
            }
            2 => {
                ui.horizontal_wrapped(|ui| {
                    for (i, lbl) in ["Form 24Q", "Form 26Q", "Form 27Q", "Form 27EQ"].iter().enumerate() {
                        ui.selectable_value(&mut self.parity_ui.tds_form_idx, i, *lbl);
                    }
                    if primary_button(ui, &pal, "Export FVU CSV").clicked() {
                        let form = match self.parity_ui.tds_form_idx {
                            0 => TdsReturnType::Form24Q,
                            1 => TdsReturnType::Form26Q,
                            2 => TdsReturnType::Form27Q,
                            _ => TdsReturnType::Form27EQ,
                        };
                        let rows: Vec<TdsDeducteeRow> = self
                            .active_company()
                            .tds_tcs_entries
                            .iter()
                            .map(|t| TdsDeducteeRow {
                                pan: t.pan.clone(),
                                name: t.party_name.clone(),
                                section: t.section.clone(),
                                gross_amount: t.gross_amount,
                                tds_deducted: t.tax_amount,
                                challan_no: if !t.challan_no.trim().is_empty() {
                                    t.challan_no.clone()
                                } else if t.settled {
                                    "SETTLED".into()
                                } else {
                                    String::new()
                                },
                            })
                            .collect();
                        self.parity_ui.generated_output_preview = format_tds_fvu_csv(form, &rows);
                    }
                });
                let mut tds_dirty = false;
                if !self.active_company().tds_tcs_entries.is_empty() {
                    ScrollArea::both().id_salt("tds_ldc_scroll").max_height(150.0).show(ui, |ui| {
                        egui::Grid::new("tds_ldc_grid").striped(true).show(ui, |ui| {
                            for h in ["Party", "Sec", "Tax ₹", "Challan No", "BSR Code", "Sec 197 LDC Cert"] {
                                ui.strong(h);
                            }
                            ui.end_row();
                            for t in &mut self.active_company_mut().tds_tcs_entries {
                                ui.label(&t.party_name);
                                ui.label(&t.section);
                                ui.label(t.tax_amount.round_dp(2).to_string());
                                if ui.add(egui::TextEdit::singleline(&mut t.challan_no).desired_width(90.0)).lost_focus() {
                                    tds_dirty = true;
                                }
                                if ui.add(egui::TextEdit::singleline(&mut t.bsr_code).desired_width(72.0)).lost_focus() {
                                    tds_dirty = true;
                                }
                                if ui.add(egui::TextEdit::singleline(&mut t.sec_197_ldc_cert_no).desired_width(110.0)).lost_focus() {
                                    tds_dirty = true;
                                }
                                ui.end_row();
                            }
                        });
                    });
                }
                if tds_dirty {
                    self.persist();
                }
            }
            3 => {
                if self.parity_ui.fy2526_gross_salary.is_empty() {
                    self.parity_ui.fy2526_gross_salary = "1275000".into();
                }
                if self.parity_ui.gratuity_basic_da.is_empty() {
                    self.parity_ui.gratuity_basic_da = "26000".into();
                }
                if self.parity_ui.gratuity_years.is_empty() {
                    self.parity_ui.gratuity_years = "5".into();
                }
                ui.group(|ui| {
                    ui.strong("FY 2025-26 New Regime Income Tax (Sec 87A ₹12L Rebate + Marginal Relief + 4% Cess)");
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Annual Gross Salary ₹:");
                        ui.add(egui::TextEdit::singleline(&mut self.parity_ui.fy2526_gross_salary).desired_width(110.0));
                        let tax = tcraft_acct_parity::compute_annual_tax_new_regime_fy2526(
                            parse_dec(&self.parity_ui.fy2526_gross_salary),
                        );
                        ui.strong(format!("Annual Tax Payable: ₹{tax}"));
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Employee:");
                        ui.add(egui::TextEdit::singleline(&mut self.parity_ui.form16_emp_name).hint_text("Name").desired_width(130.0));
                        ui.label("PAN:");
                        ui.add(egui::TextEdit::singleline(&mut self.parity_ui.form16_emp_pan).hint_text("ABCDE1234F").desired_width(105.0));
                        ui.label("TDS Deducted ₹:");
                        ui.add(egui::TextEdit::singleline(&mut self.parity_ui.form16_tds_deducted).hint_text("0").desired_width(88.0));
                        if primary_button(ui, &pal, "Export Form 16 PDF").clicked() {
                            let gross = parse_dec(&self.parity_ui.fy2526_gross_salary);
                            let std_ded = Decimal::from(75_000);
                            let tax = tcraft_acct_parity::compute_annual_tax_new_regime_fy2526(gross);
                            let tds = parse_dec(&self.parity_ui.form16_tds_deducted);
                            let ename = if self.parity_ui.form16_emp_name.trim().is_empty() { "Employee" } else { self.parity_ui.form16_emp_name.trim() };
                            let epan = if self.parity_ui.form16_emp_pan.trim().is_empty() { "ABCDE1234F" } else { self.parity_ui.form16_emp_pan.trim() };
                            let out_path = format!("/tmp/tcraft_form16_{}.pdf", chrono::Utc::now().timestamp());
                            match crate::pdf_export::export_form16_pdf(
                                std::path::Path::new(&out_path),
                                self.active_company(),
                                "2025-26",
                                ename,
                                epan,
                                gross,
                                std_ded,
                                tax,
                                tds,
                            ) {
                                Ok(()) => {
                                    self.parity_ui.generated_output_preview = format!("Saved Form 16 PDF to:\n{out_path}");
                                    self.set_status(format!("Exported Form 16 PDF to {out_path}"), false);
                                }
                                Err(e) => self.set_status(e, true),
                            }
                        }
                    });
                });
                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.strong("Payment of Gratuity Calculator ((15/26) × Basic+DA × Years, min 5 yrs)");
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Last Drawn Basic+DA ₹:");
                        ui.add(egui::TextEdit::singleline(&mut self.parity_ui.gratuity_basic_da).desired_width(100.0));
                        ui.label("Completed Years:");
                        ui.add(egui::TextEdit::singleline(&mut self.parity_ui.gratuity_years).desired_width(50.0));
                        let yrs = self.parity_ui.gratuity_years.trim().parse::<u32>().unwrap_or(0);
                        let grat = tcraft_acct_parity::compute_gratuity(
                            parse_dec(&self.parity_ui.gratuity_basic_da),
                            yrs,
                        );
                        ui.strong(format!("Gratuity: ₹{grat}"));
                    });
                });
            }
            _ => {
                use tcraft_acct_parity::{compute_payroll_summary, PayHead, PayHeadCalcType, PayHeadType};
                ui.horizontal_wrapped(|ui| {
                    ui.label("Pay Head:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.ph_name).hint_text("HRA").desired_width(110.0));
                    for (i, lbl) in ["Earning", "Deduction", "Employer Stat", "Gratuity"].iter().enumerate() {
                        ui.selectable_value(&mut self.parity_ui.ph_type_idx, i, *lbl);
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    for (i, lbl) in ["Flat", "On Attendance", "On Production", "% of Basic"].iter().enumerate() {
                        ui.selectable_value(&mut self.parity_ui.ph_calc_idx, i, *lbl);
                    }
                    ui.label("Rate:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.ph_rate).hint_text("40").desired_width(68.0));
                    if primary_button(ui, &pal, "Add Pay Head").clicked() {
                        let ht = match self.parity_ui.ph_type_idx {
                            0 => PayHeadType::Earning,
                            1 => PayHeadType::Deduction,
                            2 => PayHeadType::EmployerStatutory,
                            _ => PayHeadType::Gratuity,
                        };
                        let ct = match self.parity_ui.ph_calc_idx {
                            0 => PayHeadCalcType::FlatRate,
                            1 => PayHeadCalcType::OnAttendance,
                            2 => PayHeadCalcType::OnProduction,
                            _ => PayHeadCalcType::PercentOfBase,
                        };
                        let nm = if self.parity_ui.ph_name.trim().is_empty() {
                            format!("PayHead {}", self.active_company().pay_heads.len() + 1)
                        } else {
                            self.parity_ui.ph_name.trim().to_string()
                        };
                        let rate = parse_dec(&self.parity_ui.ph_rate);
                        self.active_company_mut().pay_heads.push(PayHead {
                            id: crate::models::next_unique_id("ph"),
                            name: nm,
                            head_type: ht,
                            calc_type: ct,
                            rate,
                        });
                        self.parity_ui.ph_name.clear();
                        self.persist();
                        self.set_status("Pay head added.", false);
                    }
                });
                let mut del_ph = None;
                let mut ph_dirty = false;
                if !self.active_company().pay_heads.is_empty() {
                    egui::Grid::new("payheads_crud_grid").striped(true).show(ui, |ui| {
                        for h in ["Name", "Type", "Calc Mode", "Rate", ""] {
                            ui.strong(h);
                        }
                        ui.end_row();
                        for (i, ph) in self.active_company_mut().pay_heads.iter_mut().enumerate() {
                            if ui.add(egui::TextEdit::singleline(&mut ph.name).desired_width(120.0)).lost_focus() {
                                ph_dirty = true;
                            }
                            ui.label(format!("{:?}", ph.head_type));
                            ui.label(format!("{:?}", ph.calc_type));
                            ui.label(ph.rate.round_dp(2).to_string());
                            if ui.small_button("🗑").clicked() {
                                del_ph = Some(i);
                            }
                            ui.end_row();
                        }
                    });
                }
                if let Some(i) = del_ph {
                    self.active_company_mut().pay_heads.remove(i);
                    ph_dirty = true;
                }
                if ph_dirty {
                    self.persist();
                }
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.label("Preview Basic ₹:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.ph_basic_preview).hint_text("50000").desired_width(82.0));
                    ui.label("Days Present:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.ph_days_present).hint_text("26").desired_width(48.0));
                    ui.label("Total Days:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.ph_total_days).hint_text("30").desired_width(48.0));
                    let sum = compute_payroll_summary(
                        &self.active_company().pay_heads,
                        parse_dec(&self.parity_ui.ph_basic_preview).max(Decimal::ZERO),
                        parse_dec(&self.parity_ui.ph_days_present).max(Decimal::from(26)),
                        parse_dec(&self.parity_ui.ph_total_days).max(Decimal::from(30)),
                    );
                    ui.strong(format!(
                        "Gross ₹{} | Ded ₹{} | Net ₹{} | Employer ₹{}",
                        sum.gross_earnings, sum.total_deductions, sum.net_pay, sum.employer_statutory
                    ));
                });
            }
        }

        ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.parity_ui.generated_output_preview)
                    .code_editor()
                    .desired_width(f32::INFINITY),
            );
        });
    }

    // =========================================================================
    // SCREEN 5: EDIT-LOG DIFF, CROSS-COMPANY SEARCH, OS AUTO-BACKUP & JSON
    // =========================================================================
    pub fn draw_parity_tools_and_exchange(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(
            RichText::new("Edit-Log Diff, Cross-Search, Auto-Backup & JSON")
                .size(pal.heading_font_size)
                .strong(),
        );
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.parity_ui.tools_tab, 0, "Edit-Log Field Diff");
            ui.selectable_value(&mut self.parity_ui.tools_tab, 1, "Cross-Company Search");
            ui.selectable_value(&mut self.parity_ui.tools_tab, 2, "Closed-App OS Backup");
            ui.selectable_value(&mut self.parity_ui.tools_tab, 3, "Company JSON Exchange");
            ui.selectable_value(&mut self.parity_ui.tools_tab, 4, "OAuth Mail, .xlsx & PO PDF");
        });
        ui.separator();

        match self.parity_ui.tools_tab {
            0 => {
                ui.horizontal(|ui| {
                    ui.label("Filter by User:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.edit_log_user_filter).desired_width(140.0));
                });
                let logs = self.active_company().edit_logs.clone();
                let ufilter = self.parity_ui.edit_log_user_filter.to_lowercase();
                ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                    for (idx, log) in logs.iter().rev().take(40).enumerate() {
                        if !ufilter.is_empty() && !log.user.to_lowercase().contains(&ufilter) {
                            continue;
                        }
                        let diffs = if !log.before_snapshot.is_empty() || !log.after_snapshot.is_empty() {
                            compute_version_diff(&log.before_snapshot, &log.after_snapshot)
                        } else {
                            let mut before = BTreeMap::new();
                            let mut after = BTreeMap::new();
                            before.insert("action".into(), "previous".into());
                            after.insert("action".into(), log.action.clone());
                            after.insert("summary".into(), log.summary.clone());
                            compute_version_diff(&before, &after)
                        };
                        egui::CollapsingHeader::new(format!(
                            "{} | {} | {} — {}",
                            log.timestamp, log.user, log.entity_type, log.summary
                        ))
                        .id_salt(format!("ediff_{idx}"))
                        .show(ui, |ui| {
                            for d in &diffs {
                                ui.label(format!("{}: '{}'  →  '{}'", d.field, d.old_value, d.new_value));
                            }
                        });
                    }
                });
            }
            1 => {
                ui.horizontal(|ui| {
                    ui.label("Search Across All Companies:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.cross_search_query).desired_width(220.0));
                });
                let mut entries = Vec::new();
                for c in &self.ws.companies {
                    entries.extend(builtin_report_entries(&c.id, &c.name));
                    for l in &c.ledgers {
                        entries.push(WorkspaceSearchEntry {
                            company_id: c.id.clone(),
                            company_name: c.name.clone(),
                            kind: SearchEntityKind::Ledger,
                            id: l.id.clone(),
                            title: l.name.clone(),
                            subtitle: l.group.clone(),
                        });
                    }
                }
                let hits = search_workspace_entries(
                    &entries,
                    &self.ws.active_company_id,
                    &self.parity_ui.cross_search_query,
                    25,
                );
                ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for h in hits {
                        ui.label(format!("[{}] {:?}: {} ({})", h.company_name, h.kind, h.title, h.subtitle));
                    }
                });
            }
            2 => {
                let sample_sched = BackupScheduleSpec {
                    id: "daily_1".into(),
                    name: "Daily Local Backup".into(),
                    destination_dir: "~/Backups/TCraft".into(),
                    cloud_provider: None,
                    frequency: BackupFrequency::DailyAt(21, 0),
                    retention_count: 14,
                    encrypted: true,
                    enabled: true,
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label("TCraft Path:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.backup_exec_path).hint_text("/Applications/TCraft.app/Contents/MacOS/tcraft").desired_width(230.0));
                    if primary_button(ui, &pal, "Generate Recovery Key").clicked() {
                        let key = encode_recovery_key(&[
                            0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x11, 0x22, 0x33, 0x44,
                            0x55, 0x66, 0x77, 0x88, 0x99, 0xAA, 0xBB, 0xCC, 0xDD, 0xEE,
                        ]);
                        self.parity_ui.generated_output_preview = format!("Recovery Key:\n{key}");
                    }
                    if ui.button("macOS launchd plist").clicked() {
                        self.parity_ui.generated_output_preview =
                            build_launchd_plist(&self.parity_ui.backup_exec_path, &sample_sched);
                    }
                    if ui.button("Linux systemd timer").clicked() {
                        self.parity_ui.generated_output_preview = build_systemd_timer(&sample_sched);
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("DB Passphrase:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.parity_ui.db_encrypt_passphrase)
                            .password(true)
                            .hint_text("AES-256-GCM key")
                            .desired_width(150.0),
                    );
                    if primary_button(ui, &pal, "Encrypt DB At Rest").clicked() {
                        let src = crate::sqlite_store::sqlite_db_path();
                        let dst = format!("/tmp/tcraft_encrypted_{}.tcdb", chrono::Utc::now().timestamp());
                        match crate::sqlite_store::encrypt_sqlite_db_at_rest(
                            &src,
                            std::path::Path::new(&dst),
                            &self.parity_ui.db_encrypt_passphrase,
                        ) {
                            Ok(bytes) => {
                                self.parity_ui.generated_output_preview = format!(
                                    "Encrypted SQLite DB with AES-256-GCM ({bytes} bytes):\n{dst}"
                                );
                                self.set_status(format!("Encrypted DB snapshot saved to {dst}"), false);
                            }
                            Err(e) => self.set_status(e, true),
                        }
                    }
                });
                ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.parity_ui.generated_output_preview)
                            .code_editor()
                            .desired_width(f32::INFINITY),
                    );
                });
            }
            3 => {
                ui.horizontal_wrapped(|ui| {
                    if primary_button(ui, &pal, "Export Company JSON").clicked() {
                        match crate::json_exchange::export_company_to_json(self.active_company()) {
                            Ok(j) => {
                                self.parity_ui.generated_output_preview = j;
                                self.set_status("Exported active company JSON.", false);
                            }
                            Err(e) => self.set_status(e, true),
                        }
                    }
                    if ui.button("Import JSON from Editor").clicked() {
                        let raw = self.parity_ui.generated_output_preview.clone();
                        match crate::json_exchange::import_company_from_json(self.active_company_mut(), &raw) {
                            Ok((l, s, v)) => {
                                self.persist();
                                self.set_status(format!("Imported {l} ledgers, {s} stock items, {v} vouchers."), false);
                            }
                            Err(e) => self.set_status(e, true),
                        }
                    }
                });
                ui.separator();
                let mut branding_dirty = false;
                {
                    let b = &mut self.active_company_mut().invoice_branding;
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Logo PNG:");
                        if ui.add(egui::TextEdit::singleline(&mut b.logo_png_path).desired_width(150.0)).lost_focus() { branding_dirty = true; }
                        ui.label("Watermark:");
                        if ui.add(egui::TextEdit::singleline(&mut b.watermark_text).desired_width(120.0)).lost_focus() { branding_dirty = true; }
                        ui.label("Accent Hex:");
                        if ui.add(egui::TextEdit::singleline(&mut b.accent_hex).hint_text("#714B67").desired_width(75.0)).lost_focus() { branding_dirty = true; }
                        if ui.checkbox(&mut b.show_prev_curr_balance, "Show Prev/Curr Balance").changed() { branding_dirty = true; }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("DSC .pfx Path:");
                        if ui.add(egui::TextEdit::singleline(&mut b.dsc_pfx_path).desired_width(150.0)).lost_focus() { branding_dirty = true; }
                        ui.label("Signer:");
                        if ui.add(egui::TextEdit::singleline(&mut b.dsc_signer_name).desired_width(115.0)).lost_focus() { branding_dirty = true; }
                        ui.label("Terms:");
                        if ui.add(egui::TextEdit::singleline(&mut b.terms_and_conditions).desired_width(180.0)).lost_focus() { branding_dirty = true; }
                    });
                }
                if branding_dirty {
                    self.persist();
                }
                ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.parity_ui.generated_output_preview)
                            .code_editor()
                            .desired_width(f32::INFINITY),
                    );
                });
            }
            _ => {
                ui.strong("OAuth2 Mail Composer (Gmail / Microsoft 365)");
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.parity_ui.oauth_provider_idx, 0, "Gmail OAuth2");
                    ui.selectable_value(&mut self.parity_ui.oauth_provider_idx, 1, "Microsoft 365 OAuth2");
                    ui.label("To:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.oauth_to).hint_text("client@example.com").desired_width(160.0));
                    ui.label("Subject:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.oauth_subject).hint_text("Invoice / PO").desired_width(140.0));
                    ui.label("Attachment:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.oauth_attachment).hint_text("invoice.pdf").desired_width(110.0));
                });
                ui.add(
                    egui::TextEdit::multiline(&mut self.parity_ui.oauth_body)
                        .desired_rows(2)
                        .desired_width(f32::INFINITY)
                        .hint_text("Email body..."),
                );
                if primary_button(ui, &pal, "Validate & Queue OAuth Mail").clicked() {
                    let provider = if self.parity_ui.oauth_provider_idx == 0 {
                        tcraft_acct_parity::OAuthMailProvider::Gmail
                    } else {
                        tcraft_acct_parity::OAuthMailProvider::Microsoft365
                    };
                    let req = tcraft_acct_parity::OAuthMailRequest {
                        provider,
                        to: self.parity_ui.oauth_to.trim().to_string(),
                        subject: self.parity_ui.oauth_subject.trim().to_string(),
                        body: self.parity_ui.oauth_body.clone(),
                        attachment_name: {
                            let a = self.parity_ui.oauth_attachment.trim();
                            if a.is_empty() { None } else { Some(a.to_string()) }
                        },
                    };
                    match tcraft_acct_parity::validate_oauth_mail_request(&req) {
                        Ok(()) => self.set_status(
                            format!("Validated {:?} OAuth mail request for {}.", req.provider, req.to),
                            false,
                        ),
                        Err(e) => self.set_status(e, true),
                    }
                }

                ui.separator();
                ui.strong(".xlsx Excel Importer (Stored & Deflate ZIP)");
                ui.horizontal_wrapped(|ui| {
                    ui.label("Path:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.xlsx_import_path).hint_text("/path/to/sheet.xlsx").desired_width(240.0));
                    if ui.button("Browse .xlsx").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("Excel Workbook", &["xlsx"]).pick_file() {
                            self.parity_ui.xlsx_import_path = p.display().to_string();
                        }
                    }
                    if primary_button(ui, &pal, "Import .xlsx").clicked() {
                        let p = std::path::Path::new(self.parity_ui.xlsx_import_path.trim());
                        match crate::excel_export::import_xlsx_rows(p) {
                            Ok(rows) => {
                                let cnt = rows.len();
                                self.parity_ui.xlsx_imported_rows = rows;
                                self.set_status(format!("Imported {cnt} row(s) from .xlsx."), false);
                            }
                            Err(e) => self.set_status(e, true),
                        }
                    }
                });
                if !self.parity_ui.xlsx_imported_rows.is_empty() {
                    let col_count = self.parity_ui.xlsx_imported_rows.iter().map(|r| r.len()).max().unwrap_or(1);
                    let headers: Vec<String> = (0..col_count)
                        .map(|i| {
                            self.parity_ui.xlsx_imported_rows[0]
                                .get(i)
                                .cloned()
                                .filter(|s| !s.is_empty())
                                .unwrap_or_else(|| format!("Col {}", i + 1))
                        })
                        .collect();
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut self.parity_ui.xlsx_map_is_vouchers, false, "Map → Ledgers (Masters)");
                        ui.selectable_value(&mut self.parity_ui.xlsx_map_is_vouchers, true, "Map → Sales Vouchers");
                        ui.checkbox(&mut self.parity_ui.xlsx_skip_header, "Skip Row 1 Header");
                    });
                    let (la, lb, lc) = if self.parity_ui.xlsx_map_is_vouchers {
                        ("Date Col", "Vch No Col", "Amount Col")
                    } else {
                        ("Name Col", "Group Col", "GSTIN Col")
                    };
                    ui.horizontal_wrapped(|ui| {
                        for (lbl, slot, id_tag) in [
                            (la, &mut self.parity_ui.xlsx_col_a, "xlsx_ca"),
                            (lb, &mut self.parity_ui.xlsx_col_b, "xlsx_cb"),
                            (lc, &mut self.parity_ui.xlsx_col_c, "xlsx_cc"),
                        ] {
                            let sel = headers.get(*slot).map(|s| s.as_str()).unwrap_or("—");
                            egui::ComboBox::from_id_salt(id_tag)
                                .selected_text(format!("{lbl}: {sel}"))
                                .show_ui(ui, |ui| {
                                    for (i, h) in headers.iter().enumerate() {
                                        ui.selectable_value(slot, i, h);
                                    }
                                });
                        }
                        if primary_button(ui, &pal, "Import Mapped Rows").clicked() {
                            let start = if self.parity_ui.xlsx_skip_header { 1 } else { 0 };
                            let ca = self.parity_ui.xlsx_col_a;
                            let cb = self.parity_ui.xlsx_col_b;
                            let cc = self.parity_ui.xlsx_col_c;
                            let rows = self.parity_ui.xlsx_imported_rows.clone();
                            let mut imported = 0usize;
                            if self.parity_ui.xlsx_map_is_vouchers {
                                let def_date = self.active_date.clone();
                                for r in rows.iter().skip(start) {
                                    let dt = r.get(ca).cloned().unwrap_or_else(|| def_date.clone());
                                    let vno = r.get(cb).cloned().unwrap_or_default();
                                    let amt = r.get(cc).map(|s| parse_dec(s)).unwrap_or(Decimal::ZERO);
                                    if vno.trim().is_empty() && amt == Decimal::ZERO {
                                        continue;
                                    }
                                    self.active_company_mut().vouchers.push(Voucher {
                                        id: crate::models::next_unique_id("v_xlsx"),
                                        voucher_type: VoucherType::Sales,
                                        voucher_number: if vno.trim().is_empty() { format!("XLSX-{}", imported + 1) } else { vno.trim().to_string() },
                                        date: if dt.trim().is_empty() { def_date.clone() } else { dt.trim().to_string() },
                                        total_taxable: amt,
                                        grand_total: amt,
                                        narration: "Imported from .xlsx".to_string(),
                                        ..Default::default()
                                    });
                                    imported += 1;
                                }
                            } else {
                                for r in rows.iter().skip(start) {
                                    let name = r.get(ca).cloned().unwrap_or_default();
                                    if name.trim().is_empty() {
                                        continue;
                                    }
                                    let group = r.get(cb).cloned().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Sundry Debtors".into());
                                    let gstin = r.get(cc).cloned().unwrap_or_default();
                                    let exists = self.active_company().ledgers.iter().any(|l| l.name.eq_ignore_ascii_case(name.trim()));
                                    if !exists {
                                        self.active_company_mut().ledgers.push(crate::models::Ledger {
                                            id: crate::models::next_unique_id("l_xlsx"),
                                            name: name.trim().to_string(),
                                            group: group.trim().to_string(),
                                            opening_balance: Decimal::ZERO,
                                            opening_drcr: DrCr::Dr,
                                            gstin: gstin.trim().to_ascii_uppercase(),
                                            state: String::new(),
                                            state_code: String::new(),
                                            address: String::new(),
                                            phone: String::new(),
                                            pan: String::new(),
                                            email: String::new(),
                                            credit_limit: Decimal::ZERO,
                                            gst_rate: Decimal::ZERO,
                                            is_bank_ledger: false,
                                            maintain_bill_by_bill: true,
                                            default_credit_days: 30,
                                        });
                                        imported += 1;
                                    }
                                }
                            }
                            if imported > 0 {
                                self.persist();
                            }
                            self.set_status(format!("Imported {imported} mapped row(s) from .xlsx."), false);
                        }
                    });
                    ScrollArea::both().id_salt("xlsx_imp_scroll").max_height(130.0).show(ui, |ui| {
                        egui::Grid::new("xlsx_imp_grid").striped(true).show(ui, |ui| {
                            for row in self.parity_ui.xlsx_imported_rows.iter().take(30) {
                                for cell in row {
                                    ui.label(cell);
                                }
                                ui.end_row();
                            }
                        });
                    });
                }

                ui.separator();
                ui.strong("Purchase Order (PO) PDF Export (with Logo / Watermark / DSC)");
                ui.horizontal_wrapped(|ui| {
                    ui.label("PO #:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.po_pdf_number).hint_text("PO/26-27/001").desired_width(105.0));
                    ui.label("Vendor:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.po_pdf_vendor).hint_text("Acme Supplies").desired_width(120.0));
                    ui.label("GSTIN:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.po_pdf_gstin).hint_text("27ABCDE1234F1Z5").desired_width(120.0));
                    ui.label("Item:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.po_pdf_desc).hint_text("Steel Rods").desired_width(110.0));
                    ui.label("Qty:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.po_pdf_qty).hint_text("10").desired_width(48.0));
                    ui.label("Rate ₹:");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.po_pdf_rate).hint_text("500").desired_width(68.0));
                    if primary_button(ui, &pal, "Export PO PDF").clicked() {
                        let po_no = if self.parity_ui.po_pdf_number.trim().is_empty() { "PO/26-27/001" } else { self.parity_ui.po_pdf_number.trim() };
                        let vendor = if self.parity_ui.po_pdf_vendor.trim().is_empty() { "Vendor" } else { self.parity_ui.po_pdf_vendor.trim() };
                        let gstin = self.parity_ui.po_pdf_gstin.trim();
                        let desc = if self.parity_ui.po_pdf_desc.trim().is_empty() { "Goods / Services" } else { self.parity_ui.po_pdf_desc.trim() };
                        let qty = parse_dec(&self.parity_ui.po_pdf_qty).max(Decimal::ONE);
                        let rate = parse_dec(&self.parity_ui.po_pdf_rate).max(Decimal::from(100));
                        let amt = (qty * rate).round_dp(2);
                        let out_path = format!("/tmp/tcraft_po_{}.pdf", chrono::Utc::now().timestamp());
                        let lines = vec![(desc.to_string(), "7214".to_string(), qty, rate, amt)];
                        let comp = self.active_company();
                        let terms = comp.invoice_branding.terms_and_conditions.clone();
                        match crate::pdf_export::export_purchase_order_pdf(
                            std::path::Path::new(&out_path),
                            comp,
                            po_no,
                            &self.active_date,
                            vendor,
                            gstin,
                            &lines,
                            &terms,
                        ) {
                            Ok(()) => self.set_status(format!("Exported PO PDF to {out_path}"), false),
                            Err(e) => self.set_status(e, true),
                        }
                    }
                });
            }
        }
    }
}
