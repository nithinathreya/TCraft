use crate::chrome::erp_primary_button;
use crate::design_tokens::{avatar_color_for_seed, ErpDesignTokens};
use crate::form_chatter::{erp_chatter_panel, erp_form_tabs, erp_two_pane_form, ChatterAction, ChatterEntry, ChatterState};
use crate::views::erp_hierarchy_card;
use egui::{Align, Color32, Frame, Layout, Margin, Rect, RichText, Rounding, ScrollArea, Sense, Stroke, Ui, Vec2};

#[derive(Debug, Clone)]
pub struct EmployeeCard {
    pub id: String,
    pub name: String,
    pub job_title: String,
    pub email: String,
    pub department: String,
    pub online: bool,
}

#[derive(Debug, Clone)]
pub struct DepartmentCard {
    pub id: String,
    pub name: String,
    pub manager_name: String,
    pub employee_count: usize,
}

/// Shared Left `DEPARTMENT` SearchPanel Sidebar.
pub fn draw_department_search_panel(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    departments: &[(&str, usize)],
    selected_dept: &mut Option<String>,
) {
    Frame::none()
        .fill(tokens.surface)
        .stroke(Stroke::new(1.0_f32, tokens.border_default))
        .inner_margin(Margin::same(10.0 * tokens.scale))
        .show(ui, |ui| {
            ui.set_width(210.0 * tokens.scale);
            ui.label(
                RichText::new("DEPARTMENT")
                    .color(tokens.text_muted)
                    .strong()
                    .size(11.0),
            );
            ui.add_space(6.0);

            let total: usize = departments.iter().map(|(_, c)| *c).sum();
            dept_sidebar_row(ui, tokens, "All", total, selected_dept.is_none(), || {
                *selected_dept = None;
            });
            for &(dept, count) in departments {
                let is_sel = selected_dept.as_deref() == Some(dept);
                dept_sidebar_row(ui, tokens, dept, count, is_sel, || {
                    *selected_dept = Some(dept.to_string());
                });
            }
        });
}

fn dept_sidebar_row(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    label: &str,
    count: usize,
    active: bool,
    on_click: impl FnOnce(),
) {
    let fill = if active {
        tokens.sidebar_blue_tint
    } else {
        Color32::TRANSPARENT
    };
    let resp = Frame::none()
        .fill(fill)
        .rounding(Rounding::same(999.0))
        .inner_margin(Margin::symmetric(10.0, 5.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).color(tokens.text_primary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(count.to_string())
                            .monospace()
                            .color(tokens.text_muted)
                            .size(11.5),
                    );
                });
            });
        })
        .response
        .interact(Sense::click());
    if resp.clicked() {
        on_click();
    }
}

/// 4-col Employee Cards with full-height left colored initial strip + status dot + clock.
pub fn draw_employee_overview(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    departments: &[(&str, usize)],
    selected_dept: &mut Option<String>,
    employees: &[EmployeeCard],
) -> Option<String> {
    let mut open_id = None;
    ui.horizontal_top(|ui| {
        draw_department_search_panel(ui, tokens, departments, selected_dept);
        ui.add_space(12.0 * tokens.scale);

        let filtered: Vec<&EmployeeCard> = employees
            .iter()
            .filter(|e| {
                selected_dept
                    .as_deref()
                    .map(|d| e.department == d)
                    .unwrap_or(true)
            })
            .collect();

        ScrollArea::vertical()
            .id_salt("emp_grid_scroll")
            .show(ui, |ui| {
                for chunk in filtered.chunks(4) {
                    ui.columns(4, |cols| {
                        for (i, emp) in chunk.iter().enumerate() {
                            let resp = Frame::none()
                                .fill(tokens.surface)
                                .stroke(Stroke::new(1.0_f32, tokens.border_default))
                                .rounding(Rounding::same(4.0))
                                .show(&mut cols[i], |ui| {
                                    ui.horizontal_top(|ui| {
                                        let (strip, _) = ui.allocate_exact_size(
                                            Vec2::new(64.0 * tokens.scale, 86.0 * tokens.scale),
                                            Sense::hover(),
                                        );
                                        ui.painter().rect_filled(
                                            strip,
                                            Rounding {
                                                nw: 4.0,
                                                sw: 4.0,
                                                ne: 0.0,
                                                se: 0.0,
                                            },
                                            avatar_color_for_seed(&emp.name),
                                        );
                                        let init = emp
                                            .name
                                            .chars()
                                            .next()
                                            .unwrap_or('?')
                                            .to_uppercase()
                                            .to_string();
                                        ui.painter().text(
                                            strip.center(),
                                            egui::Align2::CENTER_CENTER,
                                            init,
                                            egui::FontId::proportional(24.0),
                                            Color32::WHITE,
                                        );

                                        ui.vertical(|ui| {
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(&emp.name).strong());
                                                let dot = if emp.online {
                                                    tokens.success.fg
                                                } else {
                                                    tokens.text_muted
                                                };
                                                let (r, _) = ui.allocate_exact_size(
                                                    Vec2::splat(10.0),
                                                    Sense::hover(),
                                                );
                                                ui.painter().circle_filled(r.center(), 4.0, dot);
                                            });
                                            ui.label(
                                                RichText::new(format!("💼 {}", emp.job_title))
                                                    .color(tokens.text_secondary)
                                                    .size(11.5),
                                            );
                                            ui.label(
                                                RichText::new(format!("✉ {}", emp.email))
                                                    .color(tokens.text_muted)
                                                    .size(11.0),
                                            );
                                        });
                                    });
                                })
                                .response
                                .interact(Sense::click());
                            if resp.clicked() {
                                open_id = Some(emp.id.clone());
                            }
                        }
                    });
                    ui.add_space(10.0 * tokens.scale);
                }
            });
    });
    open_id
}

