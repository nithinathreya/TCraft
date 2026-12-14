use crate::design_tokens::{radius, space, BadgeTone, ErpDesignTokens};
use egui::{
    Align, Align2, Color32, Frame, Layout, Margin, Rect, Response, RichText, Rounding, ScrollArea,
    Sense, Stroke, Ui, Vec2,
};

/// `erp_status_badge`: Pill badge (`padding: [8, 3]`) with semantic bg, fg, and 1px tinted border.
pub fn erp_status_badge(ui: &mut Ui, tokens: &ErpDesignTokens, label: &str, tone: BadgeTone) -> Response {
    let t = tokens.tone(tone);
    Frame::none()
        .fill(t.bg)
        .stroke(Stroke::new(1.0_f32, t.border))
        .rounding(radius::PILL)
        .inner_margin(Margin::symmetric(8.0 * tokens.scale, 3.0 * tokens.scale))
        .show(ui, |ui| {
            ui.label(RichText::new(label).font(tokens.font_caption()).color(t.fg).strong());
        })
        .response
}

/// Primary ERP accent CTA button.
pub fn erp_primary_button(ui: &mut Ui, tokens: &ErpDesignTokens, label: &str) -> Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .font(tokens.font_body())
            .color(Color32::WHITE)
            .strong(),
    )
    .fill(tokens.accent)
    .stroke(Stroke::new(1.0_f32, tokens.accent_hover))
    .rounding(radius::SM)
    .min_size(Vec2::new(0.0, tokens.control_height()));
    ui.add(btn)
}

/// Secondary bordered ERP button.
pub fn erp_secondary_button(ui: &mut Ui, tokens: &ErpDesignTokens, label: &str) -> Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .font(tokens.font_body())
            .color(tokens.text_primary),
    )
    .fill(tokens.surface)
    .stroke(Stroke::new(1.0_f32, tokens.border_default))
    .rounding(radius::SM)
    .min_size(Vec2::new(0.0, tokens.control_height()));
    ui.add(btn)
}

/// `erp_smart_button`: Compact `surface` tile (`height: 36 px`) displaying a bold monospace count
/// above a label (`2 Deliveries`, `1 Invoice`, `4 BOM Lines`).
pub fn erp_smart_button(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    count: &str,
    label: &str,
) -> Response {
    let h = 36.0 * tokens.scale;
    let w = (label.len().max(count.len()) as f32 * 7.2 * tokens.scale + 24.0 * tokens.scale)
        .max(88.0 * tokens.scale);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hovered = resp.hovered();
    let fill = if hovered {
        tokens.accent_tint
    } else {
        tokens.surface
    };
    let border = if resp.has_focus() {
        Stroke::new(2.0_f32, tokens.accent)
    } else if hovered {
        Stroke::new(1.0_f32, tokens.border_strong)
    } else {
        Stroke::new(1.0_f32, tokens.border_default)
    };
    let painter = ui.painter();
    painter.rect(rect, radius::SM, fill, border);
    painter.text(
        rect.center_top() + Vec2::new(0.0, 4.0 * tokens.scale),
        Align2::CENTER_TOP,
        count,
        tokens.font_caption(),
        if hovered { tokens.accent } else { tokens.text_primary },
    );
    painter.text(
        rect.center_bottom() - Vec2::new(0.0, 3.0 * tokens.scale),
        Align2::CENTER_BOTTOM,
        label,
        tokens.font_label(),
        tokens.text_secondary,
    );
    resp
}

