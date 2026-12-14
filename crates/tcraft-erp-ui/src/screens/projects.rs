use crate::chrome::erp_primary_button;
use crate::design_tokens::ErpDesignTokens;
use crate::form_chatter::{erp_chatter_panel, erp_two_pane_form, ChatterAction, ChatterEntry, ChatterState};
use crate::views::{erp_stage_kanban, KanbanAction, KanbanStageColumn};
use crate::widgets_advanced::{erp_calendar_view, CalendarEventItem, CalendarViewState};
use egui::{RichText, Sense, Ui};

#[derive(Debug, Clone)]
pub struct ProjectCardItem {
    pub id: String,
    pub name: String,
    pub customer: String,
    pub task_count: usize,
    pub favorite: bool,
}

/// Project Overview Grid Cards with favorite star and clickable `N Tasks` button.
pub fn draw_project_overview(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    projects: &mut [ProjectCardItem],
) -> Option<String> {
    let mut open_id = None;
    let cols = ((ui.available_width() / (260.0 * tokens.scale)).floor() as usize).clamp(2, 4);
    for chunk in projects.chunks_mut(cols) {
        ui.columns(cols, |columns| {
            for (i, p) in chunk.iter_mut().enumerate() {
                let resp = tokens
                    .kanban_card_frame()
                    .show(&mut columns[i], |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .small_button(if p.favorite { "★" } else { "☆" })
                                .clicked()
                            {
                                p.favorite = !p.favorite;
                            }
                            ui.label(RichText::new(&p.name).strong().size(14.5 * tokens.scale));
                        });
                        ui.label(
                            RichText::new(&p.customer)
                                .color(tokens.text_secondary)
                                .size(12.0),
                        );
                        ui.add_space(6.0);
                        if erp_primary_button(ui, tokens, &format!("{} Tasks", p.task_count))
                            .clicked()
                        {
                            open_id = Some(p.id.clone());
                        }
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
    open_id
}

/// Task Board / Support Board Stage Kanban with collapsible strips & `[` `]` moves.
pub fn draw_task_board(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    columns: &mut [KanbanStageColumn],
    selected_task_id: &mut Option<String>,
) -> Option<KanbanAction> {
    erp_stage_kanban(ui, tokens, columns, selected_task_id)
}

/// Task / Support Request Detail Form + Populated Chatter.
#[allow(clippy::too_many_arguments)]
pub fn draw_task_detail(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    title: &mut String,
    description: &mut String,
    stage_label: &str,
    deadline: &mut String,
    chatter: &mut ChatterState,
    entries: &[ChatterEntry],
) -> Option<ChatterAction> {
    let mut act = None;
    erp_two_pane_form(
        ui,
        tokens,
        true,
        |ui| {
            ui.horizontal(|ui| {
                ui.text_edit_singleline(title);
                ui.label(RichText::new(stage_label).color(tokens.brand_plum).strong());
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Deadline:");
                ui.text_edit_singleline(deadline);
            });
            ui.add_space(8.0);
            ui.label(RichText::new("Description").strong());
            ui.add(
                egui::TextEdit::multiline(description)
                    .desired_rows(5)
                    .desired_width(f32::INFINITY),
            );
        },
        |ui| {
            act = erp_chatter_panel(ui, tokens, chatter, entries);
        },
    );
    act
}

/// Task Calendar view with shaded weekends and right mini-sidebar stage filters.
pub fn draw_task_calendar(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    state: &mut CalendarViewState,
    events: &[CalendarEventItem],
) -> Option<String> {
    erp_calendar_view(ui, tokens, state, events)
}
