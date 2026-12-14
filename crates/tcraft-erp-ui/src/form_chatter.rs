use crate::chrome::{erp_avatar_square, erp_primary_button, erp_secondary_button};
use crate::design_tokens::{format_inr, ErpDesignTokens};
use egui::{
    Align, Button, Frame, Layout, Margin, Pos2, RichText, Rounding, ScrollArea, Sense, Shape,
    Stroke, TextEdit, Ui, Vec2,
};
use rust_decimal::Decimal;

#[derive(Debug, Clone)]
pub struct StageStep {
    pub id: String,
    pub label: String,
    pub locked: bool,
    pub duration_badge: Option<String>,
}

pub enum StatusbarEvent {
    Action(String),
    StageClicked(String),
}

/// Document Statusbar: Left Primary Plum + Secondary Gray Actions; Right Clickable Chevron Pipeline.
pub fn erp_statusbar(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    primary_actions: &[&str],
    secondary_actions: &[&str],
    stages: &[StageStep],
    active_stage_id: &str,
) -> Option<StatusbarEvent> {
    let mut event = None;
    Frame::none()
        .fill(tokens.surface)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .inner_margin(Margin::symmetric(14.0 * tokens.scale, 6.0 * tokens.scale))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for &lbl in primary_actions {
                    if erp_primary_button(ui, tokens, lbl).clicked() {
                        event = Some(StatusbarEvent::Action(lbl.to_string()));
                    }
                }
                for &lbl in secondary_actions {
                    if erp_secondary_button(ui, tokens, lbl).clicked() {
                        event = Some(StatusbarEvent::Action(lbl.to_string()));
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for stage in stages.iter().rev() {
                        let is_active = stage.id == active_stage_id;
                        if paint_stage_chevron(ui, tokens, stage, is_active) {
                            event = Some(StatusbarEvent::StageClicked(stage.id.clone()));
                        }
                    }
                });
            });
        });
    event
}

fn paint_stage_chevron(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    stage: &StageStep,
    active: bool,
) -> bool {
    let label = match (&stage.locked, &stage.duration_badge) {
        (true, _) => format!("{} 🔒", stage.label),
        (false, Some(dur)) => format!("{} {}", stage.label, dur),
        _ => stage.label.clone(),
    };
    let width = (label.len() as f32 * 7.5 + 26.0) * tokens.scale;
    let height = 28.0 * tokens.scale;
    let sense = if stage.locked {
        Sense::hover()
    } else {
        Sense::click()
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), sense);

    let tip = 8.0 * tokens.scale;
    let pts = vec![
        Pos2::new(rect.left(), rect.top()),
        Pos2::new(rect.right() - tip, rect.top()),
        Pos2::new(rect.right(), rect.center().y),
        Pos2::new(rect.right() - tip, rect.bottom()),
        Pos2::new(rect.left(), rect.bottom()),
        Pos2::new(rect.left() + tip, rect.center().y),
    ];
    let fill = if active {
        tokens.brand_plum_tint
    } else if resp.hovered() && !stage.locked {
        tokens.surface_subtle
    } else {
        tokens.surface
    };
    let border = if active {
        tokens.brand_plum
    } else {
        tokens.border_default
    };
    ui.painter()
        .add(Shape::convex_polygon(pts, fill, Stroke::new(1.0_f32, border)));

    let text_color = if active {
        tokens.brand_plum
    } else {
        tokens.text_muted
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(12.0 * tokens.scale),
        text_color,
    );
    !stage.locked && resp.clicked()
}

/// Seamless connected horizontal Form Sheet tabs (`Order Lines`, `Other Info`, `Notes`).
pub fn erp_form_tabs(ui: &mut Ui, tokens: &ErpDesignTokens, tabs: &[&str], active: &mut usize) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (idx, &title) in tabs.iter().enumerate() {
            let is_active = *active == idx;
            let fill = if is_active {
                tokens.surface
            } else {
                tokens.surface_subtle
            };
            let text_col = if is_active {
                tokens.text_primary
            } else {
                tokens.text_muted
            };
            let mut rt = RichText::new(title)
                .color(text_col)
                .size(13.0 * tokens.scale);
            if is_active {
                rt = rt.strong();
            }
            if ui
                .add(
                    Button::new(rt)
                        .fill(fill)
                        .stroke(Stroke::new(1.0_f32, tokens.border_default))
                        .rounding(Rounding {
                            nw: 4.0,
                            ne: 4.0,
                            sw: 0.0,
                            se: 0.0,
                        }),
                )
                .clicked()
            {
                *active = idx;
            }
        }
    });
    ui.separator();
}

