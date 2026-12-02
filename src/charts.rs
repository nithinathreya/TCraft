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
    vec![
        ChartBar { label: "Sales".into(), value: fin.sales_total, color: Color32::from_rgb(14, 116, 144) },
        ChartBar { label: "Purchases".into(), value: fin.purchase_total, color: Color32::from_rgb(217, 119, 6) },
        ChartBar { label: "Direct Exp".into(), value: fin.direct_expense, color: Color32::from_rgb(234, 88, 12) },
        ChartBar { label: "Gross Profit".into(), value: fin.gross_profit, color: Color32::from_rgb(22, 163, 74) },
        ChartBar { label: "Indirect Inc".into(), value: fin.indirect_income, color: Color32::from_rgb(37, 99, 235) },
        ChartBar { label: "Indirect Exp".into(), value: fin.indirect_expense, color: Color32::from_rgb(220, 38, 38) },
        ChartBar { label: "Net Profit".into(), value: fin.net_profit, color: Color32::from_rgb(21, 128, 61) },
    ]
}

/// Ind AS 1 / Schedule III: Balance Sheet Asset & Liability composition
/// Conservation: Sum(asset_segments) == fin.total_assets; Sum(liability_segments) == fin.total_liabilities
pub fn compute_bs_chart_segments(fin: &FinancialSummary) -> (Vec<ChartBar>, Vec<ChartBar>) {
    let other_current_assets = round2((fin.current_assets - fin.cash_and_bank - fin.debtors_total - fin.closing_stock_value).max(0.0));
    let non_current_assets = round2(fin.total_assets - fin.cash_and_bank - fin.debtors_total - fin.closing_stock_value - other_current_assets);

    let mut assets = vec![
        ChartBar { label: "Cash & Bank".into(), value: fin.cash_and_bank, color: Color32::from_rgb(30, 64, 175) },
        ChartBar { label: "Sundry Debtors".into(), value: fin.debtors_total, color: Color32::from_rgb(14, 116, 144) },
        ChartBar { label: "Closing Stock".into(), value: fin.closing_stock_value, color: Color32::from_rgb(217, 119, 6) },
        ChartBar { label: "Other Curr. Assets".into(), value: other_current_assets, color: Color32::from_rgb(100, 116, 139) },
        ChartBar { label: "Fixed & Non-Curr.".into(), value: non_current_assets, color: Color32::from_rgb(79, 70, 229) },
    ];
    assets.retain(|b| b.value.abs() > 0.005);

    let other_liabilities = round2(fin.total_liabilities - fin.capital_total - fin.total_debt - fin.creditors_total - fin.net_profit);
    let mut liabilities = vec![
        ChartBar { label: "Capital & Reserves".into(), value: fin.capital_total, color: Color32::from_rgb(15, 118, 110) },
        ChartBar { label: "Loans / Debt".into(), value: fin.total_debt, color: Color32::from_rgb(180, 83, 9) },
        ChartBar { label: "Sundry Creditors".into(), value: fin.creditors_total, color: Color32::from_rgb(220, 38, 38) },
        ChartBar { label: "Other Liabilities".into(), value: other_liabilities, color: Color32::from_rgb(100, 116, 139) },
        ChartBar { label: "Net Profit".into(), value: fin.net_profit, color: Color32::from_rgb(21, 128, 61) },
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
        match v.voucher_type {
            VoucherType::Sales => entry.sales = round2(entry.sales + v.grand_total),
            VoucherType::Purchase => entry.purchases = round2(entry.purchases + v.grand_total),
            VoucherType::Receipt => entry.receipts = round2(entry.receipts + v.grand_total),
            VoucherType::Payment => entry.payments = round2(entry.payments + v.grand_total),
            _ => {}
        }
    }
    map.into_values().collect()
}

/// Ind AS 109 / TCraft Bills Aging Partition (0-30, 31-60, 61-90, >90 days)
pub fn compute_aging_bars(company: &Company, as_of_date: &str, receivables: bool) -> Vec<ChartBar> {
    let summaries = if receivables {
        get_receivables_ageing_report(company, as_of_date)
    } else {
        get_payables_ageing_report(company, as_of_date)
    };
    let (mut b0, mut b31, mut b61, mut b90) = (0.0, 0.0, 0.0, 0.0);
    for s in &summaries {
        b0 = round2(b0 + s.bucket_0_to_30);
        b31 = round2(b31 + s.bucket_31_to_60);
        b61 = round2(b61 + s.bucket_61_to_90);
        b90 = round2(b90 + s.bucket_beyond_90);
    }
    vec![
        ChartBar { label: "0-30 Days".into(), value: b0, color: Color32::from_rgb(22, 163, 74) },
        ChartBar { label: "31-60 Days".into(), value: b31, color: Color32::from_rgb(234, 179, 8) },
        ChartBar { label: "61-90 Days".into(), value: b61, color: Color32::from_rgb(234, 88, 12) },
        ChartBar { label: ">90 Days".into(), value: b90, color: Color32::from_rgb(220, 38, 38) },
    ]
}

