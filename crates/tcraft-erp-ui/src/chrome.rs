use crate::design_tokens::{avatar_color_for_seed, ErpDesignTokens, SemanticTone};
use egui::{
    Align, Button, Color32, FontId, Frame, Layout, Margin, Response, RichText, Rounding, Sense,
    Stroke, TextEdit, Ui, Vec2,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErpViewMode {
    List,
    Kanban,
    Calendar,
    Pivot,
    Graph,
    Activity,
    Hierarchy,
}

impl ErpViewMode {
    pub fn short_icon(self) -> &'static str {
        match self {
            Self::List => "☰",
            Self::Kanban => "▦",
            Self::Calendar => "📅",
            Self::Pivot => "⊞",
            Self::Graph => "📈",
            Self::Activity => "🕒",
            Self::Hierarchy => "⑂",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::List => "List View",
            Self::Kanban => "Kanban View",
            Self::Calendar => "Calendar View",
            Self::Pivot => "Pivot Table",
            Self::Graph => "Graph Analysis",
            Self::Activity => "Activity Matrix",
            Self::Hierarchy => "Org Hierarchy",
        }
    }
}

#[derive(Debug, Clone)]
pub struct FilterChip {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct SmartButtonSpec {
    pub id: String,
    pub icon: String,
    pub label: String,
    pub value: String,
}

pub struct TopNavbarConfig<'a> {
    pub module_title: &'a str,
    pub sub_menus: &'a [&'a str],
    pub active_sub_menu: usize,
    /// Optional compact dropdown groups: `(group_label, &[(item_label, sub_menu_idx)])`.
    /// When non-empty, these replace the flat `sub_menus` row in the navbar.
    pub sub_menu_groups: &'a [(&'a str, &'a [(&'a str, usize)])],
    pub discuss_unread: u32,
    pub activities_due: u32,
    pub company_name: &'a str,
    pub companies: &'a [(&'a str, &'a str)],
    pub active_company_id: &'a str,
    pub user_initial: &'a str,
}

pub struct TopNavbarAction {
    pub open_app_switcher: bool,
    pub selected_sub_menu: Option<usize>,
    pub open_discuss: bool,
    pub open_activities: bool,
    pub selected_company_id: Option<String>,
}

