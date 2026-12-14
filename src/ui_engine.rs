use crate::theme_engine::ThemeConfig;
use egui::{Align2, Color32, Context, RichText, Stroke, Ui, Vec2};

/// Resolved color & sizing tokens derived from `ThemeConfig` for consistent UI rendering.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct UiPalette {
    pub panel: Color32,
    pub card: Color32,
    pub primary: Color32,
    pub accent: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub font_scale: f32,
    pub content_scale: f32,
    pub body_font_size: f32,
    pub heading_font_size: f32,
    pub card_margin: f32,
    pub grid_spacing: [f32; 2],
    pub input_height: f32,
    pub input_width: f32,
    pub button_height: f32,
}

impl UiPalette {
    /// Scales a base textbox width proportionally with the active UI/Font size.
    #[allow(dead_code)]
    pub fn text_width(&self, base_px: f32) -> f32 {
        let scale = self.content_scale.max(self.font_scale).clamp(0.85, 1.50);
        (base_px * scale).round()
    }

    pub fn from_theme(cfg: &ThemeConfig, ctx_text: Color32) -> Self {
        let fscale = cfg.font_scale.clamp(0.75, 1.60);
        let cscale = cfg.content_scale.clamp(0.75, 1.50);
        let body_px = 13.5 * fscale;
        let min_ctrl_h = body_px + 10.0;
        Self {
            panel: cfg.panel_c32(),
            card: cfg.card_c32(),
            primary: cfg.primary_c32(),
            accent: cfg.accent_c32(),
            border: cfg.border_c32(),
            text: ctx_text,
            muted: cfg.muted_text_c32(),
            success: Color32::from_rgb(21, 128, 61),
            danger: Color32::from_rgb(220, 38, 38),
            warning: Color32::from_rgb(180, 83, 9),
            font_scale: fscale,
            content_scale: cscale,
            body_font_size: body_px,
            heading_font_size: 19.0 * fscale,
            card_margin: (12.0 * cscale).clamp(6.0, 22.0),
            grid_spacing: [(12.0 * cscale).clamp(6.0, 20.0), (6.0 * cscale).clamp(3.0, 12.0)],
            input_height: (cfg.input_height * cscale).max(min_ctrl_h).clamp(22.0, 58.0),
            input_width: (cfg.input_width * cscale).clamp(120.0, 540.0),
            button_height: (cfg.button_height * cscale).max(min_ctrl_h).clamp(22.0, 58.0),
        }
    }
}

/// Renders a standardized bordered section card with consistent inner margin and header.
#[allow(dead_code)]
pub fn section_card<R>(
    ui: &mut Ui,
    palette: &UiPalette,
    title: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    egui::Frame::group(ui.style())
        .fill(palette.card)
        .stroke(Stroke::new(1.0_f32, palette.border))
        .inner_margin(palette.card_margin)
        .show(ui, |ui| {
            if !title.is_empty() {
                ui.label(RichText::new(title).strong().color(palette.primary));
                ui.separator();
            }
            add_contents(ui)
        })
        .inner
}

/// Renders a screen-safe modal window with a bounded scrollable body so it never overflows the viewport.
pub fn scrollable_modal(
    ctx: &Context,
    title: &str,
    open: &mut bool,
    anchor: Align2,
    offset: [f32; 2],
    width: f32,
    max_body_height: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let screen = ctx.screen_rect();
    let screen_w = screen.width().max(640.0);
    let screen_h = screen.height().max(480.0);
    let safe_w = width.min((screen_w - 48.0).max(320.0));
    let safe_h = max_body_height.min((screen_h - 140.0).max(220.0));
    egui::Window::new(title)
        .open(open)
        .collapsible(false)
        .resizable(false)
        .fixed_size(Vec2::new(safe_w, safe_h))
        .anchor(anchor, offset)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .max_height(safe_h - 16.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    add_contents(ui);
                });
        });
}

