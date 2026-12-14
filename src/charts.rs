//! Ind AS & TCraft Financial Analytics Charts
//! Procedural `egui::Painter` visualizations + mathematically verified dataset builders.

use crate::accounting::{compute_financials, FinancialSummary};
use crate::bill_allocation::{get_payables_ageing_report, get_receivables_ageing_report};
use crate::gst::{compute_gstr3b, round2};
use crate::models::{Company, VoucherType};
use egui::{Color32, Pos2, Rect, RichText, Stroke, Ui, Vec2};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct ChartBar {
    pub label: String,
    pub value: f64,
    pub color: Color32,
}

#[derive(Debug, Clone)]
pub struct MonthlyPoint {
    pub month: String, // YYYY-MM
    pub sales: f64,
    pub purchases: f64,
    pub receipts: f64,
    pub payments: f64,
}

#[derive(Debug, Clone)]
pub struct GstTaxChartRow {
    pub head: String,
    pub outward: f64,
    pub itc: f64,
    pub net_payable: f64,
}

#[derive(Debug, Clone)]
pub struct AnalyticsDashboardData {
    pub pl_bars: Vec<ChartBar>,
    pub asset_segments: Vec<ChartBar>,
    pub liability_segments: Vec<ChartBar>,
    pub monthly_series: Vec<MonthlyPoint>,
    pub receivables_aging_bars: Vec<ChartBar>,
    pub payables_aging_bars: Vec<ChartBar>,
    pub gst_rows: Vec<GstTaxChartRow>,
    pub stock_bars: Vec<ChartBar>,
    pub ratio_bars: Vec<ChartBar>,
}

pub fn build_analytics_dashboard(
    company: &Company,
    as_of_date: &str,
    gst_period: &str,
    include_post_dated: bool,
) -> AnalyticsDashboardData {
    let fin = compute_financials(company, include_post_dated);
    let pl_bars = compute_pl_chart_bars(&fin);
    let (asset_segments, liability_segments) = compute_bs_chart_segments(&fin);
    let monthly_series = compute_monthly_series(company, include_post_dated);
    let receivables_aging_bars = compute_aging_bars(company, as_of_date, true);
    let payables_aging_bars = compute_aging_bars(company, as_of_date, false);
    let gst_rows = compute_gst_chart_rows(company, gst_period);
    let stock_bars = compute_stock_chart_bars(&fin);
    let ratio_bars = compute_ratio_bars(&fin);

    AnalyticsDashboardData {
        pl_bars,
        asset_segments,
        liability_segments,
        monthly_series,
        receivables_aging_bars,
        payables_aging_bars,
        gst_rows,
        stock_bars,
        ratio_bars,
    }
}

/// Ind AS 1: Statement of Profit & Loss breakdown
pub fn compute_pl_chart_bars(fin: &FinancialSummary) -> Vec<ChartBar> {
    use crate::models::dec_to_f64 as f;
    vec![
        ChartBar { label: "Sales".into(), value: f(fin.sales_total), color: Color32::from_rgb(14, 116, 144) },
        ChartBar { label: "Purchases".into(), value: f(fin.purchase_total), color: Color32::from_rgb(217, 119, 6) },
        ChartBar { label: "Direct Exp".into(), value: f(fin.direct_expense), color: Color32::from_rgb(234, 88, 12) },
        ChartBar { label: "Gross Profit".into(), value: f(fin.gross_profit), color: Color32::from_rgb(22, 163, 74) },
        ChartBar { label: "Indirect Inc".into(), value: f(fin.indirect_income), color: Color32::from_rgb(37, 99, 235) },
        ChartBar { label: "Indirect Exp".into(), value: f(fin.indirect_expense), color: Color32::from_rgb(220, 38, 38) },
        ChartBar { label: "Net Profit".into(), value: f(fin.net_profit), color: Color32::from_rgb(21, 128, 61) },
    ]
}

