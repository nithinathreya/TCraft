use crate::chrome::{erp_avatar_square, erp_priority_stars, erp_status_pill};
use crate::design_tokens::{avatar_color_for_seed, ErpDesignTokens, SemanticTone};
use egui::{
    Align, Color32, Frame, Layout, Margin, Pos2, Rect, RichText, Rounding, ScrollArea, Sense,
    Shape, Stroke, Ui, Vec2,
};

/// 1. Sales/Ops Overview Pastel KPI Strip (`To Confirm` peach, `To Deliver` lavender, `To Invoice` cyan).
pub fn erp_pastel_kpi_strip(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    tiles: &[(u32, &str, SemanticTone)],
) -> Option<usize> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        for (i, (count, label, tone)) in tiles.iter().enumerate() {
            let resp = Frame::none()
                .fill(tone.bg)
                .stroke(Stroke::new(1.0_f32, tone.border))
                .rounding(Rounding::same(6.0))
                .inner_margin(Margin::symmetric(14.0 * tokens.scale, 8.0 * tokens.scale))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(count.to_string())
                                .monospace()
                                .strong()
                                .size(18.0 * tokens.scale)
                                .color(tone.fg),
                        );
                        ui.label(RichText::new(*label).color(tone.fg).strong());
                    });
                })
                .response
                .interact(Sense::click());
            if resp.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

#[derive(Debug, Clone)]
pub struct KanbanCardItem {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub overdue_label: Option<String>,
    pub allocated_hours: Option<String>,
    pub priority: u8,
    pub assignee: String,
    pub status_color: Color32,
}

#[derive(Debug, Clone)]
pub struct KanbanStageColumn {
    pub id: String,
    pub title: String,
    pub collapsed: bool,
    pub progress_ratio: f32,
    pub cards: Vec<KanbanCardItem>,
}

pub enum KanbanAction {
    OpenCard(String),
    QuickAdd(String),
    MoveCard { card_id: String, delta_col: isize },
    PriorityChanged { card_id: String, priority: u8 },
}