/// Renders a single-line TextEdit with uniform content-aware sizing and placeholder hint.
pub fn sized_textbox(
    ui: &mut Ui,
    text: &mut String,
    palette: &UiPalette,
    base_width: f32,
    hint: &str,
) -> egui::Response {
    let w = palette.text_width(base_width);
    ui.add(
        egui::TextEdit::singleline(text)
            .desired_width(w)
            .min_size(Vec2::new(w, palette.input_height))
            .hint_text(hint),
    )
}

/// Renders a single-line TextEdit with uniform sizing and optional automatic focus request.
pub fn focused_textbox(
    ui: &mut Ui,
    text: &mut String,
    width: f32,
    hint: &str,
    focus_pending: &mut bool,
) -> egui::Response {
    let resp = ui.add(
        egui::TextEdit::singleline(text)
            .desired_width(width)
            .hint_text(hint),
    );
    if *focus_pending {
        resp.request_focus();
        *focus_pending = false;
    }
    resp
}

/// Renders a standardized primary CTA button.
#[allow(dead_code)]
pub fn primary_button(ui: &mut Ui, palette: &UiPalette, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
            .fill(palette.primary)
            .min_size(Vec2::new(0.0, palette.button_height)),
    )
}

/// Renders a standardized 2-column form grid.
#[allow(dead_code)]
pub fn form_grid<R>(id: &str, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Grid::new(id)
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, add_contents)
        .inner
}

/// Renders an `egui::DragValue` bound to a `Decimal` value with optional range and suffix.
pub fn drag_decimal(
    ui: &mut Ui,
    val: &mut crate::models::Decimal,
    speed: f64,
    range: std::ops::RangeInclusive<f64>,
    suffix: &str,
) -> egui::Response {
    let mut f = crate::models::dec_to_f64(*val);
    let mut dv = egui::DragValue::new(&mut f).speed(speed).range(range);
    if !suffix.is_empty() {
        dv = dv.suffix(suffix);
    }
    let resp = ui.add(dv);
    if resp.changed() {
        *val = crate::models::dec(f);
    }
    resp
}

/// Semantic tone for status badges, KPI cards, and toast banners.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiTone {
    Neutral,
    Primary,
    Success,
    Warning,
    Danger,
}

impl UiTone {
    pub fn color(&self, p: &UiPalette) -> Color32 {
        match self {
            Self::Neutral => p.muted,
            Self::Primary => p.primary,
            Self::Success => p.success,
            Self::Warning => p.warning,
            Self::Danger => p.danger,
        }
    }
}

/// Pill badge with high-contrast text and subtle tinted fill (never color-only).
#[allow(dead_code)]
pub fn status_badge(ui: &mut Ui, palette: &UiPalette, label: &str, tone: UiTone) {
    let fg = tone.color(palette);
    let bg = Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 28);
    egui::Frame::none()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(fg.r(), fg.g(), fg.b(), 90)))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(8.0, 2.0))
        .show(ui, |ui| {
            ui.label(RichText::new(label).small().strong().color(fg));
        });
}

/// Uniform top-of-screen KPI summary card.
#[allow(dead_code)]
pub fn kpi_card(
    ui: &mut Ui,
    palette: &UiPalette,
    title: &str,
    value: &str,
    delta_opt: Option<&str>,
    tone: UiTone,
) {
    let accent = tone.color(palette);
    egui::Frame::group(ui.style())
        .fill(palette.card)
        .stroke(Stroke::new(1.0_f32, palette.border))
        .inner_margin(palette.card_margin)
        .show(ui, |ui| {
            ui.set_min_width(160.0);
            ui.label(RichText::new(title).small().color(palette.muted));
            ui.label(RichText::new(value).size(palette.heading_font_size).strong().color(accent));
            if let Some(delta) = delta_opt {
                ui.label(RichText::new(delta).small().color(palette.muted));
            }
        });
}