/// `erp_action_header`: Sticky `52 px` bar at the top of an ERP screen.
/// Left = Breadcrumb + `ErpTitle` + optional `erp_status_badge`.
/// Right = caller-provided Smart Buttons, secondary actions, and Primary CTA.
pub fn erp_action_header(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    breadcrumb: &str,
    title: &str,
    status: Option<(&str, BadgeTone)>,
    add_right_actions: impl FnOnce(&mut Ui),
) {
    let h = 52.0 * tokens.scale;
    Frame::none()
        .fill(tokens.surface)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .rounding(radius::MD)
        .inner_margin(Margin::symmetric(space::LG * tokens.scale, space::SM * tokens.scale))
        .show(ui, |ui| {
            ui.set_min_height(h - space::LG * tokens.scale);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    if !breadcrumb.is_empty() {
                        ui.label(
                            RichText::new(breadcrumb)
                                .font(tokens.font_caption())
                                .color(tokens.text_muted),
                        );
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(title)
                                .font(tokens.font_title())
                                .color(tokens.text_primary)
                                .strong(),
                        );
                        if let Some((badge_text, tone)) = status {
                            erp_status_badge(ui, tokens, badge_text, tone);
                        }
                    });
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    add_right_actions(ui);
                });
            });
        });
    ui.add_space(space::SM * tokens.scale);
}

/// `erp_pipeline_bar`: Horizontal segmented status bar (`Draft → Sent → Confirmed → Done`).
/// Returns the clicked stage index if the user clicked a stage.
pub fn erp_pipeline_bar(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    stages: &[&str],
    active_idx: usize,
) -> Option<usize> {
    let mut clicked = None;
    Frame::none()
        .fill(tokens.surface)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .rounding(radius::MD)
        .inner_margin(Margin::symmetric(space::SM * tokens.scale, 6.0 * tokens.scale))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0 * tokens.scale;
                for (i, stage) in stages.iter().enumerate() {
                    let is_active = i == active_idx;
                    let is_done = i < active_idx;
                    let (fill, fg, border) = if is_active {
                        (tokens.accent_tint, tokens.accent, tokens.accent)
                    } else if is_done {
                        (tokens.surface_subtle, tokens.text_secondary, tokens.border_subtle)
                    } else {
                        (Color32::TRANSPARENT, tokens.text_muted, tokens.border_subtle)
                    };
                    let text = if is_done {
                        format!("✓ {stage}")
                    } else {
                        (*stage).to_string()
                    };
                    let btn = egui::Button::new(
                        RichText::new(text)
                            .font(tokens.font_label())
                            .color(fg)
                            .strong(),
                    )
                    .fill(fill)
                    .stroke(Stroke::new(if is_active { 1.5_f32 } else { 1.0_f32 }, border))
                    .rounding(radius::PILL)
                    .min_size(Vec2::new(0.0, 26.0 * tokens.scale));
                    if ui.add(btn).clicked() {
                        clicked = Some(i);
                    }
                    if i + 1 < stages.len() {
                        ui.label(
                            RichText::new("›")
                                .font(tokens.font_body())
                                .color(tokens.text_muted),
                        );
                    }
                }
            });
        });
    ui.add_space(space::SM * tokens.scale);
    clicked
}

/// Data model for a single KPI tile in `erp_kpi_strip`.
pub struct ErpKpiCard<'a> {
    pub label: &'a str,
    pub value: &'a str,
    pub delta: Option<(&'a str, BadgeTone)>,
}

/// `erp_kpi_strip`: Responsive row of `r_md` `surface` cards (`16 px` padding).
pub fn erp_kpi_strip(ui: &mut Ui, tokens: &ErpDesignTokens, items: &[ErpKpiCard<'_>]) {
    if items.is_empty() {
        return;
    }
    let gap = space::MD * tokens.scale;
    let total_w = ui.available_width();
    let cols = items.len().max(1) as f32;
    let card_w = ((total_w - gap * (cols - 1.0)) / cols).max(120.0 * tokens.scale);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
        for item in items {
            tokens.card_frame().show(ui, |ui| {
                ui.set_width((card_w - space::XL * tokens.scale).max(96.0));
                ui.label(
                    RichText::new(item.label)
                        .font(tokens.font_label())
                        .color(tokens.text_secondary),
                );
                ui.add_space(space::XS * tokens.scale);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(item.value)
                            .font(tokens.font_kpi())
                            .color(tokens.text_primary)
                            .strong(),
                    );
                    if let Some((delta_text, tone)) = item.delta {
                        erp_status_badge(ui, tokens, delta_text, tone);
                    }
                });
            });
        }
    });
    ui.add_space(space::SM * tokens.scale);
}