/// GST Compliance Chart: Outward Tax vs Eligible ITC vs Net Cash Payable
pub fn compute_gst_chart_rows(company: &Company, gst_period: &str) -> Vec<GstTaxChartRow> {
    let g = compute_gstr3b(company, gst_period);
    vec![
        GstTaxChartRow { head: "CGST".into(), outward: g.outward_cgst, itc: g.itc_cgst, net_payable: g.net_payable_cgst },
        GstTaxChartRow { head: "SGST".into(), outward: g.outward_sgst, itc: g.itc_sgst, net_payable: g.net_payable_sgst },
        GstTaxChartRow { head: "IGST".into(), outward: g.outward_igst, itc: g.itc_igst, net_payable: g.net_payable_igst },
        GstTaxChartRow { head: "Cess".into(), outward: g.outward_cess, itc: g.itc_cess, net_payable: g.net_payable_cess },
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
            value: s.closing_value,
            color: palette[i % palette.len()],
        })
        .collect()
}

/// TCraft Key Financial Ratios
pub fn compute_ratio_bars(fin: &FinancialSummary) -> Vec<ChartBar> {
    let current_ratio = if fin.current_liabilities > 0.0 {
        round2(fin.current_assets / fin.current_liabilities)
    } else {
        0.0
    };
    let quick_ratio = if fin.current_liabilities > 0.0 {
        round2((fin.current_assets - fin.closing_stock_value).max(0.0) / fin.current_liabilities)
    } else {
        0.0
    };
    let debt_equity = if fin.capital_total > 0.0 {
        round2(fin.total_debt / fin.capital_total)
    } else {
        0.0
    };
    let gp_pct = if fin.sales_total > 0.0 {
        round2((fin.gross_profit / fin.sales_total) * 100.0)
    } else {
        0.0
    };
    let np_pct = if fin.sales_total > 0.0 {
        round2((fin.net_profit / fin.sales_total) * 100.0)
    } else {
        0.0
    };
    vec![
        ChartBar { label: "Current Ratio".into(), value: current_ratio, color: Color32::from_rgb(14, 116, 144) },
        ChartBar { label: "Quick Ratio".into(), value: quick_ratio, color: Color32::from_rgb(37, 99, 235) },
        ChartBar { label: "Debt/Equity".into(), value: debt_equity, color: Color32::from_rgb(217, 119, 6) },
        ChartBar { label: "GP %".into(), value: gp_pct, color: Color32::from_rgb(22, 163, 74) },
        ChartBar { label: "NP %".into(), value: np_pct, color: Color32::from_rgb(21, 128, 61) },
    ]
}

// ---------------------------------------------------------------------------
// Procedural egui Painters
// ---------------------------------------------------------------------------

pub fn draw_bar_chart(ui: &mut Ui, title: &str, bars: &[ChartBar], unit_prefix: &str, height: f32) {
    egui::Frame::group(ui.style())
        .fill(Color32::WHITE)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(title).strong().color(Color32::from_rgb(14, 92, 148)));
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
            let (rect, _resp) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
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

            for (i, b) in bars.iter().enumerate() {
                let cx = rect.left() + 8.0 + slot_w * (i as f32 + 0.5);
                let frac = (b.value.abs() / max_val) as f32;
                let bh = (frac * chart_h).max(2.0);
                let bar_rect = Rect::from_min_max(
                    Pos2::new(cx - bar_w * 0.5, chart_bottom - bh),
                    Pos2::new(cx + bar_w * 0.5, chart_bottom),
                );
                painter.rect_filled(bar_rect, 3.0, b.color);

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
        });
}

pub fn draw_stacked_proportion_bar(ui: &mut Ui, title: &str, segments: &[ChartBar]) {
    egui::Frame::group(ui.style())
        .fill(Color32::WHITE)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let total: f64 = segments.iter().map(|s| s.value.max(0.0)).sum();
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).strong().color(Color32::from_rgb(14, 92, 148)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("Total: ₹ {:.2}", total)).strong());
                });
            });
            ui.add_space(4.0);
            let width = ui.available_width().max(220.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), egui::Sense::hover());
            let painter = ui.painter_at(rect);
            if total <= 0.01 {
                painter.rect_filled(rect, 4.0, Color32::from_rgb(226, 232, 240));
            } else {
                let mut x = rect.left();
                for seg in segments {
                    if seg.value <= 0.0 {
                        continue;
                    }
                    let w = ((seg.value / total) as f32) * rect.width();
                    let r = Rect::from_min_max(Pos2::new(x, rect.top()), Pos2::new((x + w).min(rect.right()), rect.bottom()));
                    painter.rect_filled(r, 2.0, seg.color);
                    x += w;
                }
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for seg in segments {
                    let pct = if total > 0.01 { (seg.value / total) * 100.0 } else { 0.0 };
                    ui.colored_label(seg.color, format!("■ {} (₹ {:.0}, {:.1}%)", seg.label, seg.value, pct));
                }
            });
        });
}