/// Ind AS 1 / Schedule III: Balance Sheet Asset & Liability composition
/// Conservation: Sum(asset_segments) == fin.total_assets; Sum(liability_segments) == fin.total_liabilities
pub fn compute_bs_chart_segments(fin: &FinancialSummary) -> (Vec<ChartBar>, Vec<ChartBar>) {
    use crate::models::{dec_to_f64 as f, Decimal};
    let other_current_assets = round2((fin.current_assets - fin.cash_and_bank - fin.debtors_total - fin.closing_stock_value).max(Decimal::ZERO));
    let non_current_assets = round2(fin.total_assets - fin.cash_and_bank - fin.debtors_total - fin.closing_stock_value - other_current_assets);

    let mut assets = vec![
        ChartBar { label: "Cash & Bank".into(), value: f(fin.cash_and_bank), color: Color32::from_rgb(30, 64, 175) },
        ChartBar { label: "Sundry Debtors".into(), value: f(fin.debtors_total), color: Color32::from_rgb(14, 116, 144) },
        ChartBar { label: "Closing Stock".into(), value: f(fin.closing_stock_value), color: Color32::from_rgb(217, 119, 6) },
        ChartBar { label: "Other Curr. Assets".into(), value: f(other_current_assets), color: Color32::from_rgb(100, 116, 139) },
        ChartBar { label: "Fixed & Non-Curr.".into(), value: f(non_current_assets), color: Color32::from_rgb(79, 70, 229) },
    ];
    assets.retain(|b| b.value.abs() > 0.005);

    let other_liabilities = round2(fin.total_liabilities - fin.capital_total - fin.total_debt - fin.creditors_total - fin.net_profit);
    let mut liabilities = vec![
        ChartBar { label: "Capital & Reserves".into(), value: f(fin.capital_total), color: Color32::from_rgb(15, 118, 110) },
        ChartBar { label: "Loans / Debt".into(), value: f(fin.total_debt), color: Color32::from_rgb(180, 83, 9) },
        ChartBar { label: "Sundry Creditors".into(), value: f(fin.creditors_total), color: Color32::from_rgb(220, 38, 38) },
        ChartBar { label: "Other Liabilities".into(), value: f(other_liabilities), color: Color32::from_rgb(100, 116, 139) },
        ChartBar { label: "Net Profit".into(), value: f(fin.net_profit), color: Color32::from_rgb(21, 128, 61) },
    ];
    liabilities.retain(|b| b.value.abs() > 0.005);

    (assets, liabilities)
}

/// TCraft Monthly Summary & Ind AS 7 Cash Flow Trend
pub fn compute_monthly_series(company: &Company, include_post_dated: bool) -> Vec<MonthlyPoint> {
    let mut map: BTreeMap<String, MonthlyPoint> = BTreeMap::new();
    for v in &company.vouchers {
        if v.is_optional || v.is_cancelled || (v.is_post_dated && !include_post_dated) {
            continue;
        }
        if !v.voucher_type.affects_accounts() || v.date.len() < 7 {
            continue;
        }
        let month = v.date[..7].to_string();
        let entry = map.entry(month.clone()).or_insert(MonthlyPoint {
            month,
            sales: 0.0,
            purchases: 0.0,
            receipts: 0.0,
            payments: 0.0,
        });
        let gt = crate::models::dec_to_f64(v.grand_total);
        match v.voucher_type {
            VoucherType::Sales => entry.sales = (entry.sales + gt * 1.0).round() / 1.0,
            VoucherType::Purchase => entry.purchases = entry.purchases + gt,
            VoucherType::Receipt => entry.receipts = entry.receipts + gt,
            VoucherType::Payment => entry.payments = entry.payments + gt,
            _ => {}
        }
    }
    for pt in map.values_mut() {
        pt.sales = (pt.sales * 100.0).round() / 100.0;
        pt.purchases = (pt.purchases * 100.0).round() / 100.0;
        pt.receipts = (pt.receipts * 100.0).round() / 100.0;
        pt.payments = (pt.payments * 100.0).round() / 100.0;
    }
    map.into_values().collect()
}

