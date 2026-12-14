//! Phase 7 Projects, Timesheets, Team Calendar, Helpdesk & Field Service Screens:
//! ProjectKanban, TimesheetGrid, TeamCalendar, HelpdeskTickets, FieldServiceBoard.

use super::TCraftApp;
use crate::models::{next_unique_id, Decimal, DrCr, Voucher, VoucherLedgerEntry, VoucherType};
use crate::ui_engine::{
    data_table, drag_decimal, empty_state_card, kanban_board, kpi_card, primary_button,
    status_badge, KanbanAction, KanbanCard, KanbanColumn, TableColumn, UiPalette, UiTone,
};
use eframe::egui::{self, Context, RichText, Ui};
use tcraft_projects::{
    compute_project_profitability, evaluate_ticket_sla, CalendarEvent, TicketSlaStatus,
    TimesheetEntry,
};

impl TCraftApp {
    pub fn draw_project_kanban(&mut self, _ctx: &Context, ui: &mut Ui) {
        let mut dirty = false;
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let sel_proj_key = egui::Id::new("prj_sel_id");
        let prof_tab_key = egui::Id::new("prj_show_prof");
        let sel_task_key = egui::Id::new("prj_sel_task");

        let mut sel_proj_id = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(sel_proj_key))
            .unwrap_or_else(|| "proj_1".to_string());
        let mut show_prof = ui.ctx().data_mut(|d| d.get_temp::<bool>(prof_tab_key)).unwrap_or(false);
        let mut sel_task_id = ui.ctx().data_mut(|d| d.get_temp::<String>(sel_task_key)).unwrap_or_default();