/// Standardized zero-data empty state card with primary `+ Create` CTA.
#[allow(dead_code)]
pub fn empty_state_card(
    ui: &mut Ui,
    palette: &UiPalette,
    title: &str,
    subtitle: &str,
    cta_label: &str,
) -> bool {
    let mut clicked = false;
    egui::Frame::group(ui.style())
        .fill(palette.card)
        .stroke(Stroke::new(1.0_f32, palette.border))
        .inner_margin(palette.card_margin * 1.5)
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(title).size(palette.heading_font_size * 0.9).strong().color(palette.text));
                ui.add_space(4.0);
                ui.label(RichText::new(subtitle).color(palette.muted));
                if !cta_label.is_empty() {
                    ui.add_space(8.0);
                    if primary_button(ui, palette, cta_label).clicked() {
                        clicked = true;
                    }
                }
            });
        });
    clicked
}

/// Modal confirmation dialog with explicit destructive styling and `Esc` cancel.
#[allow(dead_code)]
pub fn confirm_dialog(
    ctx: &Context,
    palette: &UiPalette,
    title: &str,
    message: &str,
    confirm_label: &str,
    destructive: bool,
    open: &mut bool,
) -> Option<bool> {
    if !*open {
        return None;
    }
    let mut decision = None;
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return Some(false);
    }
    egui::Window::new(title)
        .open(open)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .fixed_size(Vec2::new(400.0, 150.0))
        .show(ctx, |ui| {
            ui.label(RichText::new(message).color(palette.text));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                let btn_fill = if destructive { palette.danger } else { palette.primary };
                if ui
                    .add(
                        egui::Button::new(RichText::new(confirm_label).strong().color(Color32::WHITE))
                            .fill(btn_fill)
                            .min_size(Vec2::new(100.0, palette.button_height)),
                    )
                    .clicked()
                {
                    decision = Some(true);
                }
                if ui
                    .add(egui::Button::new("Cancel").min_size(Vec2::new(80.0, palette.button_height)))
                    .clicked()
                {
                    decision = Some(false);
                }
            });
        });
    if decision.is_some() {
        *open = false;
    }
    decision
}

/// Auto-positioned bottom-right non-blocking toast notification banner.
#[allow(dead_code)]
pub fn toast_banner(ctx: &Context, palette: &UiPalette, message: &str, tone: UiTone) {
    if message.trim().is_empty() {
        return;
    }
    let fg = tone.color(palette);
    egui::Area::new(egui::Id::new("tcraft_toast_banner"))
        .anchor(Align2::RIGHT_BOTTOM, [-16.0, -34.0])
        .show(ctx, |ui| {
            egui::Frame::group(ui.style())
                .fill(palette.card)
                .stroke(Stroke::new(1.5_f32, fg))
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.label(RichText::new(message).strong().color(fg));
                });
        });
}

/// Column definition for `data_table`.
#[allow(dead_code)]
pub struct TableColumn<'a> {
    pub header: &'a str,
    pub numeric: bool,
    pub width: f32,
}