/// Two-pane split: `~65%` White Form Sheet left + `~35%` Chatter / PDF Previewer right.
pub fn erp_two_pane_form(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    show_right_pane: bool,
    left_sheet: impl FnOnce(&mut Ui),
    right_pane: impl FnOnce(&mut Ui),
) {
    let total_w = ui.available_width().max(1.0);
    let gap = 12.0 * tokens.scale;
    let show_split = show_right_pane && total_w > 900.0;
    let left_w = if show_split {
        (total_w * 0.63).max(400.0)
    } else {
        total_w
    };
    let right_w = if show_split {
        (total_w - left_w - gap).max(200.0)
    } else {
        0.0
    };
    let pane_h = ui.available_height().max(180.0);

    if !show_split {
        ScrollArea::vertical()
            .id_salt("erp_form_scroll")
            .show(ui, |ui| {
                tokens.form_sheet_frame().show(ui, left_sheet);
            });
        return;
    }

    let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, pane_h), Sense::hover());
    let left_rect = egui::Rect::from_min_size(outer_rect.min, Vec2::new(left_w, pane_h));
    let right_rect = egui::Rect::from_min_size(
        Pos2::new(outer_rect.min.x + left_w + gap, outer_rect.min.y),
        Vec2::new(right_w, pane_h),
    );

    let mut left_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::top_down(Align::LEFT)),
    );
    ScrollArea::vertical()
        .id_salt("erp_form_scroll")
        .show(&mut left_ui, |ui| {
            tokens.form_sheet_frame().show(ui, left_sheet);
        });

    let mut right_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::top_down(Align::LEFT)),
    );
    right_pane(&mut right_ui);
}

#[derive(Debug, Clone)]
pub struct ChatterEntry {
    pub author: String,
    pub date_group: String,
    pub relative_time: String,
    pub body: String,
    pub field_diffs: Vec<(String, String, String)>,
}

#[derive(Debug, Default)]
pub struct ChatterState {
    pub composer_open: bool,
    pub is_internal_note: bool,
    pub draft_text: String,
    pub attachments_count: usize,
    pub followers_count: usize,
}

pub enum ChatterAction {
    PostMessage { is_internal_note: bool, body: String },
    OpenActivityScheduler,
}