/// Ind AS 109 / TCraft Bills Aging Partition (0-30, 31-60, 61-90, >90 days)
pub fn compute_aging_bars(company: &Company, as_of_date: &str, receivables: bool) -> Vec<ChartBar> {
    use crate::models::{dec_to_f64 as f, Decimal};
    let summaries = if receivables {
        get_receivables_ageing_report(company, as_of_date)
    } else {
        get_payables_ageing_report(company, as_of_date)
    };
    let (mut b0, mut b31, mut b61, mut b90) = (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO, Decimal::ZERO);
    for s in &summaries {
        b0 = round2(b0 + s.bucket_0_to_30);
        b31 = round2(b31 + s.bucket_31_to_60);
        b61 = round2(b61 + s.bucket_61_to_90);
        b90 = round2(b90 + s.bucket_beyond_90);
    }
    vec![
        ChartBar { label: "0-30 Days".into(), value: f(b0), color: Color32::from_rgb(22, 163, 74) },
        ChartBar { label: "31-60 Days".into(), value: f(b31), color: Color32::from_rgb(234, 179, 8) },
        ChartBar { label: "61-90 Days".into(), value: f(b61), color: Color32::from_rgb(234, 88, 12) },
        ChartBar { label: ">90 Days".into(), value: f(b90), color: Color32::from_rgb(220, 38, 38) },
    ]
}

/// GST Compliance Chart: Outward Tax vs Eligible ITC vs Net Cash Payable
pub fn compute_gst_chart_rows(company: &Company, gst_period: &str) -> Vec<GstTaxChartRow> {
    use crate::models::dec_to_f64 as f;
    let g = compute_gstr3b(company, gst_period);
    vec![
        GstTaxChartRow { head: "CGST".into(), outward: f(g.outward_cgst), itc: f(g.itc_cgst), net_payable: f(g.net_payable_cgst) },
        GstTaxChartRow { head: "SGST".into(), outward: f(g.outward_sgst), itc: f(g.itc_sgst), net_payable: f(g.net_payable_sgst) },
        GstTaxChartRow { head: "IGST".into(), outward: f(g.outward_igst), itc: f(g.itc_igst), net_payable: f(g.net_payable_igst) },
        GstTaxChartRow { head: "Cess".into(), outward: f(g.outward_cess), itc: f(g.itc_cess), net_payable: f(g.net_payable_cess) },
    ]
}

/// Ind AS 2: Closing Stock Valuation by Item
pub fn compute_stock_chart_bars(fin: &FinancialSummary) -> Vec<ChartBar> {
    let palette = [
        Color32::from_rgb(14, 116, 144),
        Color32::from_rgb(37, 99, 235),
        Color32::from_rgb(217, 119, 6),
        Color32::from_rgb(22, 163, 74),
        Color32::from_rgb(124, 58, 237),
    ];
    fin.stock_summary
        .iter()
        .enumerate()
        .map(|(i, s)| ChartBar {
            label: s.name.clone(),
            value: crate::models::dec_to_f64(s.closing_value),
            color: palette[i % palette.len()],
        })
        .collect()
}

/// TCraft Key Financial Ratios
pub fn compute_ratio_bars(fin: &FinancialSummary) -> Vec<ChartBar> {
    use crate::models::dec_to_f64 as f;
    let r = crate::accounting::compute_ratio_analysis(fin);
    vec![
        ChartBar { label: "Current Ratio".into(), value: f(r.current_ratio), color: Color32::from_rgb(14, 116, 144) },
        ChartBar { label: "Quick Ratio".into(), value: f(r.quick_ratio), color: Color32::from_rgb(37, 99, 235) },
        ChartBar { label: "Cash Ratio".into(), value: f(r.cash_ratio), color: Color32::from_rgb(59, 130, 246) },
        ChartBar { label: "Debt/Equity".into(), value: f(r.debt_to_equity), color: Color32::from_rgb(217, 119, 6) },
        ChartBar { label: "GP %".into(), value: f(r.gross_profit_pct), color: Color32::from_rgb(22, 163, 74) },
        ChartBar { label: "NP %".into(), value: f(r.net_profit_pct), color: Color32::from_rgb(21, 128, 61) },
        ChartBar { label: "ROCE %".into(), value: f(r.roce_pct), color: Color32::from_rgb(124, 58, 237) },
        ChartBar { label: "Stock Turn".into(), value: f(r.inventory_turnover), color: Color32::from_rgb(180, 83, 9) },
    ]
}

// ---------------------------------------------------------------------------
// Procedural egui Painters
// ---------------------------------------------------------------------------

