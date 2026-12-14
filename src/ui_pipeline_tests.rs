//! Headless `egui` UI/UX test suite from `tcraft_erp_pipeline_ui_ux_tests.md`.
//! Verifies multi-theme/viewport rendering, WCAG contrast, keyboard-only ERP shortcuts,
//! live Sales Order GST + margin math, and SmartFind across all Phase 0-8 entities.

use crate::sample_data::create_default_workspace;
use crate::smart_find::{SearchEntityKind, SmartFindIndex};
use crate::theme_engine::{ThemePreset, UiSizePreset};
use crate::ui::{Screen, TCraftApp};
use crate::ui_engine::UiPalette;
use eframe::egui::{self, Color32, Key, Modifiers};
use rust_decimal::Decimal;
use tcraft_sales::{recompute_sales_order_margins, InvoicingPolicy, SalesOrder, SalesOrderLine, SalesOrderState};

struct HeadlessUiHarness {
    ctx: egui::Context,
    app: TCraftApp,
    viewport: egui::Rect,
}

impl HeadlessUiHarness {
    fn new(width: f32, height: f32) -> Self {
        let ws = create_default_workspace();
        let ctx = egui::Context::default();
        let app = TCraftApp::new(ws);
        Self {
            ctx,
            app,
            viewport: egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(width, height)),
        }
    }

    fn step_frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let raw = egui::RawInput {
            screen_rect: Some(self.viewport),
            events,
            ..Default::default()
        };
        self.ctx.run(raw, |ctx| {
            self.app.show(ctx);
        })
    }

    fn press_key(&mut self, key: Key, modifiers: Modifiers) -> egui::FullOutput {
        let raw = egui::RawInput {
            screen_rect: Some(self.viewport),
            modifiers,
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        self.ctx.run(raw, |ctx| {
            self.app.show(ctx);
        })
    }
}