/// Column definition for `erp_data_table`.
pub struct ErpColumn<'a> {
    pub title: &'a str,
    pub width: f32,
    pub align_right: bool,
}

/// `erp_data_table`: Sticky `34 px` `surface_subtle` header + virtualized `32 px` rows
/// via `ScrollArea::vertical().show_rows(...)`, with `accent_tint` + 2px left accent bar on selection.
pub fn erp_data_table(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    id_salt: &str,
    columns: &[ErpColumn<'_>],
    row_count: usize,
    selected_row: Option<usize>,
    mut render_row: impl FnMut(&mut Ui, usize, bool),
) {
    let header_h = 34.0 * tokens.scale;
    let row_h = 32.0 * tokens.scale;

    Frame::none()
        .fill(tokens.surface)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .rounding(radius::MD)
        .show(ui, |ui| {
            // Sticky header
            Frame::none()
                .fill(tokens.surface_subtle)
                .inner_margin(Margin::symmetric(space::MD * tokens.scale, 0.0))
                .show(ui, |ui| {
                    ui.set_min_height(header_h);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = space::SM * tokens.scale;
                        for col in columns {
                            let layout = if col.align_right {
                                Layout::right_to_left(Align::Center)
                            } else {
                                Layout::left_to_right(Align::Center)
                            };
                            ui.allocate_ui_with_layout(
                                Vec2::new(col.width * tokens.scale, header_h),
                                layout,
                                |ui| {
                                    ui.label(
                                        RichText::new(col.title)
                                            .font(tokens.font_label())
                                            .color(tokens.text_secondary)
                                            .strong(),
                                    );
                                },
                            );
                        }
                    });
                });

            // Hairline divider
            let (div_rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width(), 1.0),
                Sense::hover(),
            );
            ui.painter().rect_filled(div_rect, Rounding::ZERO, tokens.border_subtle);

            // Virtualized rows
            ScrollArea::vertical()
                .id_salt(id_salt)
                .auto_shrink([false, true])
                .show_rows(ui, row_h, row_count, |ui, row_range| {
                    for idx in row_range {
                        let is_selected = selected_row == Some(idx);
                        let bg = if is_selected {
                            tokens.accent_tint
                        } else if idx % 2 == 1 {
                            tokens.surface_subtle.linear_multiply(0.55)
                        } else {
                            tokens.surface
                        };
                        let resp = Frame::none()
                            .fill(bg)
                            .inner_margin(Margin::symmetric(space::MD * tokens.scale, 0.0))
                            .show(ui, |ui| {
                                ui.set_min_height(row_h);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = space::SM * tokens.scale;
                                    render_row(ui, idx, is_selected);
                                });
                            });
                        if is_selected {
                            let bar = Rect::from_min_size(
                                resp.response.rect.left_top(),
                                Vec2::new(2.0, resp.response.rect.height()),
                            );
                            ui.painter().rect_filled(bar, Rounding::ZERO, tokens.accent);
                        }
                        let row_div = Rect::from_min_size(
                            resp.response.rect.left_bottom() - Vec2::new(0.0, 1.0),
                            Vec2::new(resp.response.rect.width(), 1.0),
                        );
                        ui.painter()
                            .rect_filled(row_div, Rounding::ZERO, tokens.border_subtle);
                    }
                });
        });
}

/// Column header metadata for `erp_kanban_board`.
pub struct ErpKanbanColumn<'a> {
    pub title: &'a str,
    pub count: usize,
    pub total_label: Option<&'a str>,
}

