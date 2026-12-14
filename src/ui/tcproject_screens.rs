//! Modern, compact, fully editable & persistent TCProject screens:
//! Portfolio & Tasks, Procedural Gantt/CPM, WIP-Limited Agile Board & Meetings,
//! and Time/Cost Tracking + GST Invoice Bridge.

use super::{Screen, TCraftApp};
use crate::ui_engine::{primary_button, status_badge, UiPalette, UiTone};
use chrono::{Datelike, NaiveDate};
use eframe::egui::{self, Color32, Context, Pos2, Rect, RichText, Rounding, Sense, Stroke, Ui, Vec2};
use rust_decimal::Decimal;
use tcraft_tcproject::{
    build_billable_invoice_lines, compute_agenda_schedule, compute_project_financials,
    compute_sprint_burndown, move_card_between_columns, rebuild_project_paths,
    reschedule_and_compute_cpm, resolve_hourly_rate, rollup_parent_work_packages,
    transition_work_package_status, validate_relation_addition, CostEntry, HourlyRate,
    KanbanBoard, MeetingAgendaItem, ProjectBudget, ProjectHealth, ProjectMeeting, ProjectNode,
    ProjectVersion, RelationType, TimeEntry, VersionStatus, WorkPackage, WorkPackagePriority,
    WorkPackageRelation, WorkPackageStatus, WorkPackageType,
};

fn dec_edit(ui: &mut Ui, val: &mut Decimal, width: f32) -> bool {
    let draft_id = ui.make_persistent_id(("tcp_dec", val as *const Decimal as usize));
    let mut s = ui
        .ctx()
        .data_mut(|d| d.get_temp::<String>(draft_id))
        .unwrap_or_else(|| val.to_string());
    let resp = ui.add(egui::TextEdit::singleline(&mut s).desired_width(width));
    let mut changed = false;
    if resp.changed() {
        if let Ok(parsed) = s.trim().parse::<Decimal>() {
            if parsed != *val {
                *val = parsed;
                changed = true;
            }
        }
        ui.ctx().data_mut(|d| d.insert_temp(draft_id, s));
    } else if resp.lost_focus() || !resp.has_focus() {
        if resp.lost_focus() {
            if let Ok(parsed) = s.trim().parse::<Decimal>() {
                if parsed != *val {
                    *val = parsed;
                    changed = true;
                }
            }
        }
        ui.ctx().data_mut(|d| d.remove::<String>(draft_id));
    }
    changed
}

fn health_color(h: ProjectHealth) -> Color32 {
    match h {
        ProjectHealth::OnTrack | ProjectHealth::Finished => Color32::from_rgb(22, 163, 74),
        ProjectHealth::AtRisk => Color32::from_rgb(217, 119, 6),
        ProjectHealth::OffTrack => Color32::from_rgb(220, 38, 38),
        ProjectHealth::NotStarted | ProjectHealth::Discontinued => Color32::from_rgb(100, 116, 139),
    }
}

fn priority_color(p: WorkPackagePriority) -> Color32 {
    match p {
        WorkPackagePriority::Immediate => Color32::from_rgb(220, 38, 38),
        WorkPackagePriority::High => Color32::from_rgb(217, 119, 6),
        WorkPackagePriority::Normal => Color32::from_rgb(59, 130, 246),
        WorkPackagePriority::Low => Color32::from_rgb(148, 163, 184),
    }
}

#[derive(Default)]
struct TcpUiState {
    sel_project: String,
    sel_wp: String,
    show_rail: bool,
    search: String,
    gantt_zoom: usize, // 0=Day(28), 1=Week(14), 2=Month(6)
    msg: String,
    quick_col_text: [String; 4],
    rel_from: String,
    rel_to: String,
    rel_lag: String,
}

impl TCraftApp {
    fn load_tcp_ui(&self, ctx: &Context) -> TcpUiState {
        let k_p = egui::Id::new("tcp_sel_proj");
        let k_w = egui::Id::new("tcp_sel_wp");
        let k_r = egui::Id::new("tcp_show_rail");
        let k_s = egui::Id::new("tcp_search");
        let k_z = egui::Id::new("tcp_gantt_zoom");
        let k_m = egui::Id::new("tcp_msg");
        let k_rf = egui::Id::new("tcp_rel_from");
        let k_rt = egui::Id::new("tcp_rel_to");
        let k_rl = egui::Id::new("tcp_rel_lag");
        ctx.data_mut(|d| TcpUiState {
            sel_project: d.get_temp::<String>(k_p).unwrap_or_default(),
            sel_wp: d.get_temp::<String>(k_w).unwrap_or_default(),
            show_rail: d.get_temp::<bool>(k_r).unwrap_or(true),
            search: d.get_temp::<String>(k_s).unwrap_or_default(),
            gantt_zoom: d.get_temp::<usize>(k_z).unwrap_or(1),
            msg: d.get_temp::<String>(k_m).unwrap_or_default(),
            quick_col_text: [
                d.get_temp::<String>(egui::Id::new("tcp_qc_0")).unwrap_or_default(),
                d.get_temp::<String>(egui::Id::new("tcp_qc_1")).unwrap_or_default(),
                d.get_temp::<String>(egui::Id::new("tcp_qc_2")).unwrap_or_default(),
                d.get_temp::<String>(egui::Id::new("tcp_qc_3")).unwrap_or_default(),
            ],
            rel_from: d.get_temp::<String>(k_rf).unwrap_or_default(),
            rel_to: d.get_temp::<String>(k_rt).unwrap_or_default(),
            rel_lag: d.get_temp::<String>(k_rl).unwrap_or_else(|| "0".into()),
        })
    }

