#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accounting;
mod api_server;
mod audit;
mod auth;
mod backup_scheduler;
mod bill_allocation;
mod brs;
mod calculator;
mod charts;
mod cloud_sync;
mod erp_extensions;
mod excel_export;
mod font_engine;
mod gst;
mod gst_ims;
mod help_guide;
mod hsn_sac;
mod json_exchange;
mod lan_sync;
mod logistics;
mod mcp;
mod models;
mod openfoodfacts_lookup;
mod pdf_export;
mod pdf_import;
mod pos;
mod sample_data;
mod smart_find;
mod sqlite_store;
mod theme_engine;
mod ui;
mod ui_engine;
mod upi;
mod whatsapp_share;
mod xml_exchange;

#[cfg(test)]
mod erp_unit_suite;
#[cfg(test)]
mod ind_as_verification;
#[cfg(test)]
mod test_md_suite;
#[cfg(test)]
mod ui_pipeline_tests;

use crate::accounting::compute_financials;
use crate::audit::{export_audit_working_papers_pdf, run_indian_audit, AuditPeriodKind};
use crate::brs::{
    auto_reconcile_statement, compute_brs_summary, create_spot_voucher_from_statement,
    export_brs_pdf, parse_bank_statement_csv,
};
use crate::excel_export::{export_audit_to_excel, export_invoices_to_excel};
use crate::gst::{compute_gstr1, compute_gstr3b, validate_gstin};
use crate::models::{dec, BankAccount, BankAccountType, Decimal, Employee, InvoiceTemplate, VoucherType};
use crate::pdf_export::export_invoice_pdf;
use crate::pdf_import::{convert_parsed_invoice_to_journal, parse_pdf_invoice_file};
use crate::sample_data::{create_blank_company, create_default_workspace, load_workspace};
use crate::ui::{Screen, TCraftApp};
use crate::upi::{build_upi_uri, generate_qr_bitmap};
use eframe::egui;
use serde::Serialize;
use std::path::PathBuf;

struct EframeApp {
    inner: TCraftApp,
    screenshot_path: Option<PathBuf>,
    frame_count: u32,
    screenshot_requested: bool,
}