/// Solid Plum (`#714B67`) 44px Top ERP Module Bar.
pub fn erp_top_navbar(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    cfg: &TopNavbarConfig<'_>,
) -> TopNavbarAction {
    let mut action = TopNavbarAction {
        open_app_switcher: false,
        selected_sub_menu: None,
        open_discuss: false,
        open_activities: false,
        selected_company_id: None,
    };
    let h = 44.0 * tokens.scale;

    Frame::none()
        .fill(tokens.brand_plum)
        .inner_margin(Margin::symmetric(12.0 * tokens.scale, 6.0 * tokens.scale))
        .show(ui, |ui| {
            ui.set_min_height(h - 12.0 * tokens.scale);
            ui.horizontal(|ui| {
                if ui
                    .add(
                        Button::new(
                            RichText::new("☷")
                                .color(Color32::WHITE)
                                .size(16.0 * tokens.scale),
                        )
                        .fill(Color32::TRANSPARENT)
                        .frame(false),
                    )
                    .on_hover_text("ERP App Switcher (Alt+G)")
                    .clicked()
                {
                    action.open_app_switcher = true;
                }

                ui.label(
                    RichText::new(cfg.module_title)
                        .color(Color32::WHITE)
                        .strong()
                        .size(15.5 * tokens.scale),
                );
                ui.add_space(12.0 * tokens.scale);

                if !cfg.sub_menu_groups.is_empty() {
                    for (group_label, items) in cfg.sub_menu_groups {
                        let group_active = items.iter().any(|(_, idx)| *idx == cfg.active_sub_menu);
                        let color = if group_active {
                            Color32::WHITE
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 210)
                        };
                        let mut text = RichText::new(format!("{} ▾", group_label))
                            .color(color)
                            .size(13.0 * tokens.scale);
                        if group_active {
                            text = text.strong().underline();
                        }
                        ui.scope(|ui| {
                            let saved_visuals = ui.visuals().clone();
                            let visuals = ui.visuals_mut();
                            visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
                            visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                            visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, color);
                            visuals.widgets.hovered.weak_bg_fill =
                                Color32::from_rgba_unmultiplied(255, 255, 255, 36);
                            visuals.widgets.hovered.fg_stroke =
                                Stroke::new(1.0_f32, Color32::WHITE);
                            visuals.widgets.open.weak_bg_fill =
                                Color32::from_rgba_unmultiplied(255, 255, 255, 48);
                            visuals.widgets.open.fg_stroke =
                                Stroke::new(1.0_f32, Color32::WHITE);
                            ui.menu_button(text, |ui| {
                                *ui.visuals_mut() = saved_visuals.clone();
                                ui.set_min_width(185.0 * tokens.scale);
                                for (item_label, item_idx) in *items {
                                    let is_active = *item_idx == cfg.active_sub_menu;
                                    let lbl = if is_active {
                                        RichText::new(*item_label).color(tokens.text_primary).strong()
                                    } else {
                                        RichText::new(*item_label).color(tokens.text_primary)
                                    };
                                    if ui.selectable_label(is_active, lbl).clicked() {
                                        action.selected_sub_menu = Some(*item_idx);
                                        ui.close_menu();
                                    }
                                }
                            });
                        });
                        ui.add_space(4.0 * tokens.scale);
                    }
                } else {
                    for (idx, label) in cfg.sub_menus.iter().enumerate() {
                        let is_active = idx == cfg.active_sub_menu;
                        let color = if is_active {
                            Color32::WHITE
                        } else {
                            Color32::from_rgba_unmultiplied(255, 255, 255, 200)
                        };
                        let mut text = RichText::new(*label).color(color).size(13.0 * tokens.scale);
                        if is_active {
                            text = text.strong().underline();
                        }
                        if ui
                            .add(Button::new(text).fill(Color32::TRANSPARENT).frame(false))
                            .clicked()
                        {
                            action.selected_sub_menu = Some(idx);
                        }
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    erp_avatar_square(ui, cfg.user_initial, 26.0 * tokens.scale, true);
                    ui.add_space(8.0 * tokens.scale);
                    if cfg.companies.is_empty() {
                        ui.label(
                            RichText::new(cfg.company_name)
                                .color(Color32::WHITE)
                                .size(13.0 * tokens.scale),
                        );
                    } else {
                        let btn_text = RichText::new(format!("{} ▾", cfg.company_name))
                            .color(Color32::WHITE)
                            .size(13.0 * tokens.scale);
                        ui.scope(|ui| {
                            let saved_visuals = ui.visuals().clone();
                            let visuals = ui.visuals_mut();
                            visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
                            visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                            visuals.widgets.inactive.fg_stroke =
                                Stroke::new(1.0_f32, Color32::WHITE);
                            visuals.widgets.hovered.weak_bg_fill =
                                Color32::from_rgba_unmultiplied(255, 255, 255, 36);
                            visuals.widgets.hovered.fg_stroke =
                                Stroke::new(1.0_f32, Color32::WHITE);
                            visuals.widgets.open.weak_bg_fill =
                                Color32::from_rgba_unmultiplied(255, 255, 255, 48);
                            visuals.widgets.open.fg_stroke =
                                Stroke::new(1.0_f32, Color32::WHITE);
                            let resp = ui.menu_button(btn_text, |ui| {
                                *ui.visuals_mut() = saved_visuals.clone();
                                ui.set_min_width(180.0 * tokens.scale);
                                for (cid, cname) in cfg.companies {
                                    let is_active = *cid == cfg.active_company_id;
                                    let label = if is_active {
                                        RichText::new(*cname).color(tokens.text_primary).strong()
                                    } else {
                                        RichText::new(*cname).color(tokens.text_primary)
                                    };
                                    if ui.selectable_label(is_active, label).clicked() {
                                        action.selected_company_id = Some((*cid).to_string());
                                        ui.close_menu();
                                    }
                                }
                            });
                            resp.response.on_hover_text("Switch Company (F3)");
                        });
                    }
                    ui.add_space(10.0 * tokens.scale);

                    if navbar_badge_button(ui, tokens, "🕒", cfg.activities_due, "Activity Inbox") {
                        action.open_activities = true;
                    }
                    if navbar_badge_button(ui, tokens, "💬", cfg.discuss_unread, "Toggle Chatter (Ctrl+Shift+C)") {
                        action.open_discuss = true;
                    }
                });
            });
        });

    action
}

