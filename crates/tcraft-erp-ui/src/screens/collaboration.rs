use crate::chrome::{erp_avatar_square, erp_primary_button};
use crate::design_tokens::ErpDesignTokens;
use egui::{Align, Button, Color32, Frame, Layout, Margin, RichText, Rounding, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2};

#[derive(Debug, Clone)]
pub struct TodoBoardItem {
    pub id: String,
    pub title: String,
    pub bucket: String, // "Inbox", "Today", "This Week", "This Month", "Later"
    pub done: bool,
}

#[derive(Debug, Clone)]
pub enum TodoBoardAction {
    QuickAdd(String),
    ToggleDone(String),
}

/// Time-bucket Columnar To-Do Board (`Inbox`, `Today`, `This Week`, `This Month`, `Later`).
pub fn draw_todo_board(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    items: &[TodoBoardItem],
) -> Option<TodoBoardAction> {
    let mut act = None;
    let buckets = ["Inbox", "Today", "This Week", "This Month", "Later"];
    ScrollArea::horizontal().id_salt("todo_board_h").show(ui, |ui| {
        ui.horizontal_top(|ui| {
            for bucket in buckets {
                ui.allocate_ui(Vec2::new(220.0 * tokens.scale, ui.available_height().max(240.0)), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(bucket).strong().size(13.5 * tokens.scale));
                        if ui.small_button("+").on_hover_text("Add To-Do").clicked() {
                            act = Some(TodoBoardAction::QuickAdd(bucket.to_string()));
                        }
                    });
                    ui.add_space(6.0);
                    for item in items.iter().filter(|i| i.bucket == bucket) {
                        tokens.kanban_card_frame().show(ui, |ui| {
                            let mut done = item.done;
                            if ui.checkbox(&mut done, &item.title).changed() {
                                act = Some(TodoBoardAction::ToggleDone(item.id.clone()));
                            }
                        });
                        ui.add_space(4.0);
                    }
                });
                ui.add_space(8.0);
            }
        });
    });
    act
}

#[derive(Debug, Clone)]
pub struct DiscussThread {
    pub id: String,
    pub name: String,
    pub preview: String,
    pub date_label: String,
    pub unread: bool,
    pub is_group: bool,
}

#[derive(Debug, Clone)]
pub struct DiscussMessage {
    pub sender: String,
    pub timestamp: String,
    pub body: String,
    pub is_bot: bool,
}

#[derive(Debug, Default)]
pub struct DiscussState {
    pub active_rail: usize,    // 0 = Chats, 1 = Channels, 2 = Meetings
    pub filter_pill: usize,    // 0 = All, 1 = Unread, 2 = Group
    pub search: String,
    pub active_thread_id: String,
    pub composer_text: String,
}