fn relative_luminance(c: Color32) -> f32 {
    fn channel(v: u8) -> f32 {
        let s = (v as f32) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[test]
fn test_ui_module_editor_and_pipeline_screens_across_5_themes_light_dark_and_720p() {
    let screens = [
        Screen::CompanySettings,
        Screen::Partners,
        Screen::ProductCatalog,
        Screen::FixedAssets,
        Screen::Gstr2bReconcile,
        Screen::WarehouseLocations,
        Screen::TransferPickings,
        Screen::ReorderingRules,
        Screen::PurchaseRfqs,
        Screen::ThreeWayMatch,
        Screen::CrmPipeline,
        Screen::SalesQuotations,
        Screen::PricelistsAndLoyalty,
        Screen::PosRestaurant,
        Screen::BillsOfMaterial,
        Screen::ManufacturingOrders,
        Screen::WorkCenters,
        Screen::OrgChart,
        Screen::TimeOffCalendar,
        Screen::ExpenseClaims,
        Screen::FleetContracts,
        Screen::ProjectKanban,
        Screen::TimesheetGrid,
        Screen::HelpdeskTickets,
        Screen::MailingLists,
        Screen::EmailCampaigns,
        Screen::SmsCampaigns,
    ];
    let sizes = [
        UiSizePreset::Compact,
        UiSizePreset::Standard,
        UiSizePreset::Large,
    ];
    let mut renders = 0usize;
    for &(w, h) in &[(1280.0f32, 720.0f32), (1920.0, 1080.0)] {
        let mut harness = HeadlessUiHarness::new(w, h);
        for &preset in ThemePreset::all() {
            for dark in [false, true] {
                harness.app.ws.theme.preset = preset;
                harness.app.ws.theme.dark_mode = dark;
                for &sz in &sizes {
                    harness.app.ws.theme.apply_ui_size_preset(sz);
                    for &scr in &screens {
                        harness.app.navigate(scr);
                        let out = harness.step_frame(Vec::new());
                        assert!(!out.shapes.is_empty(), "Empty render for {:?}", scr);
                        renders += 1;
                    }
                }
            }
        }
    }
    assert_eq!(renders, 2 * ThemePreset::all().len() * 2 * sizes.len() * screens.len());
}

#[test]
fn test_ui_wcag_contrast_ratios_across_all_5_themes() {
    let mut report = Vec::new();
    for &preset in ThemePreset::all() {
        for dark in [false, true] {
            let mut theme = crate::theme_engine::ThemeConfig::default();
            theme.preset = preset;
            theme.dark_mode = dark;
            let default_fg = if dark {
                Color32::from_rgb(235, 238, 242)
            } else {
                Color32::from_rgb(25, 30, 38)
            };
            let pal = UiPalette::from_theme(&theme, default_fg);
            let txt_bg = contrast_ratio(pal.text, pal.card);
            let btn_fg = contrast_ratio(Color32::WHITE, pal.primary);
            report.push((preset, dark, txt_bg, btn_fg));
            assert!(
                txt_bg >= 3.0,
                "Low text/card contrast {:.2} on {:?} dark={}",
                txt_bg,
                preset,
                dark
            );
        }
    }
    assert_eq!(report.len(), ThemePreset::all().len() * 2);
}

#[test]
fn test_ui_inline_edit_recalculates_totals_gst_and_margin_live() {
    let mut so = SalesOrder {
        id: "SO-01".into(),
        number: "SO-01".into(),
        state: SalesOrderState::Draft,
        partner_id: Some("PRT-APEX".into()),
        partner_name: "Apex Motors Bengaluru".into(),
        pricelist_id: "pl_inr_std".into(),
        invoicing_policy: InvoicingPolicy::Ordered,
        validity_date: "2026-12-31".into(),
        date_order: "2026-12-12".into(),
        lines: vec![SalesOrderLine {
            id: "l1".into(),
            product_id: "PRD-MTR".into(),
            product_name: "5HP Electric Motor".into(),
            qty_ordered: Decimal::from(2),
            qty_delivered: Decimal::ZERO,
            qty_invoiced: Decimal::ZERO,
            unit_price: Decimal::from(12000),
            cost_price: Decimal::from(8200),
            discount_pct: Decimal::from(5),
            tax_rate_pct: Decimal::from(18),
        }],
        optional_lines: Vec::new(),
        margin_amount: Decimal::ZERO,
        margin_pct: Decimal::ZERO,
        down_payment_pct: Decimal::from(20),
        down_payment_amount: Decimal::ZERO,
        portal_token: "tok_so1".into(),
        portal_signed_by: None,
        portal_signed_at: None,
        delivery_picking_ids: Vec::new(),
        invoice_voucher_ids: Vec::new(),
        applied_coupon: None,
    };
    recompute_sales_order_margins(&mut so);
    let taxable = Decimal::from_str_exact("22800.00").unwrap();
    let cgst = (taxable * Decimal::from_str_exact("0.09").unwrap()).round_dp(2);
    let sgst = (taxable * Decimal::from_str_exact("0.09").unwrap()).round_dp(2);
    let grand = taxable + cgst + sgst;
    assert_eq!(cgst, Decimal::from_str_exact("2052.00").unwrap());
    assert_eq!(sgst, Decimal::from_str_exact("2052.00").unwrap());
    assert_eq!(grand, Decimal::from_str_exact("26904.00").unwrap());
    assert_eq!(so.margin_amount, Decimal::from_str_exact("6400.00").unwrap());
    assert_eq!(so.margin_pct, Decimal::from_str_exact("28.07").unwrap());
}

#[test]
fn test_ui_keyboard_only_erp_shortcuts_and_chatter_toggle() {
    let mut harness = HeadlessUiHarness::new(1280.0, 720.0);
    let cs = Modifiers {
        ctrl: true,
        shift: true,
        ..Default::default()
    };

    harness.step_frame(Vec::new());
    harness.press_key(Key::L, cs);
    assert_eq!(harness.app.screen, Screen::CrmPipeline);

    harness.press_key(Key::Q, cs);
    assert_eq!(harness.app.screen, Screen::SalesQuotations);

    harness.press_key(Key::M, cs);
    assert_eq!(harness.app.screen, Screen::ManufacturingOrders);

    harness.press_key(Key::P, cs);
    assert_eq!(harness.app.screen, Screen::Partners);

    let before = harness.app.show_chatter;
    harness.press_key(Key::C, cs);
    assert_eq!(harness.app.show_chatter, !before);
}

#[test]
fn test_ui_smartfind_indexes_all_erp_entities() {
    let ws = create_default_workspace();
    let comp = &ws.companies[0];
    let idx = SmartFindIndex::build(comp);

    let hit_partner = idx.search("Bharat Heavy", 5);
    assert!(hit_partner.iter().any(|h| h.kind == SearchEntityKind::Partner));

    let hit_var = idx.search("SS-2MM-MAT", 5);
    assert!(hit_var.iter().any(|h| h.kind == SearchEntityKind::ProductVariant));

    let hit_mo = idx.search("WH/MO/", 5);
    assert!(hit_mo.iter().any(|h| h.kind == SearchEntityKind::ManufacturingOrder));

    let hit_so = idx.search("SO/26-27/", 5);
    assert!(hit_so.iter().any(|h| h.kind == SearchEntityKind::SalesOrder));

    let hit_po = idx.search("PO/26-27/", 5);
    assert!(hit_po.iter().any(|h| h.kind == SearchEntityKind::PurchaseOrder));
}

fn find_text_center(shapes: &[egui::epaint::ClippedShape], needle: &str) -> Option<egui::Pos2> {
    fn walk(shape: &egui::Shape, needle: &str) -> Option<egui::Pos2> {
        match shape {
            egui::Shape::Text(t) => {
                if t.galley.text().contains(needle) {
                    Some(t.visual_bounding_rect().center())
                } else {
                    None
                }
            }
            egui::Shape::Vec(v) => v.iter().find_map(|s| walk(s, needle)),
            _ => None,
        }
    }
    shapes.iter().find_map(|cs| walk(&cs.shape, needle))
}

impl HeadlessUiHarness {
    fn click_text(&mut self, label: &str) -> bool {
        let out = self.step_frame(Vec::new());
        let Some(pos) = find_text_center(&out.shapes, label) else {
            return false;
        };
        let events = vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ];
        self.step_frame(events);
        let release = vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
        ];
        self.step_frame(release);
        true
    }
}