fn navbar_badge_button(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    icon: &str,
    count: u32,
    tip: &str,
) -> bool {
    ui.horizontal(|ui| {
        let btn = ui
            .add(
                Button::new(
                    RichText::new(icon)
                        .color(Color32::WHITE)
                        .size(14.0 * tokens.scale),
                )
                .fill(Color32::TRANSPARENT)
                .frame(false),
            )
            .on_hover_text(tip);
        if count > 0 {
            Frame::none()
                .fill(Color32::from_rgb(40, 167, 69))
                .rounding(Rounding::same(999.0))
                .inner_margin(Margin::symmetric(5.0, 1.0))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(count.to_string())
                            .color(Color32::WHITE)
                            .strong()
                            .size(10.5 * tokens.scale),
                    );
                });
        }
        btn.clicked()
    })
    .inner
}

pub struct ControlPanelState<'a> {
    pub is_form_view: bool,
    pub parent_crumb: Option<&'a str>,
    pub title: &'a str,
    pub secondary_action_label: Option<&'a str>,
    pub search_query: &'a mut String,
    pub filter_chips: &'a mut Vec<FilterChip>,
    pub smart_buttons: &'a [SmartButtonSpec],
    pub page_label: &'a str,
    pub available_views: &'a [ErpViewMode],
    pub active_view: &'a mut ErpViewMode,
}

pub struct ControlPanelAction {
    pub new_clicked: bool,
    pub secondary_clicked: bool,
    pub parent_crumb_clicked: bool,
    pub smart_button_clicked: Option<String>,
    pub prev_page: bool,
    pub next_page: bool,
    pub chip_removed: Option<String>,
}