/// Two-pane Employee Profile Form + Chatter (`Work`, `Resume`, `Private Info`, `HR Settings`).
pub fn draw_employee_profile(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    emp: &mut EmployeeCard,
    active_tab: &mut usize,
    chatter: &mut ChatterState,
    entries: &[ChatterEntry],
) -> Option<ChatterAction> {
    let mut act = None;
    erp_two_pane_form(
        ui,
        tokens,
        true,
        |ui| {
            ui.label(
                RichText::new(&emp.name)
                    .strong()
                    .size(20.0 * tokens.scale),
            );
            ui.label(RichText::new(&emp.job_title).color(tokens.text_secondary));
            ui.add_space(10.0);
            erp_form_tabs(
                ui,
                tokens,
                &["Work", "Resume", "Private Info", "HR Settings"],
                active_tab,
            );
            egui::Grid::new("emp_profile_grid")
                .num_columns(2)
                .spacing([20.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Department");
                    ui.text_edit_singleline(&mut emp.department);
                    ui.end_row();
                    ui.label("Work Email");
                    ui.text_edit_singleline(&mut emp.email);
                    ui.end_row();
                    ui.label("Role");
                    ui.text_edit_singleline(&mut emp.job_title);
                    ui.end_row();
                });
        },
        |ui| {
            act = erp_chatter_panel(ui, tokens, chatter, entries);
        },
    );
    act
}

/// Department Grid cards with colored top accent, manager name, and Plum `N Employees` button.
pub fn draw_departments_grid(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    departments: &[DepartmentCard],
) -> Option<String> {
    let mut open_dept = None;
    let cols = ((ui.available_width() / (260.0 * tokens.scale)).floor() as usize).clamp(2, 4);
    for chunk in departments.chunks(cols) {
        ui.columns(cols, |columns| {
            for (i, d) in chunk.iter().enumerate() {
                tokens.kanban_card_frame().show(&mut columns[i], |ui| {
                    let (bar, _) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.0), Sense::hover());
                    ui.painter().rect_filled(
                        bar,
                        Rounding::same(2.0),
                        avatar_color_for_seed(&d.name),
                    );
                    let _ = Rect::from_min_size(bar.min, bar.size());
                    ui.add_space(6.0);
                    ui.label(RichText::new(&d.name).strong().size(14.5 * tokens.scale));
                    ui.label(
                        RichText::new(format!("Manager: {}", d.manager_name))
                            .color(tokens.text_secondary)
                            .size(12.0),
                    );
                    ui.add_space(6.0);
                    if erp_primary_button(ui, tokens, &format!("{} Employees", d.employee_count))
                        .clicked()
                    {
                        open_dept = Some(d.id.clone());
                    }
                });
            }
        });
        ui.add_space(10.0 * tokens.scale);
    }
    open_dept
}

/// Employee Hierarchy 5-column Org Grid with SearchPanel Sidebar.
pub fn draw_employee_hierarchy(
    ui: &mut Ui,
    tokens: &ErpDesignTokens,
    departments: &[(&str, usize)],
    selected_dept: &mut Option<String>,
    employees: &[EmployeeCard],
) -> Option<String> {
    let mut clicked_emp = None;
    ui.horizontal_top(|ui| {
        draw_department_search_panel(ui, tokens, departments, selected_dept);
        ui.add_space(12.0 * tokens.scale);
        ScrollArea::vertical()
            .id_salt("emp_hier_scroll")
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(14.0 * tokens.scale);
                    for emp in employees {
                        if selected_dept
                            .as_deref()
                            .map(|d| emp.department != d)
                            .unwrap_or(false)
                        {
                            continue;
                        }
                        if erp_hierarchy_card(ui, tokens, &emp.name, &emp.job_title, emp.online) {
                            clicked_emp = Some(emp.id.clone());
                        }
                    }
                });
            });
    });
    clicked_emp
}