#[derive(Debug, Clone)]
pub enum DiscussAction {
    SendMessage(String),
    NewChat,
    UtilityClicked(&'static str),
}

/// 3-Column Discuss Layout (`56px` rail + `230px` list + main chat canvas).
pub fn draw_discuss_view(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    state: &mut DiscussState,
    threads: &[DiscussThread],
    messages: &[DiscussMessage],
) -> Option<DiscussAction> {
    let mut act = None;
    let pane_h = ui.available_height().max(320.0);

    ui.horizontal_top(|ui| {
        // 1. Far-left 56px icon rail
        Frame::none()
            .fill(tokens.surface)
            .stroke(Stroke::new(1.0_f32, tokens.border_default))
            .inner_margin(Margin::same(6.0))
            .show(ui, |ui| {
                ui.set_width(56.0 * tokens.scale);
                ui.set_min_height(pane_h);
                ui.vertical_centered(|ui| {
                    for (idx, (icon, tip)) in
                        [("💬", "Chats"), ("#", "Channels"), ("📹", "Meetings")]
                            .iter()
                            .enumerate()
                    {
                        let fill = if state.active_rail == idx {
                            tokens.sidebar_blue_tint
                        } else {
                            Color32::TRANSPARENT
                        };
                        if ui
                            .add(
                                Button::new(RichText::new(*icon).size(18.0))
                                    .fill(fill)
                                    .rounding(Rounding::same(999.0)),
                            )
                            .on_hover_text(*tip)
                            .clicked()
                        {
                            state.active_rail = idx;
                        }
                        ui.add_space(6.0);
                    }
                });
            });

        ui.add_space(8.0);

        // 2. 230px Conversation Sidebar
        Frame::none()
            .fill(tokens.surface)
            .stroke(Stroke::new(1.0_f32, tokens.border_default))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::same(10.0))
            .show(ui, |ui| {
                ui.set_width(230.0 * tokens.scale);
                ui.set_min_height(pane_h);
                if erp_primary_button(ui, tokens, "+ Chat").clicked() {
                    act = Some(DiscussAction::NewChat);
                }
                ui.add_space(6.0);
                Frame::none()
                    .fill(tokens.surface_subtle)
                    .rounding(Rounding::same(999.0))
                    .inner_margin(Margin::symmetric(10.0, 4.0))
                    .show(ui, |ui| {
                        ui.add(
                            TextEdit::singleline(&mut state.search)
                                .hint_text("Search Conversation")
                                .frame(false),
                        );
                    });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    for (i, lbl) in ["All", "Unread", "Group"].iter().enumerate() {
                        let fill = if state.filter_pill == i {
                            tokens.sidebar_blue_tint
                        } else {
                            tokens.surface_subtle
                        };
                        if ui
                            .add(
                                Button::new(RichText::new(*lbl).size(11.5))
                                    .fill(fill)
                                    .rounding(Rounding::same(999.0)),
                            )
                            .clicked()
                        {
                            state.filter_pill = i;
                        }
                    }
                });
                ui.add_space(8.0);
                let q = state.search.trim().to_lowercase();
                ScrollArea::vertical()
                    .id_salt("discuss_threads_scroll")
                    .show(ui, |ui| {
                        for t in threads {
                            if state.filter_pill == 1 && !t.unread {
                                continue;
                            }
                            if state.filter_pill == 2 && !t.is_group {
                                continue;
                            }
                            if !q.is_empty() && !t.name.to_lowercase().contains(&q) {
                                continue;
                            }
                            let active = state.active_thread_id == t.id;
                            let fill = if active {
                                tokens.sidebar_blue_tint
                            } else {
                                Color32::TRANSPARENT
                            };
                            let resp = Frame::none()
                                .fill(fill)
                                .rounding(Rounding::same(6.0))
                                .inner_margin(Margin::same(6.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        erp_avatar_square(ui, &t.name, 30.0 * tokens.scale, true);
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(&t.name).strong().size(12.5));
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(&t.date_label)
                                                                .color(tokens.text_muted)
                                                                .size(10.5),
                                                        );
                                                    },
                                                );
                                            });
                                            ui.label(
                                                RichText::new(&t.preview)
                                                    .color(tokens.text_muted)
                                                    .size(11.5),
                                            );
                                        });
                                    });
                                })
                                .response
                                .interact(Sense::click());
                            if resp.clicked() {
                                state.active_thread_id = t.id.clone();
                            }
                        }
                    });
            });

        ui.add_space(8.0);

        // 3. Main Chat Canvas
        let canvas_w = ui.available_width().max(260.0);
        Frame::none()
            .fill(tokens.surface)
            .stroke(Stroke::new(1.0_f32, tokens.border_default))
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::same(12.0))
            .show(ui, |ui| {
                ui.set_min_size(Vec2::new(canvas_w - 24.0, pane_h));
                ui.horizontal(|ui| {
                    let header_name = if state.active_thread_id.is_empty() {
                        "TCraftBot"
                    } else {
                        &state.active_thread_id
                    };
                    erp_avatar_square(ui, header_name, 26.0 * tokens.scale, true);
                    ui.label(RichText::new(header_name).strong().size(14.5));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        for (icon, key) in [
                            ("🔔", "notifications"),
                            ("🔍", "search"),
                            ("📎", "attachments"),
                            ("📌", "pins"),
                            ("👤+", "invite"),
                        ] {
                            if ui.small_button(icon).on_hover_text(key).clicked() {
                                act = Some(DiscussAction::UtilityClicked(key));
                            }
                        }
                    });
                });
                ui.separator();

                let msg_h = (pane_h - 96.0).max(120.0);
                ScrollArea::vertical()
                    .max_height(msg_h)
                    .id_salt("discuss_msgs_scroll")
                    .show(ui, |ui| {
                        for m in messages {
                            ui.horizontal_top(|ui| {
                                erp_avatar_square(ui, &m.sender, 28.0 * tokens.scale, false);
                                let bubble_bg = if m.is_bot {
                                    tokens.accent_teal_tint
                                } else {
                                    tokens.surface_subtle
                                };
                                Frame::none()
                                    .fill(bubble_bg)
                                    .rounding(Rounding::same(8.0))
                                    .inner_margin(Margin::symmetric(10.0, 6.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(&m.sender).strong().size(12.0));
                                            ui.label(
                                                RichText::new(&m.timestamp)
                                                    .color(tokens.text_muted)
                                                    .size(10.5),
                                            );
                                        });
                                        ui.label(&m.body);
                                    });
                            });
                            ui.add_space(6.0);
                        }
                    });

                Frame::none()
                    .fill(tokens.surface_subtle)
                    .stroke(Stroke::new(1.0_f32, tokens.border_default))
                    .rounding(Rounding::same(999.0))
                    .inner_margin(Margin::symmetric(12.0, 6.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui.small_button("+").on_hover_text("Attach").clicked() {
                                act = Some(DiscussAction::UtilityClicked("attach"));
                            }
                            let resp = ui.add(
                                TextEdit::singleline(&mut state.composer_text)
                                    .hint_text("Message...")
                                    .frame(false)
                                    .desired_width((ui.available_width() - 60.0).max(100.0)),
                            );
                            let enter =
                                resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if (enter || ui.small_button("➤").clicked())
                                && !state.composer_text.trim().is_empty()
                            {
                                act = Some(DiscussAction::SendMessage(
                                    state.composer_text.trim().to_string(),
                                ));
                                state.composer_text.clear();
                            }
                        });
                    });
            });
    });

    act
}