/// 2. Columnar Stage Kanban with collapsible vertical strips (`<>`) and `[` `]` keyboard moves.
pub fn erp_stage_kanban(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    columns: &mut [KanbanStageColumn],
    selected_card_id: &mut Option<String>,
) -> Option<KanbanAction> {
    let mut action = None;

    if let Some(sel_id) = selected_card_id.clone() {
        if ui.input(|i| i.key_pressed(egui::Key::OpenBracket)) {
            action = Some(KanbanAction::MoveCard {
                card_id: sel_id,
                delta_col: -1,
            });
        } else if ui.input(|i| i.key_pressed(egui::Key::CloseBracket)) {
            action = Some(KanbanAction::MoveCard {
                card_id: sel_id,
                delta_col: 1,
            });
        }
    }

    ScrollArea::horizontal().id_salt("erp_kanban_h").show(ui, |ui| {
        ui.horizontal_top(|ui| {
            for col in columns.iter_mut() {
                if col.collapsed {
                    Frame::none()
                        .fill(tokens.surface_subtle)
                        .stroke(Stroke::new(1.0_f32, tokens.border_default))
                        .rounding(Rounding::same(4.0))
                        .inner_margin(Margin::same(6.0))
                        .show(ui, |ui| {
                            ui.set_width(36.0 * tokens.scale);
                            ui.vertical_centered(|ui| {
                                if ui.button("<>").on_hover_text("Expand Stage").clicked() {
                                    col.collapsed = false;
                                }
                                ui.label(
                                    RichText::new(col.cards.len().to_string())
                                        .monospace()
                                        .strong(),
                                );
                                ui.label(
                                    RichText::new(&col.title)
                                        .color(tokens.text_muted)
                                        .size(11.0),
                                );
                            });
                        });
                    continue;
                }

                ui.allocate_ui(Vec2::new(280.0 * tokens.scale, ui.available_height()), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&col.title)
                                .strong()
                                .size(14.0 * tokens.scale),
                        );
                        ui.label(
                            RichText::new(col.cards.len().to_string())
                                .monospace()
                                .color(tokens.text_muted),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("+").on_hover_text("Quick Add").clicked() {
                                action = Some(KanbanAction::QuickAdd(col.id.clone()));
                            }
                            if ui
                                .small_button("—")
                                .on_hover_text("Collapse Stage")
                                .clicked()
                            {
                                col.collapsed = true;
                            }
                        });
                    });

                    let (bar_rect, _) = ui
                        .allocate_exact_size(Vec2::new(272.0 * tokens.scale, 4.0), Sense::hover());
                    ui.painter()
                        .rect_filled(bar_rect, Rounding::same(2.0), tokens.border_default);
                    let mut fill_rect = bar_rect;
                    fill_rect.set_width(bar_rect.width() * col.progress_ratio.clamp(0.0, 1.0));
                    ui.painter()
                        .rect_filled(fill_rect, Rounding::same(2.0), tokens.success.fg);

                    ui.add_space(6.0);
                    ScrollArea::vertical()
                        .id_salt(format!("col_{}", col.id))
                        .show(ui, |ui| {
                            for card in &mut col.cards {
                                let is_sel = selected_card_id.as_deref() == Some(card.id.as_str());
                                let mut frame = tokens.kanban_card_frame();
                                if is_sel {
                                    frame = frame.stroke(Stroke::new(2.0_f32, tokens.brand_plum));
                                }
                                let resp = frame
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(&card.title).strong());
                                        ui.label(
                                            RichText::new(&card.subtitle)
                                                .color(tokens.text_secondary)
                                                .size(12.0),
                                        );
                                        ui.horizontal(|ui| {
                                            if let Some(ref overdue) = card.overdue_label {
                                                ui.label(
                                                    RichText::new(overdue)
                                                        .color(tokens.danger.fg)
                                                        .size(11.5),
                                                );
                                            }
                                            if let Some(ref hrs) = card.allocated_hours {
                                                ui.label(
                                                    RichText::new(format!("🕒 {}", hrs))
                                                        .color(tokens.success.fg)
                                                        .size(11.5),
                                                );
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            if erp_priority_stars(ui, tokens, &mut card.priority) {
                                                action = Some(KanbanAction::PriorityChanged {
                                                    card_id: card.id.clone(),
                                                    priority: card.priority,
                                                });
                                            }
                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    erp_avatar_square(
                                                        ui,
                                                        &card.assignee,
                                                        22.0 * tokens.scale,
                                                        false,
                                                    );
                                                    let (dot_r, _) = ui.allocate_exact_size(
                                                        Vec2::splat(10.0),
                                                        Sense::hover(),
                                                    );
                                                    ui.painter().circle_filled(
                                                        dot_r.center(),
                                                        4.0,
                                                        card.status_color,
                                                    );
                                                },
                                            );
                                        });
                                    })
                                    .response
                                    .interact(Sense::click());

                                if resp.clicked() {
                                    *selected_card_id = Some(card.id.clone());
                                }
                                if resp.double_clicked() {
                                    action = Some(KanbanAction::OpenCard(card.id.clone()));
                                }
                                ui.add_space(6.0);
                            }
                        });
                });
                ui.add_space(10.0 * tokens.scale);
            }
        });
    });

    action
}