/// Right-side Chatter Panel with Plum `Send message`, gray `Log note`/`Activity`,
/// date dividers, square avatars, and teal `Old → New` field-change tracking diffs.
pub fn erp_chatter_panel(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    state: &mut ChatterState,
    entries: &[ChatterEntry],
) -> Option<ChatterAction> {
    let mut action = None;

    Frame::none()
        .fill(tokens.canvas)
        .inner_margin(Margin::same(8.0 * tokens.scale))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if erp_primary_button(ui, tokens, "Send message").clicked() {
                    state.composer_open = true;
                    state.is_internal_note = false;
                }
                if erp_secondary_button(ui, tokens, "Log note").clicked() {
                    state.composer_open = true;
                    state.is_internal_note = true;
                }
                if erp_secondary_button(ui, tokens, "Activity").clicked() {
                    action = Some(ChatterAction::OpenActivityScheduler);
                }

                ui.add_space(6.0 * tokens.scale);
                ui.label(
                    RichText::new(format!("📎 {}", state.attachments_count))
                        .color(tokens.text_muted)
                        .size(12.0 * tokens.scale),
                );
                ui.label(
                    RichText::new(format!("👤 {}", state.followers_count))
                        .color(tokens.text_muted)
                        .size(12.0 * tokens.scale),
                );
            });

            if state.composer_open {
                ui.add_space(6.0);
                Frame::none()
                    .fill(if state.is_internal_note {
                        tokens.warning.bg
                    } else {
                        tokens.surface
                    })
                    .stroke(Stroke::new(1.0_f32, tokens.border_default))
                    .rounding(Rounding::same(4.0))
                    .inner_margin(Margin::same(8.0))
                    .show(ui, |ui| {
                        ui.add(
                            TextEdit::multiline(&mut state.draft_text)
                                .hint_text(if state.is_internal_note {
                                    "Log an internal note..."
                                } else {
                                    "Send a message to followers..."
                                })
                                .desired_rows(3)
                                .desired_width(f32::INFINITY),
                        );
                        ui.horizontal(|ui| {
                            if erp_primary_button(ui, tokens, "Post").clicked()
                                && !state.draft_text.trim().is_empty()
                            {
                                action = Some(ChatterAction::PostMessage {
                                    is_internal_note: state.is_internal_note,
                                    body: state.draft_text.trim().to_string(),
                                });
                                state.draft_text.clear();
                                state.composer_open = false;
                            }
                            if erp_secondary_button(ui, tokens, "Cancel").clicked() {
                                state.composer_open = false;
                            }
                        });
                    });
            }

            ui.add_space(10.0);
            if entries.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(32.0);
                    ui.label(RichText::new("💬").size(28.0).color(tokens.text_muted));
                    ui.label(RichText::new("No messages yet").color(tokens.text_muted));
                });
            } else {
                ScrollArea::vertical()
                    .id_salt("erp_chatter_scroll")
                    .show(ui, |ui| {
                        let mut last_date = "";
                        for entry in entries {
                            if entry.date_group != last_date {
                                last_date = &entry.date_group;
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&entry.date_group)
                                            .color(tokens.text_muted)
                                            .strong()
                                            .size(11.0 * tokens.scale),
                                    );
                                    ui.separator();
                                });
                            }
                            ui.horizontal_top(|ui| {
                                erp_avatar_square(ui, &entry.author, 28.0 * tokens.scale, false);
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(&entry.author).strong());
                                        ui.label(
                                            RichText::new(&entry.relative_time)
                                                .color(tokens.text_muted)
                                                .size(11.5 * tokens.scale),
                                        );
                                    });
                                    if !entry.body.is_empty() {
                                        ui.label(&entry.body);
                                    }
                                    for (field, old_v, new_v) in &entry.field_diffs {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(
                                                RichText::new(format!("• {}:", field))
                                                    .color(tokens.text_secondary),
                                            );
                                            ui.label(
                                                RichText::new(old_v).color(tokens.text_muted),
                                            );
                                            ui.label(RichText::new("→").color(tokens.text_muted));
                                            ui.label(
                                                RichText::new(new_v)
                                                    .color(tokens.accent_teal)
                                                    .strong(),
                                            );
                                        });
                                    }
                                });
                            });
                            ui.add_space(8.0);
                        }
                    });
            }
        });

    action
}

/// Right-aligned tabular monospace Totals summary block for Sales/Purchase/Invoice Form Sheets.
pub fn erp_totals_block(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    untaxed: Decimal,
    gst_tax: Decimal,
    total: Decimal,
    margin_opt: Option<Decimal>,
) {
    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
        egui::Grid::new("erp_totals_grid")
            .num_columns(2)
            .spacing([24.0, 4.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Untaxed Amount:").color(tokens.text_secondary));
                ui.label(RichText::new(format_inr(untaxed)).monospace());
                ui.end_row();

                ui.label(RichText::new("GST / Taxes:").color(tokens.text_secondary));
                ui.label(RichText::new(format_inr(gst_tax)).monospace());
                ui.end_row();

                ui.label(RichText::new("Total:").strong().size(15.0 * tokens.scale));
                ui.label(
                    RichText::new(format_inr(total))
                        .monospace()
                        .strong()
                        .size(15.0 * tokens.scale),
                );
                ui.end_row();

                if let Some(margin) = margin_opt {
                    ui.label(RichText::new("Margin:").color(tokens.text_muted));
                    ui.label(
                        RichText::new(format_inr(margin))
                            .monospace()
                            .color(tokens.text_muted),
                    );
                    ui.end_row();
                }
            });
    });
}