/// Virtualized, sortable/filterable data table with keyboard Up/Down/Enter selection and sticky footer.
#[allow(dead_code)]
pub fn data_table(
    ui: &mut Ui,
    palette: &UiPalette,
    id: &str,
    columns: &[TableColumn<'_>],
    rows: &[Vec<String>],
    selected_idx: &mut Option<usize>,
    footer_opt: Option<&[String]>,
) -> Option<usize> {
    let mut activated = None;
    let total = rows.len();
    if total > 0 {
        if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            let next = selected_idx.map(|idx| (idx + 1).min(total - 1)).unwrap_or(0);
            *selected_idx = Some(next);
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            let prev = selected_idx.map(|idx| idx.saturating_sub(1)).unwrap_or(0);
            *selected_idx = Some(prev);
        }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some(idx) = *selected_idx {
                if idx < total {
                    activated = Some(idx);
                }
            }
        }
    }

    // Sticky header
    egui::Frame::none()
        .fill(palette.panel)
        .stroke(Stroke::new(1.0_f32, palette.border))
        .inner_margin(egui::Margin::symmetric(6.0, 4.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for col in columns {
                    let lbl = RichText::new(col.header).strong().color(palette.primary);
                    if col.numeric {
                        ui.allocate_ui_with_layout(
                            Vec2::new(col.width, palette.input_height),
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                ui.label(lbl);
                            },
                        );
                    } else {
                        ui.add_sized([col.width, palette.input_height], egui::Label::new(lbl));
                    }
                }
            });
        });

    let row_h = (palette.body_font_size + 10.0).max(24.0);
    egui::ScrollArea::vertical()
        .id_salt(id)
        .max_height(340.0)
        .show_rows(ui, row_h, total, |ui, range| {
            for idx in range {
                let row = &rows[idx];
                let is_sel = *selected_idx == Some(idx);
                let fill = if is_sel {
                    Color32::from_rgba_unmultiplied(palette.primary.r(), palette.primary.g(), palette.primary.b(), 36)
                } else if idx % 2 == 1 {
                    palette.panel
                } else {
                    palette.card
                };
                let resp = egui::Frame::none()
                    .fill(fill)
                    .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (c_idx, col) in columns.iter().enumerate() {
                                let text = row.get(c_idx).map(|s| s.as_str()).unwrap_or("");
                                if col.numeric {
                                    ui.allocate_ui_with_layout(
                                        Vec2::new(col.width, row_h - 4.0),
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(RichText::new(text).monospace().color(palette.text));
                                        },
                                    );
                                } else {
                                    ui.add_sized(
                                        [col.width, row_h - 4.0],
                                        egui::Label::new(RichText::new(text).color(palette.text)),
                                    );
                                }
                            }
                        });
                    })
                    .response;
                if resp.interact(egui::Sense::click()).clicked() {
                    *selected_idx = Some(idx);
                    activated = Some(idx);
                }
            }
        });

    if let Some(footer) = footer_opt {
        egui::Frame::none()
            .fill(palette.panel)
            .stroke(Stroke::new(1.0_f32, palette.border))
            .inner_margin(egui::Margin::symmetric(6.0, 4.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (c_idx, col) in columns.iter().enumerate() {
                        let text = footer.get(c_idx).map(|s| s.as_str()).unwrap_or("");
                        if col.numeric {
                            ui.allocate_ui_with_layout(
                                Vec2::new(col.width, palette.input_height),
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(RichText::new(text).monospace().strong().color(palette.primary));
                                },
                            );
                        } else {
                            ui.add_sized(
                                [col.width, palette.input_height],
                                egui::Label::new(RichText::new(text).strong().color(palette.primary)),
                            );
                        }
                    }
                });
            });
    }
    activated
}

/// Kanban column & card representation for `kanban_board`.
#[allow(dead_code)]
pub struct KanbanCard<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub subtitle: &'a str,
    pub value_label: &'a str,
    pub badge: Option<(&'a str, UiTone)>,
}

#[allow(dead_code)]
pub struct KanbanColumn<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub total_label: &'a str,
    pub cards: Vec<KanbanCard<'a>>,
}

/// Horizontal scrollable Kanban board with column totals, quick `+ Add`, and stage transitions (`[` / `]`).
#[allow(dead_code)]
pub enum KanbanAction {
    AddToColumn(String),
    SelectCard(String),
    MoveCard { card_id: String, delta_col: i32 },
}

#[allow(dead_code)]
pub fn kanban_board(
    ui: &mut Ui,
    palette: &UiPalette,
    id: &str,
    columns: &[KanbanColumn<'_>],
) -> Option<KanbanAction> {
    let mut action = None;
    egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
        ui.horizontal_top(|ui| {
            for (col_idx, col) in columns.iter().enumerate() {
                egui::Frame::group(ui.style())
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0_f32, palette.border))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.set_width(250.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{} ({})", col.title, col.cards.len())).strong().color(palette.primary));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("+ Add").clicked() {
                                    action = Some(KanbanAction::AddToColumn(col.id.to_string()));
                                }
                            });
                        });
                        if !col.total_label.is_empty() {
                            ui.label(RichText::new(col.total_label).small().monospace().color(palette.muted));
                        }
                        ui.separator();
                        for card in &col.cards {
                            egui::Frame::group(ui.style())
                                .fill(palette.card)
                                .stroke(Stroke::new(1.0_f32, palette.border))
                                .inner_margin(8.0)
                                .show(ui, |ui| {
                                    if ui.add(egui::Label::new(RichText::new(card.title).strong().color(palette.text)).sense(egui::Sense::click())).clicked() {
                                        action = Some(KanbanAction::SelectCard(card.id.to_string()));
                                    }
                                    if !card.subtitle.is_empty() {
                                        ui.label(RichText::new(card.subtitle).small().color(palette.muted));
                                    }
                                    ui.horizontal(|ui| {
                                        if !card.value_label.is_empty() {
                                            ui.label(RichText::new(card.value_label).small().monospace().strong());
                                        }
                                        if let Some((b_lbl, b_tone)) = card.badge {
                                            status_badge(ui, palette, b_lbl, b_tone);
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        if col_idx > 0 && ui.small_button("◀").clicked() {
                                            action = Some(KanbanAction::MoveCard { card_id: card.id.to_string(), delta_col: -1 });
                                        }
                                        if col_idx + 1 < columns.len() && ui.small_button("▶").clicked() {
                                            action = Some(KanbanAction::MoveCard { card_id: card.id.to_string(), delta_col: 1 });
                                        }
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    });
                ui.add_space(6.0);
            }
        });
    });
    action
}

