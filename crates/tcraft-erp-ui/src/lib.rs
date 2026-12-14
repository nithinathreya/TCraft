pub mod chrome;
pub mod design_tokens;
pub mod form_chatter;
pub mod screens;
pub mod views;
pub mod widgets_advanced;

pub use chrome::*;
pub use design_tokens::*;
pub use form_chatter::*;
pub use views::*;
pub use widgets_advanced::*;

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, RawInput, Rect, Vec2};
    use rust_decimal::Decimal;
    use std::str::FromStr;

    fn assert_aa(name: &str, fg: egui::Color32, bg: egui::Color32) {
        let ratio = contrast_ratio(fg, bg);
        assert!(
            ratio >= 4.5,
            "WCAG 2.1 AA contrast failed for {name}: {ratio:.2}:1 (expected >= 4.5:1)"
        );
    }

    #[test]
    fn wcag_aa_contrast_light_and_dark() {
        for (mode, tokens) in [
            ("light", ErpDesignTokens::erp_light(1.0)),
            ("dark", ErpDesignTokens::erp_dark(1.0)),
        ] {
            assert_aa(&format!("{mode} text_primary on canvas"), tokens.text_primary, tokens.canvas);
            assert_aa(&format!("{mode} text_primary on surface"), tokens.text_primary, tokens.surface);
            assert_aa(
                &format!("{mode} text_primary on surface_subtle"),
                tokens.text_primary,
                tokens.surface_subtle,
            );
            assert_aa(
                &format!("{mode} text_secondary on surface"),
                tokens.text_secondary,
                tokens.surface,
            );
            assert_aa(
                &format!("{mode} text_muted on surface"),
                tokens.text_muted,
                tokens.surface,
            );
            assert_aa(&format!("{mode} success fg/bg"), tokens.success.fg, tokens.success.bg);
            assert_aa(&format!("{mode} warning fg/bg"), tokens.warning.fg, tokens.warning.bg);
            assert_aa(&format!("{mode} danger fg/bg"), tokens.danger.fg, tokens.danger.bg);
            assert_aa(&format!("{mode} info fg/bg"), tokens.info.fg, tokens.info.bg);
            assert_aa(&format!("{mode} kpi_peach fg/bg"), tokens.kpi_peach.fg, tokens.kpi_peach.bg);
            assert_aa(
                &format!("{mode} kpi_lavender fg/bg"),
                tokens.kpi_lavender.fg,
                tokens.kpi_lavender.bg,
            );
            assert_aa(&format!("{mode} kpi_cyan fg/bg"), tokens.kpi_cyan.fg, tokens.kpi_cyan.bg);
        }
    }

    #[test]
    fn format_inr_indian_grouping() {
        assert_eq!(format_inr(Decimal::from_str("0").unwrap()), "₹0.00");
        assert_eq!(format_inr(Decimal::from_str("999.5").unwrap()), "₹999.50");
        assert_eq!(format_inr(Decimal::from_str("1425800").unwrap()), "₹14,25,800.00");
        assert_eq!(format_inr(Decimal::from_str("-25000.75").unwrap()), "-₹25,000.75");
    }

    #[test]
    fn scoped_v2_components_do_not_leak_to_global_style() {
        let ctx = Context::default();
        let mut raw = RawInput::default();
        raw.screen_rect = Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1280.0, 800.0)));
        let global_before = ctx.style().visuals.panel_fill;
        let tokens = ErpDesignTokens::erp_light(1.0);

        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                with_erp_theme(ui, &tokens, |ui| {
                    assert_eq!(ui.style().visuals.panel_fill, tokens.canvas);
                    let _ = erp_top_navbar(
                        ui,
                        &tokens,
                        &TopNavbarConfig {
                            module_title: "Sales",
                            sub_menus: &["Orders", "CRM", "Pricelists"],
                            active_sub_menu: 0,
                            sub_menu_groups: &[],
                            discuss_unread: 2,
                            activities_due: 3,
                            company_name: "TCraft Demo",
                            companies: &[("c1", "TCraft Demo"), ("c2", "TCraft Exports")],
                            active_company_id: "c1",
                            user_initial: "A",
                        },
                    );
                    let mut search = String::new();
                    let mut chips = vec![FilterChip {
                        key: "my".into(),
                        label: "My Quotations".into(),
                    }];
                    let mut view = ErpViewMode::List;
                    let smart = vec![SmartButtonSpec {
                        id: "del".into(),
                        icon: "🚚".into(),
                        label: "Delivery".into(),
                        value: "2".into(),
                    }];
                    let mut cp = ControlPanelState {
                        is_form_view: true,
                        parent_crumb: Some("Quotations"),
                        title: "SO/2026/0042",
                        secondary_action_label: Some("Upload"),
                        search_query: &mut search,
                        filter_chips: &mut chips,
                        smart_buttons: &smart,
                        page_label: "1 / 4",
                        available_views: &[ErpViewMode::List, ErpViewMode::Kanban, ErpViewMode::Graph],
                        active_view: &mut view,
                    };
                    let _ = erp_control_panel(ui, &tokens, &mut cp);
                    let _ = erp_statusbar(
                        ui,
                        &tokens,
                        &["Confirm", "Send"],
                        &["Cancel"],
                        &[
                            StageStep {
                                id: "draft".into(),
                                label: "Quotation".into(),
                                locked: false,
                                duration_badge: None,
                            },
                            StageStep {
                                id: "sale".into(),
                                label: "Sales Order".into(),
                                locked: true,
                                duration_badge: None,
                            },
                        ],
                        "draft",
                    );
                    let _ = erp_pastel_kpi_strip(
                        ui,
                        &tokens,
                        &[
                            (2, "To Confirm", tokens.kpi_peach),
                            (1, "To Deliver", tokens.kpi_lavender),
                            (3, "To Invoice", tokens.kpi_cyan),
                        ],
                    );
                    let mut tab = 0;
                    let mut chatter = ChatterState {
                        attachments_count: 1,
                        followers_count: 2,
                        ..Default::default()
                    };
                    erp_two_pane_form(
                        ui,
                        &tokens,
                        true,
                        |ui| {
                            erp_form_tabs(ui, &tokens, &["Order Lines", "Other Info"], &mut tab);
                            erp_totals_block(
                                ui,
                                &tokens,
                                Decimal::from(100000),
                                Decimal::from(18000),
                                Decimal::from(118000),
                                Some(Decimal::from(24000)),
                            );
                        },
                        |ui| {
                            let _ = erp_chatter_panel(
                                ui,
                                &tokens,
                                &mut chatter,
                                &[ChatterEntry {
                                    author: "Asha".into(),
                                    date_group: "Today".into(),
                                    relative_time: "2m ago".into(),
                                    body: "Updated stage".into(),
                                    field_diffs: vec![("State".into(), "Draft".into(), "Sent".into())],
                                }],
                            );
                        },
                    );
                    erp_line_area_chart(
                        ui,
                        &tokens,
                        "Revenue Trend",
                        &[("Jan", 10.0), ("Feb", 22.0), ("Mar", 18.0)],
                        120.0,
                    );
                    erp_ranked_bar_table(ui, &tokens, "Top Products", &[("Widget A", "₹50,000", 0.8)]);
                    let _ = erp_hierarchy_card(ui, &tokens, "Asha Rao", "Finance Lead", true);
                    erp_state_pill(ui, &tokens, "Quotation Sent");
                });
                assert_eq!(ui.style().visuals.panel_fill, global_before);
            });
        });

        assert_eq!(ctx.style().visuals.panel_fill, global_before);
    }

    #[test]
    fn from_host_clamps_scale() {
        let low = ErpDesignTokens::from_host(false, 0.2);
        let high = ErpDesignTokens::from_host(true, 3.0);
        assert!((low.scale - 0.85).abs() < f32::EPSILON);
        assert!((high.scale - 1.35).abs() < f32::EPSILON);
    }

    #[test]
    fn parity_gate_all_6_screen_modules_and_advanced_widgets() {
        use chrono::NaiveDate;
        let ctx = Context::default();
        let mut raw = RawInput::default();
        raw.screen_rect = Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(1440.0, 900.0)));
        let global_before = ctx.style().visuals.panel_fill;
        let tokens = ErpDesignTokens::erp_light(1.0);

        let mut contact = screens::contacts::ContactCardRecord {
            id: "c1".into(),
            name: "Acme India".into(),
            email: "ops@acme.in".into(),
            location: "Pune".into(),
            tag: "Customer".into(),
            invoice_count: 3,
            sales_count: 5,
            total_invoiced: Decimal::from(240_000),
            is_company: true,
        };
        let mut lines = vec![EditableDocLine {
            id: "l1".into(),
            is_section: false,
            is_note: false,
            product: "Steel Sheet".into(),
            description: "2mm CR".into(),
            qty: Decimal::from(4),
            unit_price: Decimal::from(2500),
            tax_label: "18% GST".into(),
            tax_rate_pct: Decimal::from(18),
        }];
        assert_eq!(lines[0].subtotal(), Decimal::from(10_000));
        assert_eq!(lines[0].tax_amount(), Decimal::from(1_800));

        let mut pdf = PdfPreviewState {
            expanded: true,
            current_page: 1,
            total_pages: 2,
            zoom_pct: 100,
            document_title: "INV/2026/0001".into(),
            preview_lines: vec!["Line 1: Steel Sheet".into()],
        };
        let mut cal = CalendarViewState {
            year: 2026,
            month: 12,
            selected_day: NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(),
            granularity: "Month".into(),
            show_sidebar: true,
            stage_filters: vec![("Open".into(), true), ("Done".into(), true)],
        };
        let mut products = vec![screens::sales_products::ProductCardRecord {
            id: "p1".into(),
            name: "Motor Assembly".into(),
            kind: "Goods".into(),
            invoicing_policy: "Ordered".into(),
            hsn_sac: "8501".into(),
            sale_price: Decimal::from(12_000),
            cost_price: Decimal::from(8_500),
            on_hand: Decimal::from(14),
            sold: Decimal::from(9),
            favorite: true,
        }];
        let mut proj_cards = vec![screens::projects::ProjectCardItem {
            id: "pr1".into(),
            name: "ERP Rollout".into(),
            customer: "Acme India".into(),
            task_count: 6,
            favorite: false,
        }];
        let mut disc_state = screens::collaboration::DiscussState {
            active_thread_id: "TCraftBot".into(),
            ..Default::default()
        };
        let mut emp = screens::employees::EmployeeCard {
            id: "e1".into(),
            name: "Asha Rao".into(),
            job_title: "Finance Lead".into(),
            email: "asha@tcraft.in".into(),
            department: "Finance".into(),
            online: true,
        };
        let mut sel_dept = None;
        let mut tab = 0usize;
        let mut chatter = ChatterState::default();
        let mut measure = "Total Amount".to_string();
        let mut cumulative = false;
        let mut chart_mode = 1usize;
        let mut task_title = "Kickoff".to_string();
        let mut task_desc = "Plan milestones".to_string();
        let mut task_due = "2026-12-20".to_string();

        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                with_erp_theme(ui, &tokens, |ui| {
                    // Contacts
                    let _ = screens::contacts::draw_contact_overview(ui, &tokens, &[contact.clone()]);
                    let _ = screens::contacts::draw_contact_detail(
                        ui,
                        &tokens,
                        &mut contact,
                        &mut tab,
                        &mut chatter,
                        &[],
                    );
                    // Sales & Products
                    let _ = screens::sales_products::draw_sales_overview(
                        ui,
                        &tokens,
                        2,
                        1,
                        3,
                        &[screens::sales_products::SalesOrderSummaryRow {
                            id: "so1".into(),
                            number: "SO/001".into(),
                            customer: "Acme".into(),
                            date_label: "2026-12-10".into(),
                            untaxed: Decimal::from(10_000),
                            total: Decimal::from(11_800),
                            state: "Draft".into(),
                            overdue: false,
                        }],
                    );
                    let _ = screens::sales_products::draw_sales_quotation(
                        ui,
                        &tokens,
                        "SO/001",
                        "draft",
                        &mut lines,
                        &mut tab,
                        &mut chatter,
                        &[],
                        Some(Decimal::from(2_000)),
                    );
                    let _ = screens::sales_products::draw_product_catalog(ui, &tokens, &mut products);
                    screens::sales_products::draw_product_detail(ui, &tokens, &mut products[0]);
                    screens::sales_products::draw_graph_analysis(
                        ui,
                        &tokens,
                        "Sales Analysis",
                        &mut measure,
                        &mut cumulative,
                        &mut chart_mode,
                        &[("Oct", 10.0), ("Nov", 15.0), ("Dec", 22.0)],
                    );
                    screens::sales_products::draw_erp_dashboard(
                        ui,
                        &tokens,
                        &[("Oct", 10.0), ("Nov", 18.0)],
                        &[("Motor", "₹12,000", 0.9)],
                        &[("Hardware", 70.0), ("Services", 30.0)],
                    );
                    // Invoicing
                    let _ = screens::invoicing::draw_invoice_list(
                        ui,
                        &tokens,
                        false,
                        &[screens::invoicing::InvoiceRowItem {
                            id: "inv1".into(),
                            number: "INV/001".into(),
                            partner: "Acme".into(),
                            due_label: "2026-12-01".into(),
                            overdue: true,
                            total: Decimal::from(11_800),
                            state: "Posted".into(),
                        }],
                    );
                    let _ = screens::invoicing::draw_invoice_detail(
                        ui,
                        &tokens,
                        "INV/001",
                        "draft",
                        &mut lines,
                        &mut pdf,
                    );
                    screens::invoicing::draw_invoicing_dashboard(
                        ui,
                        &tokens,
                        &[("Oct", 12.0), ("Nov", 20.0)],
                        &[("INV/001", "₹11,800", 1.0)],
                        &["Oct", "Nov"],
                        &[("Acme", vec![Decimal::from(5000), Decimal::from(6800)])],
                    );
                    // Projects
                    let _ = screens::projects::draw_project_overview(ui, &tokens, &mut proj_cards);
                    let _ = screens::projects::draw_task_detail(
                        ui,
                        &tokens,
                        &mut task_title,
                        &mut task_desc,
                        "Open",
                        &mut task_due,
                        &mut chatter,
                        &[],
                    );
                    let _ = screens::projects::draw_task_calendar(
                        ui,
                        &tokens,
                        &mut cal,
                        &[CalendarEventItem {
                            id: "ev1".into(),
                            date: NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(),
                            title: "Sprint Review".into(),
                            stage: "Open".into(),
                        }],
                    );
                    // Employees
                    let depts = [("Finance", 1usize)];
                    let _ = screens::employees::draw_employee_overview(
                        ui,
                        &tokens,
                        &depts,
                        &mut sel_dept,
                        &[emp.clone()],
                    );
                    let _ = screens::employees::draw_employee_profile(
                        ui,
                        &tokens,
                        &mut emp,
                        &mut tab,
                        &mut chatter,
                        &[],
                    );
                    let _ = screens::employees::draw_departments_grid(
                        ui,
                        &tokens,
                        &[screens::employees::DepartmentCard {
                            id: "d1".into(),
                            name: "Finance".into(),
                            manager_name: "Asha Rao".into(),
                            employee_count: 1,
                        }],
                    );
                    let _ = screens::employees::draw_employee_hierarchy(
                        ui,
                        &tokens,
                        &depts,
                        &mut sel_dept,
                        &[emp.clone()],
                    );
                    // Collaboration
                    let _ = screens::collaboration::draw_todo_board(
                        ui,
                        &tokens,
                        &[screens::collaboration::TodoBoardItem {
                            id: "td1".into(),
                            title: "Approve PO".into(),
                            bucket: "Today".into(),
                            done: false,
                        }],
                    );
                    let _ = screens::collaboration::draw_discuss_view(
                        ui,
                        &tokens,
                        &mut disc_state,
                        &[screens::collaboration::DiscussThread {
                            id: "TCraftBot".into(),
                            name: "TCraftBot".into(),
                            preview: "Welcome!".into(),
                            date_label: "Today".into(),
                            unread: true,
                            is_group: false,
                        }],
                        &[screens::collaboration::DiscussMessage {
                            sender: "TCraftBot".into(),
                            timestamp: "10:00".into(),
                            body: "All ERP checks passed.".into(),
                            is_bot: true,
                        }],
                    );
                });
                assert_eq!(ui.style().visuals.panel_fill, global_before);
            });
        });

        assert_eq!(ctx.style().visuals.panel_fill, global_before);
    }
}