impl eframe::App for EframeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.inner.show(ctx);

        if let Some(ref path) = self.screenshot_path {
            self.frame_count += 1;
            ctx.request_repaint();

            if self.frame_count == 60 && !self.screenshot_requested {
                self.screenshot_requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }

            let screenshot_img = ctx.input(|i| {
                i.raw.events.iter().find_map(|ev| {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });

            if let Some(img) = screenshot_img {
                if let Some(parent) = path.parent() {
                    if !parent.as_os_str().is_empty() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                }
                let rgba = image::RgbaImage::from_raw(
                    img.width() as u32,
                    img.height() as u32,
                    img.as_raw().to_vec(),
                );
                if let Some(rgba_img) = rgba {
                    let _ = rgba_img.save(path);
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else if self.frame_count > 160 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.inner.flush_persistence();
    }
}

#[derive(Serialize)]
struct SelfTestStep {
    step: String,
    passed: bool,
    detail: String,
}

#[derive(Serialize)]
struct SelfTestReport {
    version: u32,
    steps: Vec<SelfTestStep>,
}

fn run_self_test(out_path: &PathBuf) -> Result<(), String> {
    let mut ws = create_default_workspace();
    let mut steps = Vec::new();

    // 1. Multi-company support
    let c3 = create_blank_company("comp_3", "Vindhya Logistics", "Delhi", "07", "07AAACV1122K1Z1");
    ws.companies.push(c3);
    ws.active_company_id = "comp_3".into();
    let multi_ok = ws.companies.len() >= 3 && ws.active_company_id == "comp_3";
    ws.active_company_id = "comp_1".into();

    let mut app = TCraftApp::new(ws);

    // Core step: "move" (navigating across app screens & switching companies)
    let start_screen = app.screen;
    app.navigate(Screen::VoucherEntry);
    let at_voucher = app.screen == Screen::VoucherEntry;
    app.navigate(Screen::InvoicePreview);
    let at_invoice = app.screen == Screen::InvoicePreview;
    app.navigate(Screen::GstReturns);
    let at_gst = app.screen == Screen::GstReturns;
    app.go_back();
    let moved_ok = start_screen == Screen::Gateway
        && at_voucher
        && at_invoice
        && at_gst
        && app.screen == Screen::InvoicePreview
        && multi_ok;
    steps.push(SelfTestStep {
        step: "move".into(),
        passed: moved_ok,
        detail: "Navigated Gateway -> VoucherEntry -> InvoicePreview -> GstReturns and switched across 3 companies".into(),
    });

    // Core step: "act" (add bank/UPI, save GST voucher, generate UPI QR, export PDF)
    let bank = BankAccount {
        id: "bank_test".into(),
        bank_name: "SBI".into(),
        account_holder: "Shree Ganesh Enterprises".into(),
        account_number: "300011223344".into(),
        ifsc_code: "SBIN0000300".into(),
        branch: "Fort Mumbai".into(),
        account_type: BankAccountType::Current,
        upi_id: "shreeganesh@sbi".into(),
        upi_merchant_name: "Shree Ganesh".into(),
        is_default: false,
        cheque_printing_enabled: true,
        opening_balance: dec(50_000.0),
        portal_url: "https://retail.onlinesbi.sbi".into(),
        cheque_books: Vec::new(),
    };
    app.active_company_mut().bank_accounts.push(bank.clone());
    let upi_uri = build_upi_uri(&bank, 160_480.0, "INV/26-27/001", "Payment");
    let qr_ok = generate_qr_bitmap(&upi_uri, 3).map(|b| b.width > 50).unwrap_or(false);

    let before_vouchers = app.active_company().vouchers.len();
    app.reset_draft_voucher(VoucherType::Sales);
    app.save_draft_voucher();
    let after_vouchers = app.active_company().vouchers.len();

    let comp = app.active_company();
    let gstin_ok = validate_gstin(&comp.features.gstin).is_ok();
    let gstr1 = compute_gstr1(comp, "2026-11");
    let gstr3b = compute_gstr3b(comp, "2026-11");

    let tmp_dir = std::env::temp_dir().join("tcraft_selftest");
    let _ = std::fs::create_dir_all(&tmp_dir);
    let mut pdf_ok = true;
    if let Some(v) = comp.vouchers.first() {
        for (idx, tpl) in InvoiceTemplate::all().iter().enumerate() {
            let p = tmp_dir.join(format!("tpl_{}.pdf", idx));
            if export_invoice_pdf(&p, comp, v, *tpl, Some(&bank)).is_err() {
                pdf_ok = false;
            }
            if let Ok(bytes) = std::fs::read(&p) {
                if !bytes.starts_with(b"%PDF-1.4") {
                    pdf_ok = false;
                }
            } else {
                pdf_ok = false;
            }
        }
    } else {
        pdf_ok = false;
    }

    let act_ok = after_vouchers == before_vouchers + 1
        && qr_ok
        && gstin_ok
        && gstr1.b2b_count >= 1
        && gstr3b.outward_taxable > Decimal::ZERO
        && pdf_ok;

    // Test Employee addition, PDF invoice import -> Journal, and Date-range Excel export
    app.active_company_mut().employees.push(Employee {
        id: "emp_test".into(),
        name: "Anita Desai".into(),
        group: "Sales".into(),
        designation: "Manager".into(),
        pan: "ABCDE1234F".into(),
        uan: "100112233445".into(),
        esi_number: String::new(),
        bank_account: "SBI-998877".into(),
        ifsc_code: "SBIN0000300".into(),
        monthly_basic: dec(40_000.0),
        hra: dec(16_000.0),
        conveyance: dec(2_000.0),
        pf_applicable: true,
        esi_applicable: false,
        pt_applicable: true,
        tds_monthly: dec(1_000.0),
    });
    let emp_ok = app.active_company().employees.len() >= 2;

    let sample_pdf = tmp_dir.join("tpl_0.pdf");
    let pdf_imp_ok = if let Ok(parsed) = parse_pdf_invoice_file(&sample_pdf) {
        let jv = convert_parsed_invoice_to_journal(app.active_company_mut(), &parsed, true);
        let ok = jv.voucher_type == VoucherType::Journal && !jv.entries.is_empty();
        app.active_company_mut().vouchers.push(jv);
        ok
    } else {
        false
    };

    let xlsx_path = tmp_dir.join("invoices_nov.xlsx");
    let xlsx_ok = export_invoices_to_excel(&xlsx_path, app.active_company(), "2026-11-01", "2026-11-30")
        .map(|cnt| {
            cnt >= 1
                && std::fs::read(&xlsx_path)
                    .map(|b| b.starts_with(b"PK\x03\x04"))
                    .unwrap_or(false)
        })
        .unwrap_or(false);

    // Verify built-in MCP JSON-RPC 2.0 server (initialize + tools/list)
    let mcp_init = mcp::handle_mcp_request(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {}
    }));
    let mcp_tools = mcp::handle_mcp_request(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list",
        "params": {}
    }));
    let mcp_ok = mcp_init
        .and_then(|v| v.get("result")?.get("serverInfo")?.get("name")?.as_str().map(|s| s == "tcraft-mcp"))
        .unwrap_or(false)
        && mcp_tools
            .and_then(|v| v.get("result")?.get("tools")?.as_array().map(|a| a.len() >= 9))
            .unwrap_or(false);

    // Verify Yearly & Quarterly Indian Accounting Standard Audit Prep
    let audit_q3 = run_indian_audit(app.active_company(), AuditPeriodKind::Q3OctDec, 2026);
    let audit_yr = run_indian_audit(app.active_company(), AuditPeriodKind::Yearly, 2026);
    let audit_pdf = tmp_dir.join("audit_q3.pdf");
    let audit_xlsx = tmp_dir.join("audit_yearly.xlsx");
    let audit_ok = !audit_q3.checks.is_empty()
        && !audit_yr.checks.is_empty()
        && export_audit_working_papers_pdf(&audit_pdf, &audit_q3).is_ok()
        && export_audit_to_excel(&audit_xlsx, &audit_yr).is_ok();

    // Verify TCraft BRS & ICAI Bank Reconciliation
    let mut stmt_rows = parse_bank_statement_csv(
        "Date,Description,Instrument,Withdrawal,Deposit\n2026-11-21,CHQ-00412 Office Rent,CHQ-00412,35000.00,0\n2026-11-22,Bank SMS & Maintenance Charges,CHG-01,295.00,0\n",
    );
    let matched = auto_reconcile_statement(app.active_company_mut(), &mut stmt_rows);
    let bank_lid = app
        .active_company()
        .ledgers
        .iter()
        .find(|l| l.group == "Bank Accounts")
        .map(|l| l.id.clone())
        .unwrap_or_default();
    if let Some(unlinked) = stmt_rows.iter_mut().find(|r| r.matched_voucher_id.is_none()) {
        let _ = create_spot_voucher_from_statement(app.active_company_mut(), unlinked, &bank_lid);
    }
    let brs_sum = compute_brs_summary(app.active_company(), &bank_lid);
    let brs_pdf = tmp_dir.join("brs.pdf");
    let brs_ok = matched >= 1
        && (brs_sum.balance_as_per_books + brs_sum.unpresented_cheques_add - brs_sum.uncredited_deposits_less - brs_sum.balance_as_per_bank).abs() < 0.01
        && export_brs_pdf(&brs_pdf, app.active_company(), &brs_sum).is_ok();

    steps.push(SelfTestStep {
        step: "act".into(),
        passed: act_ok && emp_ok && pdf_imp_ok && xlsx_ok && mcp_ok && audit_ok && brs_ok,
        detail: format!(
            "Saved GST voucher ({}->{}), added payroll employee, imported PDF to Journal, exported .xlsx & 4 PDF templates, verified 9+ MCP tools, Ind AS audit & BRS (matched={})",
            before_vouchers, after_vouchers, matched
        ),
    });

    // Core step: "hud" (render UI frame and verify every Screen & ThemePreset Light/Dark)
    let fin = compute_financials(app.active_company(), false);
    let fin_ok = (fin.total_closing_dr - fin.total_closing_cr).abs() < Decimal::ONE && fin.sales_total > Decimal::ZERO;
    let egui_ctx = egui::Context::default();
    let mut screens_rendered = 0usize;
    for &screen in Screen::all() {
        app.navigate(screen);
        let out = egui_ctx.run(Default::default(), |ctx| {
            app.show(ctx);
        });
        if !out.shapes.is_empty() {
            screens_rendered += 1;
        }
    }
    let mut themes_rendered = 0usize;
    app.navigate(Screen::Gateway);
    for &preset in crate::theme_engine::ThemePreset::all() {
        for dark in [false, true] {
            app.ws.theme.preset = preset;
            app.ws.theme.dark_mode = dark;
            let out = egui_ctx.run(Default::default(), |ctx| {
                app.show(ctx);
            });
            if !out.shapes.is_empty() {
                themes_rendered += 1;
            }
        }
    }
    let full_output = egui_ctx.run(Default::default(), |ctx| {
        app.show(ctx);
    });
    let hud_drawn = screens_rendered == Screen::all().len()
        && themes_rendered == crate::theme_engine::ThemePreset::all().len() * 2;
    steps.push(SelfTestStep {
        step: "hud".into(),
        passed: fin_ok && hud_drawn,
        detail: format!(
            "Rendered all {}/{} screens & {}/{} theme modes ({} shapes); Trial Balance Dr={:.2} Cr={:.2}, Net Profit={:.2}",
            screens_rendered,
            Screen::all().len(),
            themes_rendered,
            crate::theme_engine::ThemePreset::all().len() * 2,
            full_output.shapes.len(),
            fin.total_closing_dr,
            fin.total_closing_cr,
            fin.net_profit
        ),
    });

    let report = SelfTestReport { version: 1, steps };
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    std::fs::write(out_path, json).map_err(|e| e.to_string())?;
    Ok(())
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut screenshot_path: Option<PathBuf> = None;
    let mut self_test_path: Option<PathBuf> = None;
    let mut run_mcp = false;

    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" && i + 1 < args.len() {
            screenshot_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--self-test" && i + 1 < args.len() {
            self_test_path = Some(PathBuf::from(&args[i + 1]));
            i += 2;
        } else if args[i] == "--mcp" {
            run_mcp = true;
            i += 1;
        } else {
            i += 1;
        }
    }

    if run_mcp {
        if let Err(e) = mcp::run_mcp_stdio() {
            eprintln!("MCP server error: {}", e);
            std::process::exit(1);
        }
        return Ok(());
    }

    if let Some(ref st_path) = self_test_path {
        if let Err(e) = run_self_test(st_path) {
            eprintln!("Self-test error: {}", e);
            std::process::exit(1);
        }
        return Ok(());
    }

    let is_screenshot = screenshot_path.is_some();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("TCraft — GST Accounting, Inventory, Banking & UPI Invoicing")
        .with_inner_size([1360.0, 860.0]);

    if let Ok(img) = image::load_from_memory(include_bytes!("../assets/icon_512.png")) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        viewport = viewport.with_icon(std::sync::Arc::new(egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        }));
    }

    if is_screenshot {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }

    let mut native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    if is_screenshot {
        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            native_options.event_loop_builder = Some(Box::new(|builder| {
                builder.with_activate_ignoring_other_apps(false);
            }));
        }
    }

    let ws = load_workspace();
    eframe::run_native(
        "TCraft",
        native_options,
        Box::new(move |cc| {
            let mut app = TCraftApp::new(ws);
            let custom = if app.ws.theme.custom_font_path.trim().is_empty() {
                None
            } else {
                Some(app.ws.theme.custom_font_path.as_str())
            };
            if font_engine::apply_font_to_egui(&cc.egui_ctx, app.ws.theme.font_family, custom).is_ok() {
                app.font_initialized = true;
                app.applied_font_choice = app.ws.theme.font_family;
                app.applied_custom_font_path = app.ws.theme.custom_font_path.clone();
            }
            theme_engine::apply_theme_to_egui(&cc.egui_ctx, &app.ws.theme);
            Ok(Box::new(EframeApp {
                inner: app,
                screenshot_path,
                frame_count: 0,
                screenshot_requested: false,
            }))
        }),
    )
}