/// 3. Analytics Line/Area Chart (`#36A2EB`) with horizontal gridlines and data markers.
pub fn erp_line_area_chart(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    title: &str,
    points: &[(&str, f32)],
    height: f32,
) {
    tokens.kanban_card_frame().show(ui, |ui| {
        ui.label(
            RichText::new(title)
                .color(tokens.accent_teal)
                .strong()
                .size(14.0 * tokens.scale),
        );
        ui.add_space(8.0);
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
        let p = ui.painter();

        for step in 0..=4 {
            let y = rect.top() + rect.height() * (step as f32 / 4.0);
            p.line_segment(
                [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                Stroke::new(1.0_f32, tokens.border_default),
            );
        }
        if points.len() < 2 {
            return;
        }
        let max_v = points.iter().map(|(_, v)| *v).fold(1.0_f32, f32::max);
        let coords: Vec<Pos2> = points
            .iter()
            .enumerate()
            .map(|(i, (_, v))| {
                let x = rect.left() + (i as f32 / (points.len() - 1) as f32) * rect.width();
                let y = rect.bottom() - (*v / max_v) * (rect.height() - 16.0) - 8.0;
                Pos2::new(x, y)
            })
            .collect();

        let area_color = Color32::from_rgba_unmultiplied(
            tokens.chart_blue.r(),
            tokens.chart_blue.g(),
            tokens.chart_blue.b(),
            38,
        );
        for w in coords.windows(2) {
            let quad = vec![
                w[0],
                w[1],
                Pos2::new(w[1].x, rect.bottom()),
                Pos2::new(w[0].x, rect.bottom()),
            ];
            p.add(Shape::convex_polygon(quad, area_color, Stroke::NONE));
            p.line_segment([w[0], w[1]], Stroke::new(2.0_f32, tokens.chart_blue));
        }
        for pt in coords {
            p.circle_filled(pt, 3.5, tokens.chart_blue);
            p.circle_stroke(pt, 3.5, Stroke::new(1.0_f32, tokens.surface));
        }
    });
}

/// 4. Dashboard Ranked Table (`Top Products` / `Top Customers`) with inline light-blue bars.
pub fn erp_ranked_bar_table(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    title: &str,
    rows: &[(&str, &str, f32)],
) {
    tokens.kanban_card_frame().show(ui, |ui| {
        ui.label(
            RichText::new(title)
                .color(tokens.accent_teal)
                .strong()
                .size(14.0 * tokens.scale),
        );
        ui.add_space(6.0);
        for &(label, value, ratio) in rows {
            let (rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 24.0 * tokens.scale),
                Sense::hover(),
            );
            let mut bar = rect;
            bar.set_width(rect.width() * ratio.clamp(0.0, 1.0));
            ui.painter()
                .rect_filled(bar, Rounding::same(3.0), tokens.sidebar_blue_tint);
            ui.painter().text(
                Pos2::new(rect.left() + 6.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::proportional(12.5 * tokens.scale),
                tokens.text_primary,
            );
            ui.painter().text(
                Pos2::new(rect.right() - 6.0, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                value,
                egui::FontId::monospace(12.5 * tokens.scale),
                tokens.text_primary,
            );
            ui.add_space(3.0);
        }
    });
}

/// 5. Employee Hierarchy Card (`24px` gray header + overlapping `40px` circular avatar).
pub fn erp_hierarchy_card(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    name: &str,
    job_title: &str,
    online: bool,
) -> bool {
    let w = 180.0 * tokens.scale;
    let h = 112.0 * tokens.scale;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let p = ui.painter();

    p.rect_filled(rect, Rounding::same(6.0), tokens.surface);
    p.rect_stroke(
        rect,
        Rounding::same(6.0),
        Stroke::new(
            if resp.hovered() { 1.5_f32 } else { 1.0_f32 },
            if resp.hovered() {
                tokens.brand_plum
            } else {
                tokens.border_default
            },
        ),
    );

    let header_rect = Rect::from_min_size(rect.min, Vec2::new(w, 24.0 * tokens.scale));
    p.rect_filled(
        header_rect,
        Rounding {
            nw: 6.0,
            ne: 6.0,
            sw: 0.0,
            se: 0.0,
        },
        tokens.surface_subtle,
    );

    let avatar_center = Pos2::new(rect.center().x, rect.top() + 26.0 * tokens.scale);
    let r = 20.0 * tokens.scale;
    p.circle_filled(avatar_center, r, avatar_color_for_seed(name));
    p.circle_stroke(avatar_center, r, Stroke::new(2.0_f32, tokens.surface));
    let initial = name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    p.text(
        avatar_center,
        egui::Align2::CENTER_CENTER,
        initial,
        egui::FontId::proportional(16.0 * tokens.scale),
        Color32::WHITE,
    );

    p.text(
        Pos2::new(rect.center().x, rect.top() + 64.0 * tokens.scale),
        egui::Align2::CENTER_CENTER,
        name,
        egui::FontId::proportional(13.0 * tokens.scale),
        tokens.text_primary,
    );
    p.text(
        Pos2::new(rect.center().x, rect.top() + 84.0 * tokens.scale),
        egui::Align2::CENTER_CENTER,
        job_title,
        egui::FontId::proportional(11.5 * tokens.scale),
        tokens.text_muted,
    );
    let dot_col = if online {
        tokens.success.fg
    } else {
        tokens.text_muted
    };
    p.circle_filled(
        Pos2::new(rect.right() - 12.0, rect.bottom() - 12.0),
        4.0,
        dot_col,
    );
    resp.clicked()
}

/// 6. Status Badge helper mapping common ERP states to exact semantic tones.
pub fn erp_state_pill(ui: &mut Ui, tokens: &ErpDesignTokens, state: &str) {
    let tone = match state.to_lowercase().as_str() {
        "draft" | "quotation" | "to invoice" | "new" => SemanticTone {
            fg: tokens.accent_teal,
            bg: tokens.accent_teal_tint,
            border: tokens.accent_teal,
        },
        "quotation sent" | "sent" | "in queue" | "sending" => SemanticTone {
            fg: tokens.brand_plum,
            bg: tokens.brand_plum_tint,
            border: tokens.brand_plum,
        },
        "sales order" | "confirmed" | "sale" | "done" | "won" | "posted" | "paid" | "delivered" => {
            tokens.success
        }
        "cancelled" | "cancel" | "lost" | "failed" | "overdue" => tokens.danger,
        _ => tokens.neutral_badge,
    };
    erp_status_pill(ui, tokens, state, tone);
}