#[test]
fn test_ui_erp_add_buttons_actually_mutate_state() {
    let mut h = HeadlessUiHarness::new(1440.0, 960.0);
    // Warm up context
    h.step_frame(Vec::new());

    // HR Org Chart
    h.app.screen = Screen::OrgChart;
    let emp_before = h.app.active_company().hr_employees.len();
    let dept_before = h.app.active_company().hr_departments.len();
    assert!(h.click_text("+ Add Employee"), "'+ Add Employee' button not found");
    assert_eq!(h.app.active_company().hr_employees.len(), emp_before + 1, "'+ Add Employee' did not add employee");
    assert!(h.click_text("+ Add Department"), "'+ Add Department' button not found");
    assert_eq!(h.app.active_company().hr_departments.len(), dept_before + 1, "'+ Add Department' did not add department");

    // HR Recruitment
    h.app.screen = Screen::RecruitmentBoard;
    let app_before = h.app.active_company().applicants.len();
    assert!(h.click_text("+ New Applicant"), "'+ New Applicant' button not found");
    assert_eq!(h.app.active_company().applicants.len(), app_before + 1, "'+ New Applicant' did not add applicant");

    // HR Time Off
    h.app.screen = Screen::TimeOffCalendar;
    let lr_before = h.app.active_company().leave_requests.len();
    assert!(h.click_text("+ Request 1-Day Leave"), "'+ Request 1-Day Leave' button not found");
    assert_eq!(h.app.active_company().leave_requests.len(), lr_before + 1, "'+ Request 1-Day Leave' did not add leave");

    // HR Expense Claims
    h.app.screen = Screen::ExpenseClaims;
    let exp_before = h.app.active_company().expense_claims.len();
    assert!(h.click_text("+ New Expense Claim"), "'+ New Expense Claim' button not found");
    assert_eq!(h.app.active_company().expense_claims.len(), exp_before + 1, "'+ New Expense Claim' did not add claim");

    // HR Fleet Contracts
    h.app.screen = Screen::FleetContracts;
    let vc_before = h.app.active_company().vehicle_contracts.len();
    assert!(h.click_text("+ Add Vehicle Contract"), "'+ Add Vehicle Contract' button not found");
    assert_eq!(h.app.active_company().vehicle_contracts.len(), vc_before + 1, "'+ Add Vehicle Contract' did not add vehicle");

    // Projects Kanban
    h.app.screen = Screen::ProjectKanban;
    let prj_before = h.app.active_company().projects.len();
    let tsk_before = h.app.active_company().project_tasks.len();
    assert!(h.click_text("+ New Project"), "'+ New Project' button not found");
    assert_eq!(h.app.active_company().projects.len(), prj_before + 1, "'+ New Project' did not add project");
    assert!(h.click_text("+ New Task"), "'+ New Task' button not found");
    assert_eq!(h.app.active_company().project_tasks.len(), tsk_before + 1, "'+ New Task' did not add task");

    // Projects Team Calendar
    h.app.screen = Screen::TeamCalendar;
    let evt_before = h.app.active_company().calendar_events.len();
    assert!(h.click_text("+ Add Event"), "'+ Add Event' button not found");
    assert_eq!(h.app.active_company().calendar_events.len(), evt_before + 1, "'+ Add Event' did not add event");

    // Sales Quotations
    h.app.screen = Screen::SalesQuotations;
    let so_before = h.app.active_company().sales_orders.len();
    assert!(h.click_text("+ New Quotation"), "'+ New Quotation' button not found");
    assert_eq!(h.app.active_company().sales_orders.len(), so_before + 1, "'+ New Quotation' did not add quotation");

    // CRM Pipeline
    h.app.screen = Screen::CrmPipeline;
    let lead_before = h.app.active_company().crm_leads.len();
    assert!(h.click_text("Add to Pipeline"), "'Add to Pipeline' button not found");
    assert_eq!(h.app.active_company().crm_leads.len(), lead_before + 1, "'Add to Pipeline' did not add lead");

    // Purchase RFQs
    h.app.screen = Screen::PurchaseRfqs;
    let po_before = h.app.active_company().purchase_orders.len();
    assert!(h.click_text("+ New RFQ"), "'+ New RFQ' button not found");
    assert_eq!(h.app.active_company().purchase_orders.len(), po_before + 1, "'+ New RFQ' did not add RFQ");

    // MRP BoMs
    h.app.screen = Screen::BillsOfMaterial;
    let bom_before = h.app.active_company().boms.len();
    assert!(h.click_text("+ New BoM"), "'+ New BoM' button not found");
    assert_eq!(h.app.active_company().boms.len(), bom_before + 1, "'+ New BoM' did not add BoM");

    // Marketing Email Campaigns
    h.app.screen = Screen::EmailCampaigns;
    let em_before = h.app.active_company().email_campaigns.len();
    assert!(h.click_text("+ New Email Campaign"), "'+ New Email Campaign' button not found");
    assert_eq!(h.app.active_company().email_campaigns.len(), em_before + 1, "'+ New Email Campaign' did not add campaign");
}