/// 52px White Control Panel with auto-adaptive `New` button,
/// centered Search + Filter Chips (or Form Smart Buttons), Pagination, and View Switcher.
pub fn erp_control_panel(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    state: &mut ControlPanelState<'_>,
) -> ControlPanelAction {
    let mut out = ControlPanelAction {
        new_clicked: false,
        secondary_clicked: false,
        parent_crumb_clicked: false,
        smart_button_clicked: None,
        prev_page: false,
        next_page: false,
        chip_removed: None,
    };

    Frame::none()
        .fill(tokens.surface)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .inner_margin(Margin::symmetric(14.0 * tokens.scale, 8.0 * tokens.scale))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let new_resp = if state.is_form_view {
                    ui.add(
                        Button::new(RichText::new("New").color(tokens.brand_plum).strong())
                            .fill(tokens.surface)
                            .stroke(Stroke::new(1.0_f32, tokens.border_default))
                            .rounding(Rounding::same(4.0)),
                    )
                } else {
                    erp_primary_button(ui, tokens, "New")
                };
                if new_resp.clicked() {
                    out.new_clicked = true;
                }

                if let Some(sec_label) = state.secondary_action_label {
                    if erp_secondary_button(ui, tokens, sec_label).clicked() {
                        out.secondary_clicked = true;
                    }
                }

                ui.add_space(6.0 * tokens.scale);
                ui.vertical(|ui| {
                    if let Some(parent) = state.parent_crumb {
                        if ui
                            .add(
                                Button::new(
                                    RichText::new(parent)
                                        .color(tokens.text_muted)
                                        .size(11.5 * tokens.scale),
                                )
                                .fill(Color32::TRANSPARENT)
                                .frame(false),
                            )
                            .clicked()
                        {
                            out.parent_crumb_clicked = true;
                        }
                    }
                    ui.label(
                        RichText::new(state.title)
                            .color(tokens.text_primary)
                            .strong()
                            .size(15.0 * tokens.scale),
                    );
                });

                ui.add_space(16.0 * tokens.scale);

                if state.is_form_view && !state.smart_buttons.is_empty() {
                    Frame::none()
                        .fill(tokens.surface)
                        .stroke(Stroke::new(1.0_f32, tokens.border_default))
                        .rounding(Rounding::same(4.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                for (i, sb) in state.smart_buttons.iter().enumerate() {
                                    if i > 0 {
                                        ui.separator();
                                    }
                                    if erp_smart_button_tile(ui, tokens, sb).clicked() {
                                        out.smart_button_clicked = Some(sb.id.clone());
                                    }
                                }
                            });
                        });
                } else {
                    out.chip_removed = erp_search_bar_with_chips(
                        ui,
                        tokens,
                        state.search_query,
                        state.filter_chips,
                    );
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !state.available_views.is_empty() {
                        Frame::none()
                            .stroke(Stroke::new(1.0_f32, tokens.border_default))
                            .rounding(Rounding::same(4.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 0.0;
                                    for &mode in state.available_views {
                                        let active = *state.active_view == mode;
                                        let fill = if active {
                                            tokens.surface_subtle
                                        } else {
                                            tokens.surface
                                        };
                                        let stroke = if active {
                                            Stroke::new(1.0_f32, tokens.border_strong)
                                        } else {
                                            Stroke::NONE
                                        };
                                        if ui
                                            .add(
                                                Button::new(RichText::new(mode.short_icon()))
                                                    .fill(fill)
                                                    .stroke(stroke)
                                                    .rounding(Rounding::same(3.0)),
                                            )
                                            .on_hover_text(mode.tooltip())
                                            .clicked()
                                        {
                                            *state.active_view = mode;
                                        }
                                    }
                                });
                            });
                    }

                    ui.add_space(8.0 * tokens.scale);
                    if erp_secondary_button(ui, tokens, ">").clicked() {
                        out.next_page = true;
                    }
                    if erp_secondary_button(ui, tokens, "<").clicked() {
                        out.prev_page = true;
                    }
                    ui.label(
                        RichText::new(state.page_label)
                            .monospace()
                            .color(tokens.text_secondary)
                            .size(12.0 * tokens.scale),
                    );
                });
            });
        });

    out
}

/// Centered Pill Search Bar with inline dismissible plum Filter Chips.
/// Returns the `key` of any removed chip.
pub fn erp_search_bar_with_chips(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    query: &mut String,
    chips: &mut Vec<FilterChip>,
) -> Option<String> {
    let mut remove_idx = None;
    Frame::none()
        .fill(tokens.surface)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .rounding(Rounding::same(999.0))
        .inner_margin(Margin::symmetric(10.0 * tokens.scale, 3.0 * tokens.scale))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("🔍").color(tokens.text_muted));
                for (i, chip) in chips.iter().enumerate() {
                    Frame::none()
                        .fill(tokens.brand_plum_tint)
                        .rounding(Rounding::same(999.0))
                        .inner_margin(Margin::symmetric(6.0, 2.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                ui.label(RichText::new("⏷").color(tokens.brand_plum).size(11.0));
                                ui.label(
                                    RichText::new(&chip.label)
                                        .color(tokens.text_primary)
                                        .strong()
                                        .size(11.5 * tokens.scale),
                                );
                                if ui
                                    .add(
                                        Button::new(
                                            RichText::new("×").color(tokens.text_muted).size(12.0),
                                        )
                                        .fill(Color32::TRANSPARENT)
                                        .frame(false),
                                    )
                                    .clicked()
                                {
                                    remove_idx = Some(i);
                                }
                            });
                        });
                }
                ui.add(
                    TextEdit::singleline(query)
                        .hint_text("Search...")
                        .frame(false)
                        .desired_width(180.0 * tokens.scale),
                );
            });
        });
    remove_idx.map(|idx| chips.remove(idx).key)
}