pub fn draw_bar_chart(ui: &mut Ui, title: &str, bars: &[ChartBar], unit_prefix: &str, height: f32) {
    let pin_id = egui::Id::new(("chart_pin_bar", title));
    let mut pinned_idx: Option<usize> = ui.ctx().data(|d| d.get_temp(pin_id)).flatten();

    egui::Frame::group(ui.style())
        .fill(Color32::WHITE)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let total: f64 = bars.iter().map(|b| b.value.abs()).sum();
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(title).strong().color(Color32::from_rgb(14, 92, 148)));
                if let Some(pi) = pinned_idx.filter(|&i| i < bars.len()) {
                    let b = &bars[pi];
                    let pct = if total > 1e-9 { (b.value.abs() / total) * 100.0 } else { 0.0 };
                    ui.colored_label(
                        b.color,
                        RichText::new(format!("  [Pinned: {} = {}{:.2} ({:.1}%)]", b.label, unit_prefix, b.value, pct))
                            .small()
                            .strong(),
                    );
                }
            });
            ui.add_space(4.0);
            if bars.is_empty() {
                ui.label(RichText::new("No data available for this chart.").small().color(Color32::GRAY));
                return;
            }
            let max_val = bars
                .iter()
                .map(|b| b.value.abs())
                .fold(0.0_f64, f64::max)
                .max(1.0);

            let width = ui.available_width().max(260.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::click());
            let painter = ui.painter_at(rect);

            let chart_top = rect.top() + 18.0;
            let chart_bottom = rect.bottom() - 24.0;
            let chart_h = (chart_bottom - chart_top).max(20.0);

            // Baseline
            painter.line_segment(
                [Pos2::new(rect.left() + 8.0, chart_bottom), Pos2::new(rect.right() - 8.0, chart_bottom)],
                Stroke::new(1.0_f32, Color32::from_rgb(203, 213, 225)),
            );

            let n = bars.len() as f32;
            let slot_w = (rect.width() - 16.0) / n;
            let bar_w = (slot_w * 0.58).clamp(16.0, 56.0);

            let hover_pos = resp.hover_pos();
            let mut hovered_idx: Option<usize> = None;

            for (i, b) in bars.iter().enumerate() {
                let cx = rect.left() + 8.0 + slot_w * (i as f32 + 0.5);
                let frac = (b.value.abs() / max_val) as f32;
                let bh = (frac * chart_h).max(2.0);
                let bar_rect = Rect::from_min_max(
                    Pos2::new(cx - bar_w * 0.5, chart_bottom - bh),
                    Pos2::new(cx + bar_w * 0.5, chart_bottom),
                );
                let col_rect = Rect::from_min_max(
                    Pos2::new(cx - slot_w * 0.5, chart_top),
                    Pos2::new(cx + slot_w * 0.5, chart_bottom),
                );
                let is_hovered = hover_pos.map(|p| col_rect.contains(p)).unwrap_or(false);
                if is_hovered {
                    hovered_idx = Some(i);
                }
                let is_pinned = pinned_idx == Some(i);

                let fill = if is_hovered {
                    Color32::from_rgb(
                        b.color.r().saturating_add(24),
                        b.color.g().saturating_add(24),
                        b.color.b().saturating_add(24),
                    )
                } else {
                    b.color
                };
                painter.rect_filled(bar_rect, 3.0, fill);
                if is_hovered || is_pinned {
                    painter.rect_stroke(
                        bar_rect,
                        3.0,
                        Stroke::new(2.0_f32, Color32::from_rgb(15, 23, 42)),
                    );
                }

                // Value label above bar
                painter.text(
                    Pos2::new(cx, bar_rect.top() - 3.0),
                    egui::Align2::CENTER_BOTTOM,
                    format!("{}{:.0}", unit_prefix, b.value),
                    egui::FontId::proportional(10.0),
                    Color32::from_rgb(30, 41, 59),
                );
                // Category label below baseline
                painter.text(
                    Pos2::new(cx, chart_bottom + 4.0),
                    egui::Align2::CENTER_TOP,
                    &b.label,
                    egui::FontId::proportional(10.0),
                    Color32::from_rgb(71, 85, 105),
                );
            }

            if resp.clicked() {
                if let Some(hi) = hovered_idx {
                    pinned_idx = if pinned_idx == Some(hi) { None } else { Some(hi) };
                    ui.ctx().data_mut(|d| d.insert_temp(pin_id, pinned_idx));
                }
            }

            if let Some(hi) = hovered_idx {
                let b = &bars[hi];
                let pct = if total > 1e-9 { (b.value.abs() / total) * 100.0 } else { 0.0 };
                resp.on_hover_ui_at_pointer(|ui| {
                    ui.label(RichText::new(&b.label).strong().color(b.color));
                    ui.label(format!("Value: {}{:.2}", unit_prefix, b.value));
                    ui.label(format!("Share: {:.1}%", pct));
                    ui.label(RichText::new("Click bar to pin / unpin").small().italics());
                });
            }
        });
}

