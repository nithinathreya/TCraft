use crate::chrome::erp_secondary_button;
use crate::design_tokens::{format_inr, ErpDesignTokens};
use crate::form_chatter::{
    erp_chatter_panel, erp_form_tabs, erp_statusbar, erp_totals_block, erp_two_pane_form,
    ChatterEntry, ChatterState, StageStep, StatusbarEvent,
};
use crate::views::{erp_line_area_chart, erp_pastel_kpi_strip, erp_ranked_bar_table, erp_state_pill};
use crate::widgets_advanced::{erp_editable_line_table, erp_treemap_card, EditableDocLine, LineTableAction};
use egui::{ComboBox, RichText, ScrollArea, Sense, Ui};
use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct SalesOrderSummaryRow {
    pub id: String,
    pub number: String,
    pub customer: String,
    pub date_label: String,
    pub untaxed: Decimal,
    pub total: Decimal,
    pub state: String,
    pub overdue: bool,
}

#[derive(Debug, Clone)]
pub struct ProductCardRecord {
    pub id: String,
    pub name: String,
    pub kind: String, // "Goods", "Service", "Combo"
    pub invoicing_policy: String,
    pub hsn_sac: String,
    pub sale_price: Decimal,
    pub cost_price: Decimal,
    pub on_hand: Decimal,
    pub sold: Decimal,
    pub favorite: bool,
}

#[derive(Debug, Clone)]
pub enum SalesOverviewAction {
    OpenOrder(String),
    FilterKpi(usize),
}

/// Sales overview: 3 clickable pastel KPI tiles + semantic List Table.
pub fn draw_sales_overview(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    to_confirm: u32,
    to_deliver: u32,
    to_invoice: u32,
    rows: &[SalesOrderSummaryRow],
) -> Option<SalesOverviewAction> {
    let mut act = None;
    if let Some(kpi) = erp_pastel_kpi_strip(
        ui,
        tokens,
        &[
            (to_confirm, "To Confirm", tokens.kpi_peach),
            (to_deliver, "To Deliver", tokens.kpi_lavender),
            (to_invoice, "To Invoice", tokens.kpi_cyan),
        ],
    ) {
        act = Some(SalesOverviewAction::FilterKpi(kpi));
    }
    ui.add_space(8.0);
    egui::Grid::new("sales_overview_grid")
        .striped(true)
        .num_columns(5)
        .spacing([18.0, 6.0])
        .show(ui, |ui| {
            for h in ["Number", "Customer", "Order Date", "Total", "Status"] {
                ui.label(RichText::new(h).strong().color(tokens.text_secondary));
            }
            ui.end_row();
            for r in rows {
                let num_col = if r.state.eq_ignore_ascii_case("draft") {
                    tokens.accent_teal
                } else {
                    tokens.text_primary
                };
                if ui.link(RichText::new(&r.number).color(num_col).strong()).clicked() {
                    act = Some(SalesOverviewAction::OpenOrder(r.id.clone()));
                }
                ui.label(&r.customer);
                ui.label(
                    RichText::new(&r.date_label)
                        .color(if r.overdue { tokens.danger.fg } else { tokens.text_secondary }),
                );
                ui.label(RichText::new(format_inr(r.total)).monospace());
                erp_state_pill(ui, tokens, &r.state);
                ui.end_row();
            }
        });
    act
}

/// Sales Quotation two-pane form with statusbar chevrons, editable lines, totals & chatter.
#[allow(clippy::too_many_arguments)]
pub fn draw_sales_quotation(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    number: &str,
    active_stage: &str,
    lines: &mut [EditableDocLine],
    active_tab: &mut usize,
    chatter: &mut ChatterState,
    entries: &[ChatterEntry],
    margin: Option<Decimal>,
) -> (Option<StatusbarEvent>, Option<LineTableAction>) {
    let stages = vec![
        StageStep { id: "draft".into(), label: "Quotation".into(), locked: false, duration_badge: None },
        StageStep { id: "sent".into(), label: "Quotation Sent".into(), locked: false, duration_badge: None },
        StageStep { id: "sale".into(), label: "Sales Order".into(), locked: true, duration_badge: None },
    ];
    let sb = erp_statusbar(
        ui,
        tokens,
        &["Confirm", "Send"],
        &["Preview", "Cancel"],
        &stages,
        active_stage,
    );
    let mut line_act = None;
    let untaxed: Decimal = lines.iter().map(|l| l.subtotal()).sum();
    let tax: Decimal = lines.iter().map(|l| l.tax_amount()).sum();
    let total = untaxed + tax;

    erp_two_pane_form(
        ui,
        tokens,
        true,
        |ui| {
            ui.label(RichText::new(number).strong().size(20.0 * tokens.scale));
            ui.add_space(6.0);
            erp_form_tabs(ui, tokens, &["Order Lines", "Optional Products", "Other Info"], active_tab);
            line_act = erp_editable_line_table(ui, tokens, lines, active_stage == "sale");
            ui.add_space(10.0);
            erp_totals_block(ui, tokens, untaxed, tax, total, margin);
        },
        |ui| {
            let _ = erp_chatter_panel(ui, tokens, chatter, entries);
        },
    );
    (sb, line_act)
}