    fn save_tcp_ui(&self, ctx: &Context, st: TcpUiState) {
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("tcp_sel_proj"), st.sel_project);
            d.insert_temp(egui::Id::new("tcp_sel_wp"), st.sel_wp);
            d.insert_temp(egui::Id::new("tcp_show_rail"), st.show_rail);
            d.insert_temp(egui::Id::new("tcp_search"), st.search);
            d.insert_temp(egui::Id::new("tcp_gantt_zoom"), st.gantt_zoom);
            d.insert_temp(egui::Id::new("tcp_msg"), st.msg);
            d.insert_temp(egui::Id::new("tcp_qc_0"), st.quick_col_text[0].clone());
            d.insert_temp(egui::Id::new("tcp_qc_1"), st.quick_col_text[1].clone());
            d.insert_temp(egui::Id::new("tcp_qc_2"), st.quick_col_text[2].clone());
            d.insert_temp(egui::Id::new("tcp_qc_3"), st.quick_col_text[3].clone());
            d.insert_temp(egui::Id::new("tcp_rel_from"), st.rel_from);
            d.insert_temp(egui::Id::new("tcp_rel_to"), st.rel_to);
            d.insert_temp(egui::Id::new("tcp_rel_lag"), st.rel_lag);
        });
    }

    fn draw_tcp_shell<F>(&mut self, ctx: &Context, ui: &mut Ui, active_screen: Screen, draw_center: F)
    where
        F: FnOnce(&mut Self, &mut Ui, &UiPalette, &mut TcpUiState, &mut bool),
    {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let mut st = self.load_tcp_ui(ctx);
        let mut dirty = false;

        if ui.input(|i| i.key_pressed(egui::Key::Escape)) && !st.sel_wp.is_empty() {
            st.sel_wp.clear();
        }
        if st.sel_project.is_empty() {
            if let Some(p) = self.active_company().tcproject.projects.iter().find(|p| p.parent_id.is_some()).or_else(|| self.active_company().tcproject.projects.first()) {
                st.sel_project = p.id.clone();
            }
        }

        // Context Header Bar (Breadcrumb + Segmented Nav + Search + Live Timer Pill)
        let active_path = self
            .active_company()
            .tcproject
            .projects
            .iter()
            .find(|p| p.id == st.sel_project)
            .map(|p| p.pathstring.clone())
            .unwrap_or_else(|| "All Projects".into());

        ui.horizontal_wrapped(|ui| {
            if ui.small_button("☰ Projects").clicked() {
                st.show_rail = !st.show_rail;
            }
            ui.label(RichText::new(format!("Projects / {}", active_path)).strong().small());
            ui.separator();
            for (lbl, target) in [
                ("Portfolio & Tasks", Screen::TcProjectPortfolio),
                ("Gantt & CPM", Screen::TcProjectGantt),
                ("Board & Sprints", Screen::TcProjectBoard),
                ("Time, Cost & Billing", Screen::TcProjectTimeCost),
            ] {
                if ui.selectable_label(active_screen == target, lbl).clicked() {
                    self.navigate(target);
                }
            }
            ui.add_space(6.0);
            ui.add(egui::TextEdit::singleline(&mut st.search).hint_text("Filter...").desired_width(110.0));

            // Live Floating Timer Pill
            let ongoing_idx = self.active_company().tcproject.time_entries.iter().position(|t| t.ongoing);
            if let Some(ti) = ongoing_idx {
                if ui.small_button("⏱ Stop Timer").clicked() {
                    let te = &mut self.active_company_mut().tcproject.time_entries[ti];
                    te.ongoing = false;
                    if te.hours <= Decimal::ZERO {
                        te.hours = Decimal::from_str_exact("0.5").unwrap();
                    }
                    st.msg = format!("Stopped timer ({}h logged).", te.hours);
                    dirty = true;
                }
            }
            if !st.msg.is_empty() {
                status_badge(ui, &pal, &st.msg, UiTone::Success);
            }
        });
        ui.add_space(4.0);

        // 4-Card Compact KPI Summary Strip
        {
            let tcp = &self.active_company().tcproject;
            let open_cnt = tcp.work_packages.iter().filter(|w| w.status.is_open()).count();
            let crit_cnt = tcp.work_packages.iter().filter(|w| w.is_critical).count();
            let fin = compute_project_financials(&st.sel_project, &tcp.budgets, &tcp.time_entries, &tcp.cost_entries);
            ui.horizontal_wrapped(|ui| {
                status_badge(ui, &pal, &format!("Open Tasks: {}", open_cnt), UiTone::Primary);
                status_badge(ui, &pal, &format!("Budget Burn: {}%", fin.spent_ratio_pct), if fin.spent_ratio_pct > Decimal::from(90) { UiTone::Danger } else { UiTone::Success });
                status_badge(ui, &pal, &format!("Critical Path: {}", crit_cnt), if crit_cnt > 0 { UiTone::Warning } else { UiTone::Neutral });
                status_badge(ui, &pal, &format!("Unbilled: ₹{}", fin.unbilled_amount), UiTone::Primary);
            });
        }
        ui.add_space(4.0);

        // 3-Zone Layout: Collapsible Left Rail | Main Canvas | Slide-Over Inspector
        let total_w = ui.available_width();
        let rail_w = if st.show_rail { 205.0_f32.min(total_w * 0.24) } else { 0.0 };
        let insp_w = if !st.sel_wp.is_empty() && total_w > 860.0 { 265.0 } else { 0.0 };
        let center_w = (total_w - rail_w - insp_w - 16.0).max(320.0);

        ui.horizontal_top(|ui| {
            // Left Rail: Project Hierarchy Tree + New Project
            if st.show_rail {
                ui.vertical(|ui| {
                    ui.set_width(rail_w);
                    ui.group(|ui| {
                        ui.label(RichText::new("Project Hierarchy").strong().small());
                        let projs = self.active_company().tcproject.projects.clone();
                        for p in &projs {
                            let depth = p.pathstring.matches('/').count();
                            ui.horizontal(|ui| {
                                let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                ui.painter().circle_filled(dot_rect.center(), 3.5, health_color(p.health));
                                let lbl = format!("{}{}", "  ".repeat(depth), p.name);
                                if ui.selectable_label(st.sel_project == p.id, RichText::new(lbl).small()).clicked() {
                                    st.sel_project = p.id.clone();
                                }
                            });
                        }
                        ui.separator();
                        if primary_button(ui, &pal, "+ New Project").clicked() {
                            let nid = crate::models::next_unique_id("prj");
                            let idx = projs.len() + 1;
                            let parent_id = if st.sel_project.is_empty() { None } else { Some(st.sel_project.clone()) };
                            let tcp = &mut self.active_company_mut().tcproject;
                            tcp.projects.push(ProjectNode {
                                id: nid.clone(),
                                parent_id,
                                name: format!("Project #{}", idx),
                                description: "Edit project details in Portfolio".into(),
                                health: ProjectHealth::OnTrack,
                                ..Default::default()
                            });
                            rebuild_project_paths(&mut tcp.projects);
                            st.sel_project = nid;
                            st.msg = "Created new editable project.".into();
                            dirty = true;
                        }
                    });
                });
            }

            // Center Canvas
            ui.vertical(|ui| {
                ui.set_width(center_w);
                draw_center(self, ui, &pal, &mut st, &mut dirty);
            });

            // Right Inspector Drawer
            if insp_w > 0.0 {
                ui.vertical(|ui| {
                    ui.set_width(insp_w);
                    self.draw_wp_inspector(ui, &pal, &mut st, &mut dirty);
                });
            }
        });

        if dirty {
            rollup_parent_work_packages(&mut self.active_company_mut().tcproject.work_packages);
            self.persist();
        }
        self.save_tcp_ui(ctx, st);
    }

    fn draw_wp_inspector(&mut self, ui: &mut Ui, pal: &UiPalette, st: &mut TcpUiState, dirty: &mut bool) {
        let Some(wi) = self.active_company().tcproject.work_packages.iter().position(|w| w.id == st.sel_wp) else {
            return;
        };
        let mut del_wp = false;
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let ts = chrono::Utc::now().to_rfc3339();
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Inspector").strong().small());
                if ui.small_button("✕ Esc").clicked() {
                    st.sel_wp.clear();
                    return;
                }
            });
            ui.separator();
            let wp_id = self.active_company().tcproject.work_packages[wi].id.clone();
            let tcp = &mut self.active_company_mut().tcproject;
            let wp = &mut tcp.work_packages[wi];

            ui.label(RichText::new("Subject:").small());
            if ui.add(egui::TextEdit::singleline(&mut wp.subject).desired_width(240.0)).lost_focus() { *dirty = true; }

            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("tcp_insp_type")
                    .selected_text(wp.wp_type.label())
                    .width(92.0)
                    .show_ui(ui, |ui| {
                        for t in WorkPackageType::all() {
                            if ui.selectable_value(&mut wp.wp_type, *t, t.label()).changed() { *dirty = true; }
                        }
                    });
                egui::ComboBox::from_id_salt("tcp_insp_prio")
                    .selected_text(wp.priority.label())
                    .width(88.0)
                    .show_ui(ui, |ui| {
                        for pr in WorkPackagePriority::all() {
                            if ui.selectable_value(&mut wp.priority, *pr, pr.label()).changed() { *dirty = true; }
                        }
                    });
            });

            let mut next_status = wp.status;
            ui.label(RichText::new("Status:").small());
            egui::ComboBox::from_id_salt("tcp_insp_status")
                .selected_text(wp.status.label())
                .width(130.0)
                .show_ui(ui, |ui| {
                    for s in WorkPackageStatus::all() {
                        ui.selectable_value(&mut next_status, *s, s.label());
                    }
                });
            if next_status != wp.status {
                if let Ok(()) = transition_work_package_status(
                    &mut tcp.work_packages[wi],
                    next_status,
                    &tcp.workflow_rules,
                    "Admin",
                    "admin",
                    &ts,
                    &mut tcp.journals,
                ) {
                    *dirty = true;
                }
            }

            let wp = &mut tcp.work_packages[wi];
            let mut done_f = crate::models::dec_to_f64(wp.done_ratio) as f32;
            ui.label(RichText::new(format!("% Done: {:.0}%", done_f)).small());
            if ui.add(egui::Slider::new(&mut done_f, 0.0..=100.0)).changed() {
                wp.done_ratio = Decimal::from(done_f.round() as i64);
                *dirty = true;
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new("Est h:").small());
                if dec_edit(ui, &mut wp.estimated_hours, 46.0) { *dirty = true; }
                ui.label(RichText::new("Rem h:").small());
                if dec_edit(ui, &mut wp.remaining_hours, 46.0) { *dirty = true; }
                ui.label(RichText::new("SP:").small());
                let mut sp = wp.story_points as i32;
                if ui.add(egui::DragValue::new(&mut sp).range(0..=100)).changed() {
                    wp.story_points = sp.max(0) as u32;
                    *dirty = true;
                }
            });
            ui.horizontal(|ui| {
                let mut sd = wp.start_date.clone().unwrap_or_default();
                let mut dd = wp.due_date.clone().unwrap_or_default();
                if ui.add(egui::TextEdit::singleline(&mut sd).hint_text("Start").desired_width(86.0)).lost_focus() {
                    wp.start_date = if sd.trim().is_empty() { None } else { Some(sd.trim().to_string()) };
                    *dirty = true;
                }
                if ui.add(egui::TextEdit::singleline(&mut dd).hint_text("Due").desired_width(86.0)).lost_focus() {
                    wp.due_date = if dd.trim().is_empty() { None } else { Some(dd.trim().to_string()) };
                    *dirty = true;
                }
            });
            if ui.checkbox(&mut wp.schedule_manually, "Schedule Manually").changed() { *dirty = true; }
            if ui.checkbox(&mut wp.is_critical, "Critical Path").changed() { *dirty = true; }

            ui.horizontal(|ui| {
                if ui.small_button("+ Log 1h").clicked() {
                    let pid = wp.project_id.clone();
                    let rate = resolve_hourly_rate(&tcp.hourly_rates, "emp_1", &pid, &today);
                    tcp.time_entries.push(TimeEntry {
                        id: crate::models::next_unique_id("te"),
                        project_id: pid,
                        wp_id: wp_id.clone(),
                        employee_id: "emp_1".into(),
                        activity_name: "Task Work".into(),
                        spent_on: today,
                        hours: Decimal::ONE,
                        rate,
                        billable: true,
                        ..Default::default()
                    });
                    st.msg = "Logged 1h.".into();
                    *dirty = true;
                }
                if ui.small_button("🗑 Delete").clicked() {
                    del_wp = true;
                }
            });

            // Journal History
            let j_entries: Vec<_> = tcp.journals.iter().filter(|j| j.wp_id == wp_id).rev().take(4).collect();
            if !j_entries.is_empty() {
                ui.separator();
                ui.label(RichText::new("History").strong().small());
                for j in j_entries {
                    status_badge(ui, pal, &format!("{}: {} → {}", j.field, j.old_value, j.new_value), UiTone::Neutral);
                }
            }
        });
        if del_wp {
            let wid = st.sel_wp.clone();
            self.active_company_mut().tcproject.work_packages.retain(|w| w.id != wid);
            st.sel_wp.clear();
            *dirty = true;
        }
    }

    /// Screen 1: Portfolio & Editable Work Packages.
    pub fn draw_tcproject_portfolio(&mut self, ctx: &Context, ui: &mut Ui) {
        self.draw_tcp_shell(ctx, ui, Screen::TcProjectPortfolio, |app, ui, pal, st, dirty| {
            // Selected Project Inline Editor
            if let Some(pi) = app.active_company().tcproject.projects.iter().position(|p| p.id == st.sel_project) {
                let mut del_proj = false;
                ui.group(|ui| {
                    let tcp = &mut app.active_company_mut().tcproject;
                    let mut renamed = false;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Project:").strong().small());
                        if ui.add(egui::TextEdit::singleline(&mut tcp.projects[pi].name).desired_width(155.0)).lost_focus() {
                            renamed = true;
                            *dirty = true;
                        }
                        egui::ComboBox::from_id_salt("tcp_proj_health")
                            .selected_text(tcp.projects[pi].health.label())
                            .width(100.0)
                            .show_ui(ui, |ui| {
                                for h in ProjectHealth::all() {
                                    if ui.selectable_value(&mut tcp.projects[pi].health, *h, h.label()).changed() { *dirty = true; }
                                }
                            });
                        let mut cc = tcp.projects[pi].cost_centre_id.clone().unwrap_or_default();
                        ui.label(RichText::new("CC:").small());
                        if ui.add(egui::TextEdit::singleline(&mut cc).hint_text("Cost Centre").desired_width(88.0)).lost_focus() {
                            tcp.projects[pi].cost_centre_id = if cc.trim().is_empty() { None } else { Some(cc.trim().to_string()) };
                            *dirty = true;
                        }
                        if ui.small_button("🗑 Del Project").clicked() { del_proj = true; }
                    });
                    if ui.add(egui::TextEdit::singleline(&mut tcp.projects[pi].description).hint_text("Project description...").desired_width(420.0)).lost_focus() {
                        *dirty = true;
                    }
                    if renamed {
                        rebuild_project_paths(&mut tcp.projects);
                    }
                });
                if del_proj {
                    let pid = st.sel_project.clone();
                    app.active_company_mut().tcproject.projects.retain(|p| p.id != pid);
                    st.sel_project.clear();
                    *dirty = true;
                }
            }

            ui.add_space(4.0);
            // Work Packages Table
            ui.group(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Work Packages").strong().small());
                    if primary_button(ui, pal, "+ New Work Package").clicked() {
                        let wid = crate::models::next_unique_id("wp");
                        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
                        app.active_company_mut().tcproject.work_packages.push(WorkPackage {
                            id: wid.clone(),
                            project_id: st.sel_project.clone(),
                            subject: "New Task".into(),
                            start_date: Some(today.clone()),
                            due_date: Some(today),
                            duration_working_days: 2,
                            estimated_hours: Decimal::from(8),
                            remaining_hours: Decimal::from(8),
                            ..Default::default()
                        });
                        st.sel_wp = wid;
                        st.msg = "Created Work Package (edit in Inspector).".into();
                        *dirty = true;
                    }
                });
                let q = st.search.trim().to_lowercase();
                let wps = app.active_company().tcproject.work_packages.clone();
                egui::ScrollArea::horizontal().id_salt("tcp_wp_scroll").show(ui, |ui| {
                    egui::Grid::new("tcp_wp_grid").striped(true).spacing([10.0, 3.0]).show(ui, |ui| {
                        for h in ["Subject", "Type", "Status", "Start", "Due", "Est h", "Done %", "SP"] {
                            ui.label(RichText::new(h).strong().small());
                        }
                        ui.end_row();
                        for w in wps.iter().filter(|w| (st.sel_project.is_empty() || w.project_id == st.sel_project) && (q.is_empty() || w.subject.to_lowercase().contains(&q))) {
                            if ui.selectable_label(st.sel_wp == w.id, RichText::new(&w.subject).small()).clicked() {
                                st.sel_wp = w.id.clone();
                            }
                            ui.label(RichText::new(w.wp_type.label()).small());
                            let tone = if w.is_critical { UiTone::Danger } else if !w.status.is_open() { UiTone::Success } else { UiTone::Primary };
                            status_badge(ui, pal, w.status.label(), tone);
                            ui.label(RichText::new(w.start_date.as_deref().unwrap_or("—")).monospace().small());
                            ui.label(RichText::new(w.due_date.as_deref().unwrap_or("—")).monospace().small());
                            ui.label(RichText::new(w.effective_estimated_hours().to_string()).monospace().small());
                            ui.label(RichText::new(format!("{}%", w.effective_done_ratio())).monospace().small());
                            ui.label(RichText::new(w.story_points.to_string()).monospace().small());
                            ui.end_row();
                        }
                    });
                });
            });
        });
    }

    /// Screen 2: Procedural `egui::Painter` Gantt Chart & CPM Auto-Scheduler.
    pub fn draw_tcproject_gantt(&mut self, ctx: &Context, ui: &mut Ui) {
        self.draw_tcp_shell(ctx, ui, Screen::TcProjectGantt, |app, ui, _pal, st, dirty| {
            ui.group(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Zoom:").small());
                    for (zi, lbl) in ["Day", "Week", "Month"].iter().enumerate() {
                        if ui.selectable_label(st.gantt_zoom == zi, *lbl).clicked() {
                            st.gantt_zoom = zi;
                        }
                    }
                    if ui.small_button("⚡ Auto-Schedule (CPM)").clicked() {
                        let tcp = &mut app.active_company_mut().tcproject;
                        let sum = reschedule_and_compute_cpm(&mut tcp.work_packages, &tcp.relations, &tcp.calendar);
                        st.msg = format!("CPM updated ({} shifted, {} critical).", sum.rescheduled_count, sum.critical_ids.len());
                        *dirty = true;
                    }
                    // Quick cycle-checked relation adder
                    let wp_opts: Vec<(String, String)> = app.active_company().tcproject.work_packages.iter().map(|w| (w.id.clone(), w.subject.clone())).collect();
                    if st.rel_from.is_empty() && wp_opts.len() >= 2 {
                        st.rel_from = wp_opts[0].0.clone();
                        st.rel_to = wp_opts[1].0.clone();
                    }
                    ui.add(egui::TextEdit::singleline(&mut st.rel_lag).hint_text("Lag").desired_width(36.0));
                    if ui.small_button("+ Precedes").clicked() && !st.rel_from.is_empty() && !st.rel_to.is_empty() {
                        let tcp = &mut app.active_company_mut().tcproject;
                        match validate_relation_addition(&tcp.relations, &tcp.work_packages, &st.rel_from, &st.rel_to, RelationType::Precedes) {
                            Ok(()) => {
                                let lag = st.rel_lag.trim().parse::<i32>().unwrap_or(0);
                                tcp.relations.push(WorkPackageRelation {
                                    id: crate::models::next_unique_id("rel"),
                                    from_id: st.rel_from.clone(),
                                    to_id: st.rel_to.clone(),
                                    relation_type: RelationType::Precedes,
                                    lag_days: lag,
                                });
                                let _ = reschedule_and_compute_cpm(&mut tcp.work_packages, &tcp.relations, &tcp.calendar);
                                st.msg = "Added dependency.".into();
                                *dirty = true;
                            }
                            Err(e) => st.msg = e,
                        }
                    }
                });

                let wps: Vec<WorkPackage> = app.active_company().tcproject.work_packages.iter().filter(|w| st.sel_project.is_empty() || w.project_id == st.sel_project).cloned().collect();
                let cal = app.active_company().tcproject.calendar.clone();
                let px_per_day = match st.gantt_zoom { 0 => 28.0_f32, 2 => 8.0_f32, _ => 18.0_f32 };
                let label_w = 185.0_f32;
                let row_h = 26.0_f32;
                let min_date = wps.iter().filter_map(|w| w.start_date.as_deref().and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())).min().unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 12, 10).unwrap()) - chrono::Duration::days(2);
                let total_days = 24i64;
                let chart_w = total_days as f32 * px_per_day;
                let total_h = (wps.len().max(4) as f32 + 1.0) * row_h;

                egui::ScrollArea::horizontal().id_salt("tcp_gantt_scroll").show(ui, |ui| {
                    let (outer, _) = ui.allocate_exact_size(Vec2::new(label_w + chart_w, total_h), Sense::hover());
                    let painter = ui.painter_at(outer);
                    painter.rect_filled(outer, Rounding::same(4.0), app.ws.theme.card_c32());

                    // Weekend / holiday shading + header dates
                    for d in 0..total_days {
                        let day = min_date + chrono::Duration::days(d);
                        let x = outer.min.x + label_w + d as f32 * px_per_day;
                        if !cal.is_working_day(day) {
                            painter.rect_filled(Rect::from_min_size(Pos2::new(x, outer.min.y + row_h), Vec2::new(px_per_day, total_h - row_h)), Rounding::ZERO, Color32::from_rgba_unmultiplied(128, 128, 128, 22));
                        }
                        if st.gantt_zoom == 0 || d % 2 == 0 {
                            painter.text(Pos2::new(x + 2.0, outer.min.y + row_h * 0.5), egui::Align2::LEFT_CENTER, format!("{}/{}", day.day(), day.month()), egui::FontId::monospace(9.0), app.ws.theme.muted_text_c32());
                        }
                    }

                    // Task rows & bars
                    for (idx, w) in wps.iter().enumerate() {
                        let ry = outer.min.y + (idx as f32 + 1.0) * row_h;
                        if idx % 2 == 1 {
                            painter.rect_filled(Rect::from_min_size(Pos2::new(outer.min.x, ry), Vec2::new(outer.width(), row_h)), Rounding::ZERO, Color32::from_rgba_unmultiplied(128, 128, 128, 12));
                        }
                        let short = if w.subject.chars().count() > 26 { format!("{}…", w.subject.chars().take(25).collect::<String>()) } else { w.subject.clone() };
                        painter.text(Pos2::new(outer.min.x + 6.0, ry + row_h * 0.5), egui::Align2::LEFT_CENTER, short, egui::FontId::proportional(11.0), ui.visuals().text_color());

                        if let (Some(sd), Some(ed)) = (
                            w.start_date.as_deref().and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()),
                            w.due_date.as_deref().and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()),
                        ) {
                            let sx = outer.min.x + label_w + (sd - min_date).num_days() as f32 * px_per_day;
                            let ex = outer.min.x + label_w + ((ed - min_date).num_days() + 1) as f32 * px_per_day;
                            if w.wp_type == WorkPackageType::Milestone {
                                let c = Pos2::new(sx + 6.0, ry + row_h * 0.5);
                                let pts = vec![Pos2::new(c.x, c.y - 7.0), Pos2::new(c.x + 7.0, c.y), Pos2::new(c.x, c.y + 7.0), Pos2::new(c.x - 7.0, c.y)];
                                painter.add(egui::Shape::convex_polygon(pts, Color32::from_rgb(168, 85, 247), Stroke::new(1.5_f32, if w.is_critical { Color32::RED } else { Color32::WHITE })));
                            } else {
                                let bar = Rect::from_min_max(Pos2::new(sx, ry + 5.0), Pos2::new(ex.max(sx + 10.0), ry + row_h - 5.0));
                                let bg = if w.is_critical { Color32::from_rgb(239, 68, 68) } else { Color32::from_rgb(59, 130, 246) };
                                painter.rect_filled(bar, Rounding::same(4.0), bg);
                                let frac = (crate::models::dec_to_f64(w.effective_done_ratio()) / 100.0).clamp(0.0, 1.0) as f32;
                                let done_rect = Rect::from_min_size(bar.min, Vec2::new(bar.width() * frac, bar.height()));
                                painter.rect_filled(done_rect, Rounding::same(4.0), Color32::from_rgba_unmultiplied(0, 0, 0, 65));
                                if ui.interact(bar, ui.id().with(("gantt_bar", &w.id)), Sense::click()).on_hover_text(format!("{}\n{} → {}\nDone: {}% | Float: {}d", w.subject, sd, ed, w.effective_done_ratio(), w.total_float_days)).clicked() {
                                    st.sel_wp = w.id.clone();
                                }
                            }
                        }
                    }

                    // Today vertical blue marker
                    let today_d = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
                    let tx = outer.min.x + label_w + (today_d - min_date).num_days() as f32 * px_per_day;
                    if tx >= outer.min.x + label_w && tx <= outer.max.x {
                        painter.line_segment([Pos2::new(tx, outer.min.y), Pos2::new(tx, outer.max.y)], Stroke::new(1.5_f32, Color32::from_rgb(37, 99, 235)));
                    }
                });
            });
        });
    }

    /// Screen 3: WIP-Limited Agile Kanban Board, Sprints & Timeboxed Meetings.
    pub fn draw_tcproject_board(&mut self, ctx: &Context, ui: &mut Ui) {
        self.draw_tcp_shell(ctx, ui, Screen::TcProjectBoard, |app, ui, pal, st, dirty| {
            if app.active_company().tcproject.boards.is_empty() {
                app.active_company_mut().tcproject.boards.push(KanbanBoard {
                    id: crate::models::next_unique_id("brd"),
                    project_id: st.sel_project.clone(),
                    ..Default::default()
                });
                *dirty = true;
            }
            let board = app.active_company().tcproject.boards[0].clone();
            let col_count = board.columns.len().min(4);
            ui.columns(col_count, |cols| {
                for ci in 0..col_count {
                    let col = &board.columns[ci];
                    let cards: Vec<WorkPackage> = app
                        .active_company()
                        .tcproject
                        .work_packages
                        .iter()
                        .filter(|w| (st.sel_project.is_empty() || w.project_id == st.sel_project) && Some(w.status) == col.status)
                        .cloned()
                        .collect();
                    let wip_str = col.wip_limit.map(|l| format!("{}/{}", cards.len(), l)).unwrap_or_else(|| cards.len().to_string());
                    let wip_tone = if col.wip_limit.is_some_and(|l| cards.len() >= l) { UiTone::Warning } else { UiTone::Neutral };

                    cols[ci].group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&col.label).strong().small());
                            status_badge(ui, pal, &wip_str, wip_tone);
                        });
                        ui.separator();
                        for card in &cards {
                            let stripe = priority_color(card.priority);
                            egui::Frame::none()
                                .fill(app.ws.theme.card_c32())
                                .stroke(Stroke::new(1.0_f32, stripe))
                                .rounding(Rounding::same(6.0))
                                .inner_margin(egui::Margin::same(6.0))
                                .show(ui, |ui| {
                                    if ui.selectable_label(st.sel_wp == card.id, RichText::new(&card.subject).small()).clicked() {
                                        st.sel_wp = card.id.clone();
                                    }
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(format!("{} SP", card.story_points)).small().color(pal.muted));
                                        if ci > 0 && ui.small_button("←").clicked() {
                                            let tgt = &board.columns[ci - 1];
                                            match move_card_between_columns(&mut app.active_company_mut().tcproject.work_packages, &card.id, tgt) {
                                                Ok(()) => *dirty = true,
                                                Err(e) => st.msg = e,
                                            }
                                        }
                                        if ci + 1 < col_count && ui.small_button("→").clicked() {
                                            let tgt = &board.columns[ci + 1];
                                            match move_card_between_columns(&mut app.active_company_mut().tcproject.work_packages, &card.id, tgt) {
                                                Ok(()) => *dirty = true,
                                                Err(e) => st.msg = e,
                                            }
                                        }
                                    });
                                });
                            ui.add_space(3.0);
                        }
                        // Inline quick-add per column
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut st.quick_col_text[ci]).hint_text("+ Add task...").desired_width(115.0));
                            if ui.small_button("+").clicked() {
                                let nm = if st.quick_col_text[ci].trim().is_empty() { "Quick Task".into() } else { st.quick_col_text[ci].trim().to_string() };
                                app.active_company_mut().tcproject.work_packages.push(WorkPackage {
                                    id: crate::models::next_unique_id("wp"),
                                    project_id: st.sel_project.clone(),
                                    subject: nm,
                                    status: col.status.unwrap_or(WorkPackageStatus::New),
                                    estimated_hours: Decimal::from(4),
                                    remaining_hours: Decimal::from(4),
                                    story_points: 2,
                                    ..Default::default()
                                });
                                st.quick_col_text[ci].clear();
                                *dirty = true;
                            }
                        });
                    });
                }
            });

            // Sprints + Timeboxed Meetings
            ui.add_space(6.0);
            ui.columns(2, |cols| {
                cols[0].group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Sprints & Burndown").strong().small());
                        if ui.small_button("+ New Sprint").clicked() {
                            let idx = app.active_company().tcproject.versions.len() + 1;
                            app.active_company_mut().tcproject.versions.push(ProjectVersion {
                                id: crate::models::next_unique_id("ver"),
                                project_id: st.sel_project.clone(),
                                name: format!("Sprint {}", idx),
                                start_date: "2026-12-14".into(),
                                effective_date: "2026-12-28".into(),
                                status: VersionStatus::Open,
                                ..Default::default()
                            });
                            *dirty = true;
                        }
                    });
                    for vi in 0..app.active_company().tcproject.versions.len() {
                        let ver = app.active_company().tcproject.versions[vi].clone();
                        let bd = compute_sprint_burndown(&ver, &app.active_company().tcproject.work_packages);
                        let rem = bd.last().map(|p| p.actual_remaining_points).unwrap_or(Decimal::ZERO);
                        let v_mut = &mut app.active_company_mut().tcproject.versions[vi];
                        ui.horizontal_wrapped(|ui| {
                            if ui.add(egui::TextEdit::singleline(&mut v_mut.name).desired_width(135.0)).lost_focus() { *dirty = true; }
                            status_badge(ui, pal, &format!("Rem: {} SP", rem), UiTone::Primary);
                        });
                    }
                });
                cols[1].group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Timeboxed Meetings").strong().small());
                        if ui.small_button("+ New Meeting").clicked() {
                            app.active_company_mut().tcproject.meetings.push(ProjectMeeting {
                                id: crate::models::next_unique_id("mtg"),
                                project_id: st.sel_project.clone(),
                                title: "Project Sync".into(),
                                date: "2026-12-16".into(),
                                start_time_hhmm: "11:00".into(),
                                agenda: vec![MeetingAgendaItem { id: crate::models::next_unique_id("ag"), title: "Status Update".into(), duration_minutes: 15, ..Default::default() }],
                            });
                            *dirty = true;
                        }
                    });
                    for mi in 0..app.active_company().tcproject.meetings.len() {
                        let sched = compute_agenda_schedule(&app.active_company().tcproject.meetings[mi]);
                        let m = &mut app.active_company_mut().tcproject.meetings[mi];
                        ui.horizontal(|ui| {
                            if ui.add(egui::TextEdit::singleline(&mut m.title).desired_width(150.0)).lost_focus() { *dirty = true; }
                            if ui.add(egui::TextEdit::singleline(&mut m.start_time_hhmm).desired_width(52.0)).lost_focus() { *dirty = true; }
                        });
                        for (t, title, dur) in sched {
                            ui.label(RichText::new(format!("  {} — {} ({}m)", t, title, dur)).small());
                        }
                    }
                });
            });
        });
    }

    /// Screen 4: Budgets, Effective-Dated Rates, Time/Cost Tracking & GST Invoice Bridge.
    pub fn draw_tcproject_timecost(&mut self, ctx: &Context, ui: &mut Ui) {
        self.draw_tcp_shell(ctx, ui, Screen::TcProjectTimeCost, |app, ui, pal, st, dirty| {
            let today = chrono::Local::now().format("%Y-%m-%d").to_string();
            let fin = compute_project_financials(
                &st.sel_project,
                &app.active_company().tcproject.budgets,
                &app.active_company().tcproject.time_entries,
                &app.active_company().tcproject.cost_entries,
            );
            ui.group(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("Planned: ₹{} | Spent: ₹{} | Avail: ₹{} | Unbilled: ₹{}", fin.total_planned, fin.total_spent, fin.available_budget, fin.unbilled_amount)).strong().small());
                    if primary_button(ui, pal, "+ Log Time").clicked() {
                        let rate = resolve_hourly_rate(&app.active_company().tcproject.hourly_rates, "emp_1", &st.sel_project, &today);
                        app.active_company_mut().tcproject.time_entries.push(TimeEntry {
                            id: crate::models::next_unique_id("te"),
                            project_id: st.sel_project.clone(),
                            wp_id: st.sel_wp.clone(),
                            employee_id: "emp_1".into(),
                            activity_name: "Consulting".into(),
                            spent_on: today.clone(),
                            hours: Decimal::from(2),
                            rate,
                            billable: true,
                            ..Default::default()
                        });
                        *dirty = true;
                    }
                    if ui.small_button("⏱ Start Timer").clicked() {
                        let rate = resolve_hourly_rate(&app.active_company().tcproject.hourly_rates, "emp_1", &st.sel_project, &today);
                        app.active_company_mut().tcproject.time_entries.push(TimeEntry {
                            id: crate::models::next_unique_id("te"),
                            project_id: st.sel_project.clone(),
                            wp_id: st.sel_wp.clone(),
                            employee_id: "emp_1".into(),
                            activity_name: "Live Timer".into(),
                            spent_on: today.clone(),
                            hours: Decimal::ZERO,
                            rate,
                            billable: true,
                            ongoing: true,
                            started_at_utc: Some(chrono::Utc::now().to_rfc3339()),
                            ..Default::default()
                        });
                        st.msg = "Timer started.".into();
                        *dirty = true;
                    }
                    if ui.small_button("+ Log Cost").clicked() {
                        app.active_company_mut().tcproject.cost_entries.push(CostEntry {
                            id: crate::models::next_unique_id("ce"),
                            project_id: st.sel_project.clone(),
                            cost_type_id: "ct_travel".into(),
                            spent_on: today.clone(),
                            units: Decimal::from(50),
                            unit_cost: Decimal::from(15),
                            billable: true,
                            ..Default::default()
                        });
                        *dirty = true;
                    }
                    if ui.small_button("🧾 Generate GST Sales Invoice").clicked() {
                        let lines = build_billable_invoice_lines(
                            &st.sel_project,
                            &app.active_company().tcproject.time_entries,
                            &app.active_company().tcproject.cost_entries,
                            &app.active_company().tcproject.cost_types,
                        );
                        if lines.is_empty() {
                            st.msg = "No unbilled billable entries found.".into();
                        } else {
                            let inv_ref = format!("INV-PRJ-{}", chrono::Utc::now().timestamp() % 10000);
                            let total: Decimal = lines.iter().map(|l| l.taxable_amount).sum();
                            for t in &mut app.active_company_mut().tcproject.time_entries {
                                if t.project_id == st.sel_project && t.billable && t.billed_voucher_id.is_none() {
                                    t.billed_voucher_id = Some(inv_ref.clone());
                                }
                            }
                            for c in &mut app.active_company_mut().tcproject.cost_entries {
                                if c.project_id == st.sel_project && c.billable && c.billed_voucher_id.is_none() {
                                    c.billed_voucher_id = Some(inv_ref.clone());
                                }
                            }
                            st.msg = format!("Prepared {} ({} line(s), ₹{} taxable).", inv_ref, lines.len(), total);
                            *dirty = true;
                        }
                    }
                });
            });

            // Editable Time Entries
            ui.add_space(4.0);
            ui.group(|ui| {
                ui.label(RichText::new("Time Entries (Editable)").strong().small());
                let mut del_te: Option<usize> = None;
                for i in 0..app.active_company().tcproject.time_entries.len() {
                    let te = &mut app.active_company_mut().tcproject.time_entries[i];
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(egui::TextEdit::singleline(&mut te.activity_name).desired_width(135.0)).lost_focus() { *dirty = true; }
                        if ui.add(egui::TextEdit::singleline(&mut te.spent_on).desired_width(82.0)).lost_focus() { *dirty = true; }
                        ui.label(RichText::new("h:").small());
                        if dec_edit(ui, &mut te.hours, 44.0) { *dirty = true; }
                        ui.label(RichText::new("₹/h:").small());
                        if dec_edit(ui, &mut te.rate, 58.0) { *dirty = true; }
                        if ui.checkbox(&mut te.billable, "Bill").changed() { *dirty = true; }
                        ui.label(RichText::new(format!("= ₹{}", te.effective_cost())).monospace().small());
                        if let Some(vid) = &te.billed_voucher_id {
                            status_badge(ui, pal, vid, UiTone::Success);
                        }
                        if ui.small_button("🗑").clicked() { del_te = Some(i); }
                    });
                }
                if let Some(di) = del_te {
                    app.active_company_mut().tcproject.time_entries.remove(di);
                    *dirty = true;
                }
            });

            // Editable Budgets & Rates
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                cols[0].group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Project Budgets").strong().small());
                        if ui.small_button("+ Budget").clicked() {
                            app.active_company_mut().tcproject.budgets.push(ProjectBudget {
                                id: crate::models::next_unique_id("bgt"),
                                project_id: st.sel_project.clone(),
                                name: "New Budget".into(),
                                base_amount: Decimal::from(10000),
                                ..Default::default()
                            });
                            *dirty = true;
                        }
                    });
                    for i in 0..app.active_company().tcproject.budgets.len() {
                        let b = &mut app.active_company_mut().tcproject.budgets[i];
                        ui.horizontal(|ui| {
                            if ui.add(egui::TextEdit::singleline(&mut b.name).desired_width(120.0)).lost_focus() { *dirty = true; }
                            ui.label(RichText::new("Base ₹:").small());
                            if dec_edit(ui, &mut b.base_amount, 70.0) { *dirty = true; }
                        });
                    }
                });
                cols[1].group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Effective Hourly Rates").strong().small());
                        if ui.small_button("+ Rate").clicked() {
                            app.active_company_mut().tcproject.hourly_rates.push(HourlyRate {
                                id: crate::models::next_unique_id("hr"),
                                employee_id: "emp_1".into(),
                                project_id: Some(st.sel_project.clone()),
                                valid_from: today.clone(),
                                rate_per_hour: Decimal::from(1500),
                            });
                            *dirty = true;
                        }
                    });
                    for i in 0..app.active_company().tcproject.hourly_rates.len() {
                        let r = &mut app.active_company_mut().tcproject.hourly_rates[i];
                        ui.horizontal(|ui| {
                            if ui.add(egui::TextEdit::singleline(&mut r.employee_id).desired_width(68.0)).lost_focus() { *dirty = true; }
                            if ui.add(egui::TextEdit::singleline(&mut r.valid_from).desired_width(82.0)).lost_focus() { *dirty = true; }
                            if dec_edit(ui, &mut r.rate_per_hour, 60.0) { *dirty = true; }
                        });
                    }
                });
            });
        });
    }
}