pub fn draw_stacked_proportion_bar(ui: &mut Ui, title: &str, segments: &[ChartBar]) {
    let pin_id = egui::Id::new(("chart_pin_stack", title));
    let mut pinned_idx: Option<usize> = ui.ctx().data(|d| d.get_temp(pin_id)).flatten();

    egui::Frame::group(ui.style())
        .fill(Color32::WHITE)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let total: f64 = segments.iter().map(|s| s.value.max(0.0)).sum();
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(title).strong().color(Color32::from_rgb(14, 92, 148)));
                if let Some(pi) = pinned_idx.filter(|&i| i < segments.len()) {
                    let seg = &segments[pi];
                    let pct = if total > 0.01 { (seg.value / total) * 100.0 } else { 0.0 };
                    ui.colored_label(
                        seg.color,
                        RichText::new(format!("[{}: ₹ {:.2} ({:.1}%)]", seg.label, seg.value, pct))
                            .small()
                            .strong(),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("Total: ₹ {:.2}", total)).strong());
                });
            });
            ui.add_space(4.0);
            let width = ui.available_width().max(220.0);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 26.0), egui::Sense::click());
            let painter = ui.painter_at(rect);
            let hover_pos = resp.hover_pos();
            let mut hovered_idx: Option<usize> = None;

            if total <= 0.01 {
                painter.rect_filled(rect, 4.0, Color32::from_rgb(226, 232, 240));
            } else {
                let mut x = rect.left();
                for (i, seg) in segments.iter().enumerate() {
                    if seg.value <= 0.0 {
                        continue;
                    }
                    let w = ((seg.value / total) as f32) * rect.width();
                    let r = Rect::from_min_max(Pos2::new(x, rect.top()), Pos2::new((x + w).min(rect.right()), rect.bottom()));
                    let is_hovered = hover_pos.map(|p| r.contains(p)).unwrap_or(false);
                    if is_hovered {
                        hovered_idx = Some(i);
                    }
                    let is_pinned = pinned_idx == Some(i);
                    painter.rect_filled(r, 2.0, seg.color);
                    if is_hovered || is_pinned {
                        painter.rect_stroke(r, 2.0, Stroke::new(2.0_f32, Color32::from_rgb(15, 23, 42)));
                    }
                    x += w;
                }
            }
            if resp.clicked() {
                if let Some(hi) = hovered_idx {
                    pinned_idx = if pinned_idx == Some(hi) { None } else { Some(hi) };
                    ui.ctx().data_mut(|d| d.insert_temp(pin_id, pinned_idx));
                }
            }
            if let Some(hi) = hovered_idx {
                let seg = &segments[hi];
                let pct = if total > 0.01 { (seg.value / total) * 100.0 } else { 0.0 };
                resp.on_hover_ui_at_pointer(|ui| {
                    ui.label(RichText::new(&seg.label).strong().color(seg.color));
                    ui.label(format!("Amount: ₹ {:.2}", seg.value));
                    ui.label(format!("Share: {:.1}%", pct));
                    ui.label(RichText::new("Click segment to pin / unpin").small().italics());
                });
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (i, seg) in segments.iter().enumerate() {
                    let pct = if total > 0.01 { (seg.value / total) * 100.0 } else { 0.0 };
                    let txt = format!("■ {} (₹ {:.0}, {:.1}%)", seg.label, seg.value, pct);
                    let rt = if pinned_idx == Some(i) {
                        RichText::new(txt).color(seg.color).strong().underline()
                    } else {
                        RichText::new(txt).color(seg.color)
                    };
                    if ui.add(egui::Label::new(rt).sense(egui::Sense::click())).clicked() {
                        pinned_idx = if pinned_idx == Some(i) { None } else { Some(i) };
                        ui.ctx().data_mut(|d| d.insert_temp(pin_id, pinned_idx));
                    }
                }
            });
        });
}