/// 5-col Product Catalog Grid Kanban.
pub fn draw_product_catalog(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    products: &mut [ProductCardRecord],
) -> Option<String> {
    let mut open_id = None;
    let cols = ((ui.available_width() / (230.0 * tokens.scale)).floor() as usize).clamp(2, 5);
    ScrollArea::vertical().id_salt("prod_cat_scroll").show(ui, |ui| {
        for chunk in products.chunks_mut(cols) {
            ui.columns(cols, |columns| {
                for (i, p) in chunk.iter_mut().enumerate() {
                    let resp = tokens
                        .kanban_card_frame()
                        .show(&mut columns[i], |ui| {
                            ui.horizontal(|ui| {
                                let star = if p.favorite { "★" } else { "☆" };
                                if ui.small_button(star).clicked() {
                                    p.favorite = !p.favorite;
                                }
                                ui.label(RichText::new(&p.name).strong());
                            });
                            ui.label(
                                RichText::new(format_inr(p.sale_price))
                                    .monospace()
                                    .color(tokens.accent_teal),
                            );
                            ui.label(
                                RichText::new(format!("On Hand: {} • {}", p.on_hand, p.kind))
                                    .color(tokens.text_muted)
                                    .size(11.5),
                            );
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        open_id = Some(p.id.clone());
                    }
                }
            });
            ui.add_space(8.0);
        }
    });
    open_id
}

/// Product detail editor card.
pub fn draw_product_detail(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    product: &mut ProductCardRecord,
) {
    tokens.form_sheet_frame().show(ui, |ui| {
        ui.label(RichText::new(&product.name).strong().size(20.0 * tokens.scale));
        ui.add_space(8.0);
        egui::Grid::new("prod_detail_grid").num_columns(2).spacing([20.0, 8.0]).show(ui, |ui| {
            ui.label("Product Type");
            ComboBox::from_id_salt("prod_kind_cb")
                .selected_text(&product.kind)
                .show_ui(ui, |ui| {
                    for k in ["Goods", "Service", "Combo"] {
                        ui.selectable_value(&mut product.kind, k.to_string(), k);
                    }
                });
            ui.end_row();
            ui.label("Invoicing Policy");
            ui.text_edit_singleline(&mut product.invoicing_policy);
            ui.end_row();
            ui.label("HSN / SAC");
            ui.text_edit_singleline(&mut product.hsn_sac);
            ui.end_row();
            ui.label("Sale Price");
            ui.label(RichText::new(format_inr(product.sale_price)).monospace().strong());
            ui.end_row();
            ui.label("Cost Price");
            ui.label(RichText::new(format_inr(product.cost_price)).monospace());
            ui.end_row();
        });
    });
}

/// Graph analysis view with measure dropdown, cumulative toggle & chart canvas.
pub fn draw_graph_analysis(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    title: &str,
    measure: &mut String,
    cumulative: &mut bool,
    chart_mode: &mut usize, // 0=Bar, 1=Line, 2=Pie
    points: &[(&str, f32)],
) {
    ui.horizontal_wrapped(|ui| {
        ComboBox::from_id_salt("graph_measure")
            .selected_text(measure.as_str())
            .show_ui(ui, |ui| {
                for m in ["Total Amount", "Qty Ordered", "Margin"] {
                    ui.selectable_value(measure, m.to_string(), m);
                }
            });
        ui.checkbox(cumulative, "Cumulative");
        for (i, lbl) in ["Bar", "Line", "Pie"].iter().enumerate() {
            if erp_secondary_button(ui, tokens, lbl).clicked() {
                *chart_mode = i;
            }
        }
    });
    ui.add_space(8.0);
    erp_line_area_chart(ui, tokens, title, points, 200.0);
}

/// Full ERP dashboard with monthly area chart, ranked tables & TreeMap.
pub fn draw_erp_dashboard(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    trend: &[(&str, f32)],
    top_products: &[(&str, &str, f32)],
    categories: &[(&str, f32)],
) {
    erp_line_area_chart(ui, tokens, "Monthly Revenue Trend", trend, 160.0);
    ui.add_space(8.0);
    ui.columns(2, |cols| {
        erp_ranked_bar_table(&mut cols[0], tokens, "Top Products", top_products);
        erp_treemap_card(&mut cols[1], tokens, "Top Categories", categories, 120.0);
    });
}