/// `erp_kanban_board`: Horizontal `ScrollArea` of `280 px` `surface_subtle` columns.
pub fn erp_kanban_board(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    id_salt: &str,
    columns: &[ErpKanbanColumn<'_>],
    mut render_column_cards: impl FnMut(&mut Ui, usize),
) {
    let col_w = 280.0 * tokens.scale;
    ScrollArea::horizontal()
        .id_salt(id_salt)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = space::MD * tokens.scale;
                for (i, col) in columns.iter().enumerate() {
                    Frame::none()
                        .fill(tokens.surface_subtle)
                        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
                        .rounding(radius::MD)
                        .inner_margin(Margin::same(space::SM * tokens.scale))
                        .show(ui, |ui| {
                            ui.set_width(col_w);
                            // Sticky-style column header
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(col.title)
                                        .font(tokens.font_section())
                                        .color(tokens.text_primary)
                                        .strong(),
                                );
                                erp_status_badge(
                                    ui,
                                    tokens,
                                    &col.count.to_string(),
                                    BadgeTone::Neutral,
                                );
                                if let Some(total) = col.total_label {
                                    ui.with_layout(
                                        Layout::right_to_left(Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new(total)
                                                    .font(tokens.font_caption())
                                                    .color(tokens.text_secondary),
                                            );
                                        },
                                    );
                                }
                            });
                            ui.add_space(space::SM * tokens.scale);
                            render_column_cards(ui, i);
                        });
                }
            });
        });
}

/// Renders a single `surface` card inside a Kanban column with optional overdue indicator dot.
pub fn erp_kanban_card(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    has_overdue: bool,
    add_contents: impl FnOnce(&mut Ui),
) -> Response {
    let resp = Frame::none()
        .fill(tokens.surface)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .rounding(radius::MD)
        .inner_margin(Margin::same(space::MD * tokens.scale))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if has_overdue {
                ui.horizontal(|ui| {
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter()
                        .circle_filled(dot_rect.center(), 3.5, tokens.danger.fg);
                    ui.label(
                        RichText::new("Overdue activity")
                            .font(tokens.font_caption())
                            .color(tokens.danger.fg),
                    );
                });
                ui.add_space(2.0);
            }
            add_contents(ui);
        })
        .response;
    ui.add_space(space::SM * tokens.scale);
    resp
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatterTab {
    LogAndDiffs,
    Activities,
    Attachments,
}

/// `erp_chatter_drawer`: Collapsible `340 px` right panel with 3 segmented tabs and feed body.
pub fn erp_chatter_drawer(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    active_tab: &mut ChatterTab,
    add_body: impl FnOnce(&mut Ui, ChatterTab),
) {
    let w = 340.0 * tokens.scale;
    Frame::none()
        .fill(tokens.surface_subtle)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .rounding(radius::MD)
        .inner_margin(Margin::same(space::MD * tokens.scale))
        .show(ui, |ui| {
            ui.set_width(w);
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (ChatterTab::LogAndDiffs, "Log & Diffs"),
                    (ChatterTab::Activities, "Activities"),
                    (ChatterTab::Attachments, "Attachments"),
                ] {
                    let selected = *active_tab == tab;
                    let btn = egui::Button::new(
                        RichText::new(label)
                            .font(tokens.font_label())
                            .color(if selected {
                                tokens.accent
                            } else {
                                tokens.text_secondary
                            })
                            .strong(),
                    )
                    .fill(if selected {
                        tokens.surface
                    } else {
                        Color32::TRANSPARENT
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if selected {
                            tokens.border_default
                        } else {
                            Color32::TRANSPARENT
                        },
                    ))
                    .rounding(radius::PILL);
                    if ui.add(btn).clicked() {
                        *active_tab = tab;
                    }
                }
            });
            ui.add_space(space::SM * tokens.scale);
            add_body(ui, *active_tab);
        });
}