/// Collapsible right-hand Chatter & Activity drawer (`Ctrl+Shift+C`).
#[allow(dead_code)]
pub fn chatter_drawer(
    ctx: &Context,
    palette: &UiPalette,
    open: &mut bool,
    entity_type: &str,
    entity_id: &str,
    messages: &[tcraft_core::ChatterMessage],
    activities: &[tcraft_core::ScheduledActivity],
    note_draft: &mut String,
    activity_summary: &mut String,
) -> (Option<String>, Option<String>, Option<String>) {
    let mut post_note = None;
    let mut schedule_summary = None;
    let mut mark_done_id = None;
    if !*open {
        return (None, None, None);
    }
    egui::SidePanel::right("tcraft_chatter_drawer")
        .resizable(true)
        .default_width(320.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Chatter · {} ({})", entity_type, entity_id)).strong().color(palette.primary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").clicked() {
                        *open = false;
                    }
                });
            });
            ui.separator();
            ui.label(RichText::new("Log Internal Note").small().strong());
            ui.add(egui::TextEdit::multiline(note_draft).desired_rows(2).desired_width(f32::INFINITY).hint_text("Write an internal note..."));
            if primary_button(ui, palette, "Post Note").clicked() && !note_draft.trim().is_empty() {
                post_note = Some(note_draft.trim().to_string());
                note_draft.clear();
            }
            ui.separator();
            ui.label(RichText::new("Schedule Activity").small().strong());
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(activity_summary).desired_width(180.0).hint_text("Call / Follow-up..."));
                if ui.button("+ Schedule").clicked() && !activity_summary.trim().is_empty() {
                    schedule_summary = Some(activity_summary.trim().to_string());
                    activity_summary.clear();
                }
            });
            for act in activities.iter().filter(|a| a.entity_type == entity_type && a.entity_id == entity_id) {
                ui.horizontal(|ui| {
                    status_badge(ui, palette, act.state.label(), match act.state {
                        tcraft_core::ActivityState::Overdue => UiTone::Danger,
                        tcraft_core::ActivityState::Today => UiTone::Warning,
                        tcraft_core::ActivityState::Done => UiTone::Success,
                        _ => UiTone::Primary,
                    });
                    ui.label(&act.summary);
                    if act.state != tcraft_core::ActivityState::Done && ui.small_button("Done").clicked() {
                        mark_done_id = Some(act.id.clone());
                    }
                });
            }
            ui.separator();
            ui.label(RichText::new("Timeline").small().strong());
            egui::ScrollArea::vertical().show(ui, |ui| {
                for msg in messages.iter().filter(|m| m.entity_type == entity_type && m.entity_id == entity_id).rev() {
                    egui::Frame::group(ui.style()).fill(palette.panel).inner_margin(6.0).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&msg.author).small().strong());
                            ui.label(RichText::new(msg.kind.label()).small().color(palette.muted));
                        });
                        ui.label(&msg.body);
                    });
                }
            });
        });
    (post_note, schedule_summary, mark_done_id)
}