        let comp = self.active_company().clone();
        if !comp.projects.iter().any(|p| p.id == sel_proj_id) {
            if let Some(first) = comp.projects.first() {
                sel_proj_id = first.id.clone();
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Projects & Task Kanban").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            for p in &comp.projects {
                if ui.selectable_label(sel_proj_id == p.id, &p.name).clicked() {
                    sel_proj_id = p.id.clone();
                }
            }
            ui.separator();
            ui.checkbox(&mut show_prof, "Profitability Tab");
            if ui.button("+ New Project").clicked() {
                let pid = next_unique_id("proj");
                let n = self.active_company().projects.len() + 1;
                self.active_company_mut().projects.push(tcraft_projects::Project {
                    id: pid.clone(),
                    name: format!("Project #{}", n),
                    customer_partner_id: None,
                    customer_name: "Internal".into(),
                    analytic_account_id: "aa_ops".into(),
                    stages: vec![
                        tcraft_projects::ProjectStage { id: "ps_todo".into(), name: "To Do".into(), seq: 1 },
                        tcraft_projects::ProjectStage { id: "ps_prog".into(), name: "In Progress".into(), seq: 2 },
                        tcraft_projects::ProjectStage { id: "ps_done".into(), name: "Done".into(), seq: 3 },
                    ],
                    milestones: Vec::new(),
                    budget: Decimal::from(100_000),
                    invoiced_revenue: Decimal::ZERO,
                    purchase_bills_cost: Decimal::ZERO,
                });
                sel_proj_id = pid;
                show_prof = false;
                dirty = true;
            }
            if primary_button(ui, &pal, "+ New Task").clicked() {
                let target_proj_id = if let Some(p) = self.active_company().projects.iter().find(|p| p.id == sel_proj_id) {
                    p.id.clone()
                } else if let Some(first) = self.active_company().projects.first() {
                    first.id.clone()
                } else {
                    let pid = next_unique_id("proj");
                    self.active_company_mut().projects.push(tcraft_projects::Project {
                        id: pid.clone(),
                        name: "Project #1".into(),
                        customer_partner_id: None,
                        customer_name: "Internal".into(),
                        analytic_account_id: "aa_ops".into(),
                        stages: vec![
                            tcraft_projects::ProjectStage { id: "ps_todo".into(), name: "To Do".into(), seq: 1 },
                            tcraft_projects::ProjectStage { id: "ps_prog".into(), name: "In Progress".into(), seq: 2 },
                            tcraft_projects::ProjectStage { id: "ps_done".into(), name: "Done".into(), seq: 3 },
                        ],
                        milestones: Vec::new(),
                        budget: Decimal::from(100_000),
                        invoiced_revenue: Decimal::ZERO,
                        purchase_bills_cost: Decimal::ZERO,
                    });
                    pid
                };
                sel_proj_id = target_proj_id.clone();
                let first_stage = self
                    .active_company()
                    .projects
                    .iter()
                    .find(|p| p.id == target_proj_id)
                    .and_then(|p| p.stages.first())
                    .map(|s| s.id.clone())
                    .unwrap_or_else(|| "ps_todo".into());
                let tid = next_unique_id("tsk");
                self.active_company_mut().project_tasks.push(tcraft_projects::ProjectTask {
                    id: tid.clone(),
                    project_id: target_proj_id,
                    parent_task_id: None,
                    title: "New Task".into(),
                    stage_id: first_stage,
                    assignees: vec!["Rohan Sharma".into()],
                    deadline: Some("2026-12-30".into()),
                    priority: tcraft_projects::TaskPriority::Normal,
                    tags: vec!["ERP".into()],
                    planned_hours: Decimal::from(4),
                    effective_hours: Decimal::ZERO,
                    blocked_by_ids: Vec::new(),
                    subtasks_done: 0,
                    subtasks_total: 0,
                });
                sel_task_id = tid;
                show_prof = false;
                dirty = true;
            }
        });
        ui.add_space(6.0);

        if let Some(proj) = comp.projects.iter().find(|p| p.id == sel_proj_id) {
            if show_prof {
                let exp_cost: Decimal = comp.expense_claims.iter().map(|e| e.amount).sum();
                let prof = compute_project_profitability(proj, &comp.timesheet_entries, exp_cost);
                ui.horizontal_wrapped(|ui| {
                    kpi_card(ui, &pal, "Invoiced Revenue", &format!("₹{}", prof.revenue), None, UiTone::Primary);
                    kpi_card(ui, &pal, "Timesheet Cost", &format!("₹{}", prof.timesheet_cost), None, UiTone::Warning);
                    kpi_card(ui, &pal, "Expenses + Bills", &format!("₹{}", prof.expense_cost + prof.purchase_cost), None, UiTone::Neutral);
                    kpi_card(ui, &pal, "Net Profit", &format!("₹{}", prof.net_profit), Some(&format!("{}% Margin", prof.margin_pct)), if prof.net_profit >= Decimal::ZERO { UiTone::Success } else { UiTone::Danger });
                });
            } else {
                let tasks: Vec<_> = comp.project_tasks.iter().filter(|t| t.project_id == proj.id).collect();
                let card_data: Vec<(String, String, String, String, String, UiTone)> = tasks
                    .iter()
                    .map(|t| {
                        let tone = if t.blocked_by_ids.is_empty() { UiTone::Primary } else { UiTone::Warning };
                        (
                            t.id.clone(),
                            t.stage_id.clone(),
                            t.title.clone(),
                            format!("{} • Subtasks {}/{}", t.assignees.join(", "), t.subtasks_done, t.subtasks_total),
                            format!("{}/{}h • Due {}", t.effective_hours, t.planned_hours, t.deadline.as_deref().unwrap_or("-")),
                            tone,
                        )
                    })
                    .collect();
                let totals: Vec<String> = proj
                    .stages
                    .iter()
                    .map(|st| format!("{} tasks", card_data.iter().filter(|c| c.1 == st.id).count()))
                    .collect();
                let cols: Vec<KanbanColumn<'_>> = proj
                    .stages
                    .iter()
                    .enumerate()
                    .map(|(idx, st)| {
                        let cards = card_data
                            .iter()
                            .filter(|c| c.1 == st.id)
                            .map(|c| KanbanCard {
                                id: &c.0,
                                title: &c.2,
                                subtitle: &c.3,
                                value_label: &c.4,
                                badge: Some(("Task", c.5)),
                            })
                            .collect();
                        KanbanColumn { id: &st.id, title: &st.name, total_label: &totals[idx], cards }
                    })
                    .collect();

                if let Some(act) = kanban_board(ui, &pal, "prj_task_kanban", &cols) {
                    match act {
                        KanbanAction::SelectCard(cid) => sel_task_id = cid,
                        KanbanAction::MoveCard { card_id, delta_col } => {
                            if let Some(tsk) = self.active_company_mut().project_tasks.iter_mut().find(|t| t.id == card_id) {
                                let cur = proj.stages.iter().position(|s| s.id == tsk.stage_id).unwrap_or(0);
                                let next = (cur as i32 + delta_col).clamp(0, (proj.stages.len() as i32) - 1) as usize;
                                tsk.stage_id = proj.stages[next].id.clone();
                                dirty = true;
                            }
                        }
                        _ => {}
                    }
                }

                if let Some(t_idx) = self.active_company().project_tasks.iter().position(|t| t.id == sel_task_id) {
                    let all_tasks_ro = self.active_company().project_tasks.clone();
                    let is_blocked = tcraft_projects::is_task_blocked(&all_tasks_ro[t_idx], &all_tasks_ro);
                    let mut delete_task = false;
                    ui.separator();
                    ui.group(|ui| {
                        let t_mut = &mut self.active_company_mut().project_tasks[t_idx];
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Title:");
                            if ui.add(egui::TextEdit::singleline(&mut t_mut.title).desired_width(260.0)).lost_focus() {
                                dirty = true;
                            }
                            if is_blocked {
                                status_badge(ui, &pal, "Blocked by Dependency", UiTone::Warning);
                            }
                            if ui.button("🗑 Delete Task").clicked() {
                                delete_task = true;
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("Priority: {} |", t_mut.priority.label()));
                            ui.label("Planned (h):");
                            if drag_decimal(ui, &mut t_mut.planned_hours, 0.5, 0.0..=1000.0, "").changed() {
                                dirty = true;
                            }
                            ui.label("Effective (h):");
                            if drag_decimal(ui, &mut t_mut.effective_hours, 0.5, 0.0..=1000.0, "").changed() {
                                dirty = true;
                            }
                            ui.label(format!("Tags: {}", t_mut.tags.join(", ")));
                        });
                    });
                    if delete_task {
                        self.active_company_mut().project_tasks.remove(t_idx);
                        sel_task_id.clear();
                        dirty = true;
                    }
                }
            }
        }

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_proj_key, sel_proj_id);
            d.insert_temp(prof_tab_key, show_prof);
            d.insert_temp(sel_task_key, sel_task_id);
        });
    }

    pub fn draw_timesheet_grid(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let timer_key = egui::Id::new("ts_timer_running");
        let add_hrs_key = egui::Id::new("ts_add_hours");
        let msg_key = egui::Id::new("ts_status_msg");

        let mut timer_running = ui.ctx().data_mut(|d| d.get_temp::<bool>(timer_key)).unwrap_or(false);
        let mut add_hours = ui.ctx().data_mut(|d| d.get_temp::<Decimal>(add_hrs_key)).unwrap_or(Decimal::from(2));
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Weekly Timesheet Grid").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if ui.button(if timer_running { "⏹ Stop Timer (+1h)" } else { "▶ Start Timer" }).clicked() {
                if timer_running {
                    self.active_company_mut().timesheet_entries.push(TimesheetEntry {
                        id: next_unique_id("ts"),
                        employee_id: "emp_hr_2".into(),
                        employee_name: "Rohan Sharma".into(),
                        project_id: "proj_1".into(),
                        task_id: "tsk_1".into(),
                        date: "2026-12-12".into(),
                        hours: Decimal::ONE,
                        hourly_cost: Decimal::from(1200),
                        billable: true,
                        linked_so_line_id: None,
                        validated: false,
                        invoiced: false,
                    });
                    msg = "Timer stopped: logged 1.0h to BHEL Plant Automation Rollout.".into();
                    self.persist();
                }
                timer_running = !timer_running;
            }
            if timer_running {
                status_badge(ui, &pal, "Timer Running...", UiTone::Warning);
            }
        });

        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Log Hours:");
            drag_decimal(ui, &mut add_hours, 0.5, 0.5..=24.0, "h");
            if ui.button("+ Add Timesheet Entry").clicked() {
                self.active_company_mut().timesheet_entries.push(TimesheetEntry {
                    id: next_unique_id("ts"),
                    employee_id: "emp_hr_2".into(),
                    employee_name: "Rohan Sharma".into(),
                    project_id: "proj_1".into(),
                    task_id: "tsk_1".into(),
                    date: "2026-12-12".into(),
                    hours: add_hours,
                    hourly_cost: Decimal::from(1200),
                    billable: true,
                    linked_so_line_id: None,
                    validated: true,
                    invoiced: false,
                });
                msg = format!("Logged {}h.", add_hours);
                self.persist();
            }
            if primary_button(ui, &pal, "Invoice Billable Hours").clicked() {
                let comp = self.active_company_mut();
                let mut billable_amt = Decimal::ZERO;
                for ts in &mut comp.timesheet_entries {
                    if ts.billable && !ts.invoiced {
                        billable_amt += ts.hours * ts.hourly_cost;
                        ts.invoiced = true;
                    }
                }
                if billable_amt > Decimal::ZERO {
                    let deb_id = crate::accounting::ensure_ledger_id(comp, "Sundry Debtors", "Sundry Debtors", DrCr::Dr);
                    let rev_id = crate::accounting::ensure_ledger_id(comp, "GST Sales", "Sales Accounts", DrCr::Cr);
                    let mut v = Voucher::new_empty(VoucherType::Sales, "2026-12-12");
                    v.id = next_unique_id("v_ts");
                    v.voucher_number = format!("TS-INV/{:04}", comp.vouchers.len() + 1);
                    v.narration = "Billable Timesheets Invoice".into();
                    v.grand_total = billable_amt;
                    v.entries = vec![
                        VoucherLedgerEntry { ledger_id: deb_id, drcr: DrCr::Dr, amount: billable_amt, cost_centre: String::new() },
                        VoucherLedgerEntry { ledger_id: rev_id, drcr: DrCr::Cr, amount: billable_amt, cost_centre: String::new() },
                    ];
                    comp.vouchers.push(v);
                    msg = format!("Invoiced ₹{} of billable timesheet hours!", billable_amt);
                    self.persist();
                } else {
                    msg = "No uninvoiced billable hours remaining.".into();
                }
            }
            if ui.button("Batch Bill Timesheets -> SO").clicked() {
                let proj_id = self.active_company().projects.first().map(|p| p.id.clone()).unwrap_or_default();
                let billed = tcraft_projects::bill_timesheets_to_so_lines(
                    &mut self.active_company_mut().timesheet_entries,
                    &proj_id,
                    "so_batch",
                    Decimal::from(1500),
                );
                msg = if billed.is_empty() {
                    "No validated unbilled timesheets for project.".into()
                } else {
                    let tot: Decimal = billed.iter().map(|(_, _, amt)| *amt).sum();
                    self.persist();
                    format!("Billed {} task group(s) totaling ₹{} (double-billing locked).", billed.len(), tot)
                };
            }
        });

        ui.add_space(8.0);
        let entries = &self.active_company().timesheet_entries;
        let cols = vec![
            TableColumn { header: "Date", numeric: false, width: 95.0 },
            TableColumn { header: "Employee", numeric: false, width: 140.0 },
            TableColumn { header: "Project", numeric: false, width: 110.0 },
            TableColumn { header: "Hours", numeric: true, width: 70.0 },
            TableColumn { header: "Billable", numeric: false, width: 75.0 },
            TableColumn { header: "Invoiced", numeric: false, width: 75.0 },
        ];
        let rows: Vec<Vec<String>> = entries
            .iter()
            .map(|t| {
                vec![
                    t.date.clone(),
                    t.employee_name.clone(),
                    t.project_id.clone(),
                    t.hours.to_string(),
                    if t.billable { "Yes".into() } else { "No".into() },
                    if t.invoiced { "Invoiced".into() } else { "Pending".into() },
                ]
            })
            .collect();
        let mut sel = None;
        data_table(ui, &pal, "ts_grid_tbl", &cols, &rows, &mut sel, None);

        ui.ctx().data_mut(|d| {
            d.insert_temp(timer_key, timer_running);
            d.insert_temp(add_hrs_key, add_hours);
            d.insert_temp(msg_key, msg);
        });
    }

    pub fn draw_team_calendar(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let f_my_key = egui::Id::new("cal_f_my");
        let f_lv_key = egui::Id::new("cal_f_lv");
        let f_mt_key = egui::Id::new("cal_f_mt");

        let mut f_my = ui.ctx().data_mut(|d| d.get_temp::<bool>(f_my_key)).unwrap_or(true);
        let mut f_lv = ui.ctx().data_mut(|d| d.get_temp::<bool>(f_lv_key)).unwrap_or(true);
        let mut f_mt = ui.ctx().data_mut(|d| d.get_temp::<bool>(f_mt_key)).unwrap_or(true);

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Team Calendar & To-Do").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            ui.checkbox(&mut f_my, "My Events");
            ui.checkbox(&mut f_lv, "Team Leaves");
            ui.checkbox(&mut f_mt, "Maintenance Schedules");
            if primary_button(ui, &pal, "+ Add Event").clicked() {
                self.active_company_mut().calendar_events.push(CalendarEvent {
                    id: next_unique_id("evt"),
                    title: "Client Review Call".into(),
                    date: "2026-12-19".into(),
                    start_time: "15:00".into(),
                    end_time: "16:00".into(),
                    rrule: None,
                    attendees: vec!["Vikramaditya Rao".into()],
                    reminder_mins: 15,
                    category: "My Events".into(),
                });
                f_my = true;
                self.persist();
            }
        });
        ui.add_space(6.0);

        let comp = self.active_company().clone();
        let cal_key = egui::Id::new("proj_visual_cal_state");
        let erp_tokens = tcraft_erp_ui::ErpDesignTokens::from_host(
            self.ws.theme.dark_mode,
            self.ws.theme.content_scale,
        );
        let mut cal_state = ui
            .ctx()
            .data_mut(|d| d.get_temp::<tcraft_erp_ui::CalendarViewState>(cal_key))
            .unwrap_or_else(|| tcraft_erp_ui::CalendarViewState {
                year: 2026,
                month: 12,
                selected_day: chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(),
                granularity: "Month".to_string(),
                show_sidebar: true,
                stage_filters: vec![
                    ("My Events".to_string(), f_my),
                    ("Team Leaves".to_string(), f_lv),
                    ("Maintenance".to_string(), f_mt),
                ],
            });
        let mut cal_events: Vec<tcraft_erp_ui::CalendarEventItem> = Vec::new();
        for e in &comp.calendar_events {
            if let Ok(dt) = chrono::NaiveDate::parse_from_str(&e.date, "%Y-%m-%d") {
                cal_events.push(tcraft_erp_ui::CalendarEventItem {
                    id: e.id.clone(),
                    date: dt,
                    title: format!("📅 {}", e.title),
                    stage: "My Events".to_string(),
                });
            }
        }
        for l in &comp.leave_requests {
            if let Ok(dt) = chrono::NaiveDate::parse_from_str(&l.date_from, "%Y-%m-%d") {
                cal_events.push(tcraft_erp_ui::CalendarEventItem {
                    id: l.id.clone(),
                    date: dt,
                    title: format!("🌴 {}", l.employee_name),
                    stage: "Team Leaves".to_string(),
                });
            }
        }
        for m in &comp.maintenance_requests {
            if let Ok(dt) = chrono::NaiveDate::parse_from_str(&m.scheduled_date, "%Y-%m-%d") {
                cal_events.push(tcraft_erp_ui::CalendarEventItem {
                    id: m.id.clone(),
                    date: dt,
                    title: format!("🔧 {}", m.title),
                    stage: "Maintenance".to_string(),
                });
            }
        }
        let _clicked_ev = tcraft_erp_ui::erp_calendar_view(ui, &erp_tokens, &mut cal_state, &cal_events);
        ui.ctx().data_mut(|d| d.insert_temp(cal_key, cal_state));
        ui.add_space(8.0);

        ui.columns(2, |cols| {
            cols[0].group(|ui| {
                ui.label(RichText::new("Upcoming Schedule").strong());
                ui.separator();
                if f_my {
                    for e in &comp.calendar_events {
                        ui.label(format!("📅 {} ({}-{}) — {}", e.date, e.start_time, e.end_time, e.title));
                    }
                }
                if f_lv {
                    for l in &comp.leave_requests {
                        ui.label(format!("🌴 {} to {} — {} ({})", l.date_from, l.date_to, l.employee_name, l.leave_type_name));
                    }
                }
                if f_mt {
                    for m in &comp.maintenance_requests {
                        ui.label(format!("🔧 {} — {} ({})", m.scheduled_date, m.title, m.equipment_name));
                    }
                }
            });

            cols[1].group(|ui| {
                ui.label(RichText::new("Personal To-Do Checklist").strong());
                ui.separator();
                let mut todo_dirty = false;
                let todos = &mut self.active_company_mut().todo_items;
                for td in todos.iter_mut() {
                    if ui.checkbox(&mut td.done, format!("{} (Due: {})", td.title, td.due_date.as_deref().unwrap_or("-"))).changed() {
                        todo_dirty = true;
                    }
                }
                if todo_dirty {
                    self.persist();
                }
            });
        });

        ui.ctx().data_mut(|d| {
            d.insert_temp(f_my_key, f_my);
            d.insert_temp(f_lv_key, f_lv);
            d.insert_temp(f_mt_key, f_mt);
        });
    }

    pub fn draw_helpdesk_tickets(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Helpdesk Tickets & SLA Monitor").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New Ticket").clicked() {
                let num = format!("TKT/{:04}", self.active_company().helpdesk_tickets.len() + 1);
                self.active_company_mut().helpdesk_tickets.push(tcraft_projects::HelpdeskTicket {
                    id: next_unique_id("tkt"),
                    number: num,
                    title: "New Support Ticket".into(),
                    customer_name: "Customer".into(),
                    priority: tcraft_projects::TaskPriority::Normal,
                    stage: "New".into(),
                    sla_deadline: "2026-12-13 18:00".into(),
                    hours_remaining: Decimal::from(24),
                    rating: None,
                });
                self.persist();
            }
        });
        ui.add_space(6.0);

        let comp = self.active_company().clone();
        let stages = ["New", "In Progress", "Solved"];
        let card_data: Vec<(String, String, String, String, String, UiTone)> = comp
            .helpdesk_tickets
            .iter()
            .map(|t| {
                let sla = evaluate_ticket_sla(t);
                let (sla_lbl, tone) = match sla {
                    TicketSlaStatus::OnTrack => (format!("SLA {}h", t.hours_remaining), UiTone::Success),
                    TicketSlaStatus::WarningSoon => (format!("SLA <2h ({}h)", t.hours_remaining), UiTone::Warning),
                    TicketSlaStatus::Breached => ("SLA Breached".into(), UiTone::Danger),
                };
                (
                    t.id.clone(),
                    t.stage.clone(),
                    format!("{} — {}", t.number, t.title),
                    format!("{} • {}", t.customer_name, t.priority.label()),
                    sla_lbl,
                    tone,
                )
            })
            .collect();
        let totals: Vec<String> = stages
            .iter()
            .map(|st| format!("{} tickets", card_data.iter().filter(|c| c.1 == *st).count()))
            .collect();
        let cols: Vec<KanbanColumn<'_>> = stages
            .iter()
            .enumerate()
            .map(|(idx, st)| {
                let cards = card_data
                    .iter()
                    .filter(|c| c.1 == *st)
                    .map(|c| KanbanCard {
                        id: &c.0,
                        title: &c.2,
                        subtitle: &c.3,
                        value_label: &c.4,
                        badge: Some((&c.4, c.5)),
                    })
                    .collect();
                KanbanColumn { id: st, title: st, total_label: &totals[idx], cards }
            })
            .collect();

        if let Some(KanbanAction::MoveCard { card_id, delta_col }) =
            kanban_board(ui, &pal, "hd_kanban", &cols)
        {
            if let Some(tk) = self.active_company_mut().helpdesk_tickets.iter_mut().find(|t| t.id == card_id) {
                let cur = stages.iter().position(|s| *s == tk.stage).unwrap_or(0);
                let next = (cur as i32 + delta_col).clamp(0, 2) as usize;
                tk.stage = stages[next].to_string();
            }
            self.persist();
        }

        let mut tk_dirty = false;
        let mut del_tk_idx: Option<usize> = None;
        ui.add_space(6.0);
        ui.collapsing("Edit / Delete Helpdesk Tickets", |ui| {
            let tk_len = self.active_company().helpdesk_tickets.len();
            for idx in 0..tk_len {
                let tk = &mut self.active_company_mut().helpdesk_tickets[idx];
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&tk.number).strong());
                    if ui.add(egui::TextEdit::singleline(&mut tk.title).desired_width(220.0)).lost_focus() {
                        tk_dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut tk.customer_name).desired_width(150.0)).lost_focus() {
                        tk_dirty = true;
                    }
                    if ui.button("🗑").on_hover_text("Delete ticket").clicked() {
                        del_tk_idx = Some(idx);
                    }
                });
            }
        });
        if let Some(di) = del_tk_idx {
            self.active_company_mut().helpdesk_tickets.remove(di);
            tk_dirty = true;
        }
        if tk_dirty {
            self.persist();
        }
    }

    pub fn draw_field_service_board(&mut self, _ctx: &Context, ui: &mut Ui) {
        let mut dirty = false;
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Field Service Dispatch Board").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New Service Order").clicked() {
                let num = format!("FSM/{:04}", self.active_company().field_service_orders.len() + 1);
                self.active_company_mut().field_service_orders.push(tcraft_projects::FieldServiceOrder {
                    id: next_unique_id("fsm"),
                    number: num,
                    title: "On-site Installation".into(),
                    customer_name: "Customer".into(),
                    technician_name: "Rohan Sharma".into(),
                    scheduled_date: "2026-12-22".into(),
                    parts_summary: "Standard Kit".into(),
                    customer_signed_by: None,
                    state: "Scheduled".into(),
                });
                dirty = true;
            }
        });
        ui.add_space(6.0);

        let len = self.active_company().field_service_orders.len();
        if len == 0 {
            empty_state_card(ui, &pal, "No Field Service Orders", "Create a field service task to dispatch technicians.", "");
            return;
        }
        let mut del_fs_idx: Option<usize> = None;
        for idx in 0..len {
            let fs = self.active_company().field_service_orders[idx].clone();
            ui.group(|ui| {
                let f_mut = &mut self.active_company_mut().field_service_orders[idx];
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&f_mut.number).strong());
                    if ui.add(egui::TextEdit::singleline(&mut f_mut.title).desired_width(170.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("Tech:");
                    if ui.add(egui::TextEdit::singleline(&mut f_mut.technician_name).desired_width(120.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("Customer:");
                    if ui.add(egui::TextEdit::singleline(&mut f_mut.customer_name).desired_width(130.0)).lost_focus() {
                        dirty = true;
                    }
                    status_badge(ui, &pal, &f_mut.state, if f_mut.state == "Signed" { UiTone::Success } else { UiTone::Primary });
                    if f_mut.customer_signed_by.is_none() && primary_button(ui, &pal, "Capture Customer Sign-Off").clicked() {
                        f_mut.customer_signed_by = Some(fs.customer_name);
                        f_mut.state = "Signed".into();
                        dirty = true;
                    }
                    if ui.button("🗑").on_hover_text("Delete service order").clicked() {
                        del_fs_idx = Some(idx);
                    }
                });
            });
        }
        if let Some(di) = del_fs_idx {
            self.active_company_mut().field_service_orders.remove(di);
            dirty = true;
        }
        if dirty {
            self.persist();
        }
    }
}
