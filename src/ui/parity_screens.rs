//! Frontend UI/UX screens wiring all `tcraft-acct-parity` backend features.

use super::TCraftApp;
use crate::models::VoucherType;
use crate::ui_engine::{primary_button, UiPalette};
use chrono::NaiveDate;
use eframe::egui::{self, Color32, Context, RichText, ScrollArea, Ui};
use rust_decimal::prelude::FromStr;
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use tcraft_acct_parity::{
    build_gstr3b_portal_json, build_gstr9_summary, build_launchd_plist, build_systemd_timer,
    builtin_report_entries, cancel_voucher_and_statutory, classify_movement,
    compute_scenario_pnl, compute_stock_ageing_buckets, compute_stock_valuation,
    compute_version_diff, compute_voucher_class_entries, cts2010_preset,
    detect_gst_uncertain_vouchers, detect_invalid_gstin, detect_negative_ledgers,
    detect_negative_stock, encode_recovery_key, evaluate_msme_43bh, format_bank_epayment_batch,
    format_tds_fvu_csv, lookup_slab_rate, project_pdc_bank_balance, search_workspace_entries,
    validate_ims_action_and_itc, AutoLedgerCalcMode, BackupFrequency, BackupScheduleSpec,
    BankBatchFormat, BankPaymentRow, CancelReasonCode, ErpScenario, ImsAction, Msme43bhStatus,
    PriceSlab, ScenarioVoucher, ScenarioVoucherKind, SearchEntityKind, StockLotMove,
    StockValuationMethod, TdsDeducteeRow, TdsReturnType, VoucherClass, VoucherClassLine,
    WorkspaceSearchEntry,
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
    pub ims_action_idx: usize,
    pub ims_supplier_tax: String,
    pub ims_declared_itc: String,
    pub ims_remarks: String,
    pub cancel_voucher_id: String,
    pub cancel_reason_idx: usize,
    pub cancel_remarks: String,

    // Banking & Cheque Print
    pub bank_batch_fmt_idx: usize,
    pub cheque_bank_preset: String,
    pub pdc_received: String,
    pub pdc_issued: String,
    pub tds_form_idx: usize,
    pub fy2526_gross_salary: String,
    pub gratuity_basic_da: String,
    pub gratuity_years: String,

    // Edit Log, Cross Search & OS Backup
    pub edit_log_user_filter: String,
    pub cross_search_query: String,
    pub backup_exec_path: String,
    pub generated_output_preview: String,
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
        ui.horizontal_wrapped(|ui| {
            for (idx, lbl) in [
                "Voucher Classes",
                "Scenarios (What-If)",
                "Exception Reports",
                "Columnar Register",
                "Cash/Bank Book",
                "Schedule III",
                "MSME 43B(h)",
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
            _ => self.draw_msme_43bh_tab(ui),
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
            if primary_button(ui, pal, "Save Scenario").clicked() {
                let mut kinds = Vec::new();
                if self.parity_ui.sc_include_optional {
                    kinds.push(ScenarioVoucherKind::Optional);
                }
                if self.parity_ui.sc_include_reversing {
                    kinds.push(ScenarioVoucherKind::ReversingJournal);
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
            .filter(|v| !v.is_cancelled && (v.is_optional || v.is_post_dated))
            .map(|v| ScenarioVoucher {
                id: v.id.clone(),
                kind: ScenarioVoucherKind::Optional,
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
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.parity_ui.gst_tab, 0, "GSTR-3B JSON & GSTR-9");
            ui.selectable_value(&mut self.parity_ui.gst_tab, 1, "IMS Action & ITC Reduction");
            ui.selectable_value(&mut self.parity_ui.gst_tab, 2, "Uncertain & Joint Cancel");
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
            ui.selectable_value(&mut self.parity_ui.bank_tab, 0, "e-Payment Bank Batch");
            ui.selectable_value(&mut self.parity_ui.bank_tab, 1, "CTS-2010 Cheque & PDC");
            ui.selectable_value(&mut self.parity_ui.bank_tab, 2, "TDS FVU (24Q/26Q/27EQ)");
            ui.selectable_value(&mut self.parity_ui.bank_tab, 3, "FY25-26 Tax & Gratuity");
        });
        ui.separator();

        match self.parity_ui.bank_tab {
            0 => {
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
            }
            1 => {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Bank Preset (HDFC/ICICI/SBI/AXIS/KOTAK):");
                    ui.add(egui::TextEdit::singleline(&mut self.parity_ui.cheque_bank_preset).desired_width(100.0));
                    if primary_button(ui, &pal, "Apply CTS-2010 Preset").clicked() {
                        let cfg = cts2010_preset(&self.parity_ui.cheque_bank_preset);
                        self.parity_ui.generated_output_preview = format!("{cfg:#?}");
                        self.active_company_mut().cheque_print_configs.push(cfg);
                        self.persist();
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
                                challan_no: if t.settled { "SETTLED".into() } else { String::new() },
                            })
                            .collect();
                        self.parity_ui.generated_output_preview = format_tds_fvu_csv(form, &rows);
                    }
                });
            }
            _ => {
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
                        let mut before = BTreeMap::new();
                        let mut after = BTreeMap::new();
                        before.insert("action".into(), "previous".into());
                        after.insert("action".into(), log.action.clone());
                        after.insert("summary".into(), log.summary.clone());
                        let diffs = compute_version_diff(&before, &after);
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
                ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.parity_ui.generated_output_preview)
                            .code_editor()
                            .desired_width(f32::INFINITY),
                    );
                });
            }
            _ => {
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
        }
    }
}