/// Smart Button tile: Plum icon left, muted label above, bold monospace value below.
pub fn erp_smart_button_tile(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    spec: &SmartButtonSpec,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(112.0 * tokens.scale, 36.0 * tokens.scale),
        Sense::click(),
    );
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, Rounding::same(3.0), tokens.surface_subtle);
    }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(4.0)));
    child.horizontal(|ui| {
        ui.label(
            RichText::new(&spec.icon)
                .color(tokens.brand_plum)
                .size(16.0 * tokens.scale),
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(
                RichText::new(&spec.label)
                    .color(tokens.text_muted)
                    .size(10.5 * tokens.scale),
            );
            ui.label(
                RichText::new(&spec.value)
                    .monospace()
                    .strong()
                    .color(tokens.text_primary)
                    .size(12.5 * tokens.scale),
            );
        });
    });
    resp
}

pub fn erp_primary_button(ui: &mut Ui, tokens: &ErpDesignTokens, label: &str) -> Response {
    ui.add(
        Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(tokens.brand_plum)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(4.0)),
    )
}

pub fn erp_secondary_button(ui: &mut Ui, tokens: &ErpDesignTokens, label: &str) -> Response {
    ui.add(
        Button::new(RichText::new(label).color(tokens.text_primary))
            .fill(tokens.surface_subtle)
            .stroke(Stroke::new(1.0_f32, tokens.border_default))
            .rounding(Rounding::same(4.0)),
    )
}

pub fn erp_status_pill(ui: &mut Ui, tokens: &ErpDesignTokens, label: &str, tone: SemanticTone) {
    Frame::none()
        .fill(tone.bg)
        .stroke(Stroke::new(1.0_f32, tone.border))
        .rounding(Rounding::same(999.0))
        .inner_margin(Margin::symmetric(8.0 * tokens.scale, 2.0 * tokens.scale))
        .show(ui, |ui| {
            ui.label(
                RichText::new(label)
                    .color(tone.fg)
                    .strong()
                    .size(11.5 * tokens.scale),
            );
        });
}

/// Square colored initial avatar with optional green online status dot.
pub fn erp_avatar_square(ui: &mut Ui, seed: &str, size: f32, show_online_dot: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let bg = avatar_color_for_seed(seed);
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(4.0), bg);
    let initial = seed
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        initial,
        FontId::proportional(size * 0.52),
        Color32::WHITE,
    );
    if show_online_dot {
        let dot_pos = egui::pos2(rect.right() - 2.0, rect.bottom() - 2.0);
        p.circle_filled(dot_pos, 4.0, Color32::from_rgb(40, 167, 69));
        p.circle_stroke(dot_pos, 4.0, Stroke::new(1.5_f32, Color32::WHITE));
    }
}

/// Clickable 3-star priority widget used on CRM Lead & Project Task Kanban cards.
pub fn erp_priority_stars(ui: &mut Ui, tokens: &ErpDesignTokens, priority: &mut u8) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for star in 1..=3 {
            let filled = *priority >= star;
            let glyph = if filled { "★" } else { "☆" };
            let color = if filled {
                tokens.warning.fg
            } else {
                tokens.text_muted
            };
            if ui
                .add(
                    Button::new(RichText::new(glyph).color(color))
                        .fill(Color32::TRANSPARENT)
                        .frame(false),
                )
                .clicked()
            {
                *priority = if *priority == star { star - 1 } else { star };
                changed = true;
            }
        }
    });
    changed
}