/// `erp_view_switcher`: Segmented pill toggle (`Kanban | List | Calendar | Pivot`).
pub fn erp_view_switcher(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    labels: &[&str],
    active: &mut usize,
) -> bool {
    let mut changed = false;
    Frame::none()
        .fill(tokens.surface_subtle)
        .stroke(Stroke::new(1.0_f32, tokens.border_subtle))
        .rounding(radius::PILL)
        .inner_margin(Margin::same(3.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (i, label) in labels.iter().enumerate() {
                    let selected = *active == i;
                    let btn = egui::Button::new(
                        RichText::new(*label)
                            .font(tokens.font_label())
                            .color(if selected {
                                tokens.text_primary
                            } else {
                                tokens.text_secondary
                            })
                            .strong(),
                    )
                    .fill(if selected {
                        tokens.surface
                    } else {
                        Color32::TRANSPARENT
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if selected {
                            tokens.border_default
                        } else {
                            Color32::TRANSPARENT
                        },
                    ))
                    .rounding(radius::PILL)
                    .min_size(Vec2::new(0.0, 24.0 * tokens.scale));
                    if ui.add(btn).clicked() && *active != i {
                        *active = i;
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// `erp_empty_state`: Centered card (`max_w: 420 px`) with icon, heading, 1-line description,
/// and Primary `+ Create` CTA. Returns `true` if the CTA was clicked.
pub fn erp_empty_state(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    icon: &str,
    heading: &str,
    description: &str,
    cta_label: &str,
) -> bool {
    let mut clicked = false;
    ui.vertical_centered(|ui| {
        ui.add_space(space::XL * tokens.scale);
        let max_w = 420.0 * tokens.scale;
        Frame::none()
            .fill(tokens.surface)
            .stroke(Stroke::new(1.0_f32, tokens.border_strong))
            .rounding(radius::MD)
            .inner_margin(Margin::same(space::XL * tokens.scale))
            .show(ui, |ui| {
                ui.set_max_width(max_w);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(icon).size(28.0 * tokens.scale));
                    ui.add_space(space::SM * tokens.scale);
                    ui.label(
                        RichText::new(heading)
                            .font(tokens.font_section())
                            .color(tokens.text_primary)
                            .strong(),
                    );
                    ui.add_space(space::XS * tokens.scale);
                    ui.label(
                        RichText::new(description)
                            .font(tokens.font_body())
                            .color(tokens.text_secondary),
                    );
                    ui.add_space(space::MD * tokens.scale);
                    if erp_primary_button(ui, tokens, cta_label).clicked() {
                        clicked = true;
                    }
                });
            });
        ui.add_space(space::XL * tokens.scale);
    });
    clicked
}

/// `erp_toast`: `Level 2` notification pill (`max_w: 360 px`) with `3px` left semantic bar,
/// concise text, and optional `Undo` button. Returns `true` if `Undo` was clicked.
pub fn erp_toast(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    message: &str,
    tone: BadgeTone,
    undo_label: Option<&str>,
) -> bool {
    let mut undo_clicked = false;
    let t = tokens.tone(tone);
    let max_w = 360.0 * tokens.scale;
    let resp = Frame::none()
        .fill(tokens.surface_elevated)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .rounding(radius::MD)
        .shadow(tokens.popover_shadow())
        .inner_margin(Margin::symmetric(space::MD * tokens.scale, space::SM * tokens.scale))
        .show(ui, |ui| {
            ui.set_max_width(max_w);
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(message)
                        .font(tokens.font_body())
                        .color(tokens.text_primary),
                );
                if let Some(undo) = undo_label {
                    if erp_secondary_button(ui, tokens, undo).clicked() {
                        undo_clicked = true;
                    }
                }
            });
        });
    let bar = Rect::from_min_size(
        resp.response.rect.left_top(),
        Vec2::new(3.0, resp.response.rect.height()),
    );
    ui.painter().rect_filled(bar, Rounding::ZERO, t.fg);
    undo_clicked
}
