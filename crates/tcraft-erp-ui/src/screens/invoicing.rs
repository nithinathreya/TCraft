use crate::design_tokens::{format_inr, ErpDesignTokens};
use crate::form_chatter::{
    erp_statusbar, erp_totals_block, erp_two_pane_form, StageStep, StatusbarEvent,
};
use crate::views::{erp_line_area_chart, erp_ranked_bar_table, erp_state_pill};
use crate::widgets_advanced::{
    erp_editable_line_table, erp_pdf_preview_pane, erp_pivot_table, EditableDocLine,
    LineTableAction, PdfPreviewState,
};
use egui::{RichText, Ui};
use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct InvoiceRowItem {
    pub id: String,
    pub number: String,
    pub partner: String,
    pub due_label: String,
    pub overdue: bool,
    pub total: Decimal,
    pub state: String,
}

/// Customer Invoices / Vendor Bills List View.
pub fn draw_invoice_list(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    is_vendor: bool,
    rows: &[InvoiceRowItem],
) -> Option<String> {
    let mut open_id = None;
    let party_hdr = if is_vendor { "Vendor" } else { "Customer" };
    egui::Grid::new(if is_vendor { "vendor_bills_grid" } else { "cust_inv_grid" })
        .striped(true)
        .num_columns(5)
        .spacing([18.0, 6.0])
        .show(ui, |ui| {
            for h in ["Number", party_hdr, "Due Date", "Total", "Status"] {
                ui.label(RichText::new(h).strong().color(tokens.text_secondary));
            }
            ui.end_row();
            for r in rows {
                if ui
                    .link(
                        RichText::new(&r.number)
                            .color(if r.state.eq_ignore_ascii_case("draft") {
                                tokens.accent_teal
                            } else {
                                tokens.text_primary
                            })
                            .strong(),
                    )
                    .clicked()
                {
                    open_id = Some(r.id.clone());
                }
                ui.label(&r.partner);
                ui.label(
                    RichText::new(&r.due_label).color(if r.overdue {
                        tokens.danger.fg
                    } else {
                        tokens.text_secondary
                    }),
                );
                ui.label(RichText::new(format_inr(r.total)).monospace());
                erp_state_pill(ui, tokens, &r.state);
                ui.end_row();
            }
        });
    open_id
}

/// Invoice Details Form + Statusbar + Editable Lines + Collapsible Right PDF Previewer.
#[allow(clippy::too_many_arguments)]
pub fn draw_invoice_detail(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    number: &str,
    active_stage: &str,
    lines: &mut [EditableDocLine],
    pdf: &mut PdfPreviewState,
) -> (Option<StatusbarEvent>, Option<LineTableAction>) {
    let stages = vec![
        StageStep { id: "draft".into(), label: "Draft".into(), locked: false, duration_badge: None },
        StageStep { id: "posted".into(), label: "Posted".into(), locked: true, duration_badge: None },
    ];
    let sb = erp_statusbar(
        ui,
        tokens,
        &["Send", "Pay"],
        &["Print", "Credit Note", "Reset to Draft"],
        &stages,
        active_stage,
    );
    let untaxed: Decimal = lines.iter().map(|l| l.subtotal()).sum();
    let tax: Decimal = lines.iter().map(|l| l.tax_amount()).sum();
    let total = untaxed + tax;
    let mut line_act = None;
    let mut expand_pdf = false;
    let pdf_was_expanded = pdf.expanded;

    erp_two_pane_form(
        ui,
        tokens,
        pdf_was_expanded,
        |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(number).strong().size(20.0 * tokens.scale));
                if !pdf_was_expanded && ui.small_button("📄 Show PDF").clicked() {
                    expand_pdf = true;
                }
            });
            line_act = erp_editable_line_table(ui, tokens, lines, active_stage == "posted");
            ui.add_space(10.0);
            erp_totals_block(ui, tokens, untaxed, tax, total, None);
        },
        |ui| {
            erp_pdf_preview_pane(ui, tokens, pdf);
        },
    );
    if expand_pdf {
        pdf.expanded = true;
    }
    (sb, line_act)
}

/// Invoicing Dashboard + Pivot Analysis.
pub fn draw_invoicing_dashboard(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    trend: &[(&str, f32)],
    top_invoices: &[(&str, &str, f32)],
    pivot_cols: &[&str],
    pivot_rows: &[(&str, Vec<Decimal>)],
) {
    erp_line_area_chart(ui, tokens, "Invoiced Revenue Trend", trend, 150.0);
    ui.add_space(8.0);
    erp_ranked_bar_table(ui, tokens, "Top Invoices", top_invoices);
    ui.add_space(8.0);
    erp_pivot_table(ui, tokens, pivot_cols, pivot_rows);
}
