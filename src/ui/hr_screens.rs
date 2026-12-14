//! Phase 6 Human Resources & Workforce Screens:
//! OrgChart, RecruitmentBoard, TimeOffCalendar, AttendanceKiosk, ExpenseClaims, FleetContracts.

use super::TCraftApp;
use crate::models::{next_unique_id, Decimal, DrCr, Voucher, VoucherLedgerEntry, VoucherType};
use crate::ui_engine::{
    data_table, drag_decimal, empty_state_card, kanban_board, kpi_card, primary_button,
    status_badge, KanbanAction, KanbanCard, KanbanColumn, TableColumn, UiPalette, UiTone,
};
use eframe::egui::{self, Context, RichText, Ui};
use tcraft_hr::{
    check_vehicle_contract_expiry, compute_payslip, hire_applicant_to_employee,
    kiosk_punch_in_out, mask_private_field, remaining_leave_balance, validate_leave_overlap,
    ApplicantStage, ContractExpiryAlert, ExpenseState, LeaveRequest, LeaveState, PunchMode,
};

impl TCraftApp {
    pub fn draw_org_chart(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let sel_emp_key = egui::Id::new("hr_sel_emp");
        let hr_role_key = egui::Id::new("hr_is_admin_view");
        let slip_msg_key = egui::Id::new("hr_slip_msg");

        let mut sel_emp_id = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(sel_emp_key))
            .unwrap_or_else(|| "emp_hr_1".to_string());
        let mut is_hr_admin = ui.ctx().data_mut(|d| d.get_temp::<bool>(hr_role_key)).unwrap_or(false);
        let mut slip_msg = ui.ctx().data_mut(|d| d.get_temp::<String>(slip_msg_key)).unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Organization Chart & Employee Directory").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            ui.checkbox(&mut is_hr_admin, "HR/Admin Role (Unmask PAN/Bank/CTC)");
            if primary_button(ui, &pal, "+ Add Employee").clicked() {
                let comp_mut = self.active_company_mut();
                let dept_id = comp_mut
                    .hr_departments
                    .first()
                    .map(|d| d.id.clone())
                    .unwrap_or_else(|| {
                        let id = "dept_gen".to_string();
                        comp_mut.hr_departments.push(tcraft_hr::HrDepartment {
                            id: id.clone(),
                            name: "General".into(),
                            parent_id: None,
                            manager_id: None,
                        });
                        id
                    });
                let emp_id = next_unique_id("emp");
                let n = comp_mut.hr_employees.len() + 1;
                comp_mut.hr_employees.push(tcraft_hr::HrEmployeeProfile {
                    id: emp_id.clone(),
                    name: format!("New Employee #{}", n),
                    department_id: dept_id,
                    manager_id: None,
                    work_schedule_id: "ws_std_40".into(),
                    skills: vec!["Operations".into()],
                    resume_attachment_id: None,
                    pan_number: "ABCDE1234F".into(),
                    bank_account: "000000001234".into(),
                    monthly_ctc: Decimal::from(50_000),
                    kiosk_pin: format!("{:04}", 1000 + n),
                    badge_code: format!("EMP-{:03}", n),
                });
                sel_emp_id = emp_id;
                slip_msg = format!("Added New Employee #{} (EMP-{:03}).", n, n);
                self.persist();
                ui.ctx().request_repaint();
            }
            if ui.button("+ Add Department").clicked() {
                let comp_mut = self.active_company_mut();
                let n = comp_mut.hr_departments.len() + 1;
                comp_mut.hr_departments.push(tcraft_hr::HrDepartment {
                    id: next_unique_id("dept"),
                    name: format!("Department #{}", n),
                    parent_id: None,
                    manager_id: None,
                });
                slip_msg = format!("Added Department #{}.", n);
                self.persist();
                ui.ctx().request_repaint();
            }
        });
        if !slip_msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &slip_msg, UiTone::Success);
        }
        ui.add_space(6.0);

        let comp = self.active_company().clone();
        ui.columns(2, |cols| {
            cols[0].group(|ui| {
                ui.label(RichText::new("Departments & Reporting Tree").strong());
                ui.separator();
                for dept in &comp.hr_departments {
                    let indent = if dept.parent_id.is_some() { 16.0 } else { 0.0 };
                    ui.horizontal(|ui| {
                        ui.add_space(indent);
                        ui.label(RichText::new(format!("▾ {}", dept.name)).strong());
                    });
                    for emp in comp.hr_employees.iter().filter(|e| e.department_id == dept.id) {
                        ui.horizontal(|ui| {
                            ui.add_space(indent + 18.0);
                            if ui.selectable_label(sel_emp_id == emp.id, format!("👤 {} ({})", emp.name, emp.badge_code)).clicked() {
                                sel_emp_id = emp.id.clone();
                            }
                        });
                    }
                }
            });

            cols[1].group(|ui| {
                let mut emp_dirty = false;
                let mut delete_emp = false;
                if let Some(e_idx) = self.active_company().hr_employees.iter().position(|e| e.id == sel_emp_id) {
                    let emp_ro = self.active_company().hr_employees[e_idx].clone();
                    {
                        let emp_mut = &mut self.active_company_mut().hr_employees[e_idx];
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Name:");
                            if ui.add(egui::TextEdit::singleline(&mut emp_mut.name).desired_width(180.0)).lost_focus() {
                                emp_dirty = true;
                            }
                            ui.label("Badge:");
                            if ui.add(egui::TextEdit::singleline(&mut emp_mut.badge_code).desired_width(85.0)).lost_focus() {
                                emp_dirty = true;
                            }
                            if ui.button("🗑 Delete").on_hover_text("Delete employee").clicked() {
                                delete_emp = true;
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Schedule:");
                            if ui.add(egui::TextEdit::singleline(&mut emp_mut.work_schedule_id).desired_width(110.0)).lost_focus() {
                                emp_dirty = true;
                            }
                            ui.label(format!("Skills: {}", emp_mut.skills.join(", ")));
                        });
                        ui.separator();
                        if is_hr_admin {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("PAN:");
                                if ui.add(egui::TextEdit::singleline(&mut emp_mut.pan_number).desired_width(110.0)).lost_focus() {
                                    emp_dirty = true;
                                }
                                ui.label("Bank A/C:");
                                if ui.add(egui::TextEdit::singleline(&mut emp_mut.bank_account).desired_width(130.0)).lost_focus() {
                                    emp_dirty = true;
                                }
                                ui.label("CTC ₹:");
                                if drag_decimal(ui, &mut emp_mut.monthly_ctc, 500.0, 0.0..=5_000_000.0, "").changed() {
                                    emp_dirty = true;
                                }
                            });
                        } else {
                            ui.label(format!("PAN: {}", mask_private_field(&emp_mut.pan_number, false)));
                            ui.label(format!("Bank A/C: {}", mask_private_field(&emp_mut.bank_account, false)));
                            ui.label("Monthly CTC: ****** (Restricted — toggle HR/Admin Role above)");
                        }
                    }
                    ui.add_space(8.0);
                    if primary_button(ui, &pal, "Run Monthly Payslip").clicked() {
                        let slip = compute_payslip(
                            &emp_ro,
                            "2026-12",
                            Decimal::from(30),
                            Decimal::from(30),
                            &comp.salary_rules,
                        );
                        slip_msg = format!(
                            "Generated Payslip {} — Gross ₹{} | Deductions ₹{} | Net ₹{}",
                            slip.id, slip.gross_pay, slip.total_deductions, slip.net_pay
                        );
                        self.active_company_mut().hr_payslips.push(slip);
                        self.persist();
                    }
                    if delete_emp {
                        self.active_company_mut().hr_employees.remove(e_idx);
                        sel_emp_id = self.active_company().hr_employees.first().map(|e| e.id.clone()).unwrap_or_default();
                        slip_msg = format!("Deleted employee {}.", emp_ro.name);
                        emp_dirty = true;
                    }
                    if emp_dirty {
                        self.persist();
                        ui.ctx().request_repaint();
                    }
                }
            });
        });

        ui.add_space(6.0);
        ui.collapsing("EPF ECR, ESIC, State PT & New-Regime IT Preview", |ui| {
            if let Some(emp) = comp.hr_employees.iter().find(|e| e.id == sel_emp_id) {
                let epf_line = tcraft_acct_parity::format_epf_ecr_line(&tcraft_acct_parity::EpfEcrRow {
                    uan: "100123456789".into(),
                    member_name: emp.name.clone(),
                    gross_wages: emp.monthly_ctc,
                    epf_wages: (emp.monthly_ctc * Decimal::new(50, 2)).round_dp(0),
                    ncp_days: 0,
                });
                let (esi_ee, esi_er) = tcraft_acct_parity::compute_esi_contribution(emp.monthly_ctc);
                let pt = tcraft_acct_parity::compute_professional_tax("KA", emp.monthly_ctc, 12);
                let annual_it = tcraft_acct_parity::compute_annual_tax_new_regime(emp.monthly_ctc * Decimal::from(12));
                ui.label(RichText::new(format!("EPF ECR: {epf_line}")).monospace().small());
                ui.label(format!("ESIC (EE / ER): ₹{esi_ee} / ₹{esi_er}  |  PT (KA): ₹{pt}  |  Annual New-Regime Tax: ₹{annual_it}"));
            }
        });

        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_emp_key, sel_emp_id);
            d.insert_temp(hr_role_key, is_hr_admin);
            d.insert_temp(slip_msg_key, slip_msg);
        });
    }

    pub fn draw_recruitment_board(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let msg_key = egui::Id::new("hr_rec_msg");
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Recruitment Pipeline").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New Applicant").clicked() {
                let n = self.active_company().applicants.len() + 1;
                self.active_company_mut().applicants.push(tcraft_hr::Applicant {
                    id: next_unique_id("app"),
                    job_id: "job_1".into(),
                    name: format!("New Candidate #{}", n),
                    email: format!("candidate{}@example.in", n),
                    phone: "+91-9800000000".into(),
                    stage: tcraft_hr::ApplicantStage::New,
                    rating: 3,
                    resume_id: None,
                    expected_salary: Decimal::from(50_000),
                    interview_date: None,
                    hired_employee_id: None,
                });
                msg = format!("Added New Candidate #{} (Stage: New).", n);
                self.persist();
                ui.ctx().request_repaint();
            }
        });
        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }
        ui.add_space(6.0);

        let comp = self.active_company().clone();
        let stages = [
            ("New", ApplicantStage::New),
            ("Screening", ApplicantStage::InitialQualification),
            ("Interview", ApplicantStage::FirstInterview),
            ("Offer", ApplicantStage::ContractProposal),
            ("Hired", ApplicantStage::Hired),
        ];
        let card_data: Vec<(String, ApplicantStage, String, String, String)> = comp
            .applicants
            .iter()
            .map(|a| {
                let stars = "★".repeat(a.rating.min(5) as usize);
                (
                    a.id.clone(),
                    a.stage,
                    a.name.clone(),
                    format!("{} • {}", stars, a.email),
                    format!("Exp: ₹{}", a.expected_salary),
                )
            })
            .collect();
        let totals: Vec<String> = stages
            .iter()
            .map(|(_, st)| format!("{} candidates", card_data.iter().filter(|c| c.1 == *st).count()))
            .collect();
        let cols: Vec<KanbanColumn<'_>> = stages
            .iter()
            .enumerate()
            .map(|(idx, (title, st))| {
                let cards = card_data
                    .iter()
                    .filter(|c| c.1 == *st)
                    .map(|c| KanbanCard {
                        id: &c.0,
                        title: &c.2,
                        subtitle: &c.3,
                        value_label: &c.4,
                        badge: Some((c.1.label(), UiTone::Primary)),
                    })
                    .collect();
                KanbanColumn { id: title, title, total_label: &totals[idx], cards }
            })
            .collect();

        if let Some(KanbanAction::MoveCard { card_id, delta_col }) =
            kanban_board(ui, &pal, "hr_rec_kanban", &cols)
        {
            if let Some(app) = self.active_company_mut().applicants.iter_mut().find(|a| a.id == card_id) {
                let cur = stages.iter().position(|(_, s)| *s == app.stage).unwrap_or(0);
                let next = (cur as i32 + delta_col).clamp(0, (stages.len() as i32) - 1) as usize;
                app.stage = stages[next].1;
            }
            self.persist();
        }

        ui.separator();
        ui.label(RichText::new("Edit Applicants / Convert to Employee").strong());
        let mut app_dirty = false;
        let mut del_app_idx: Option<usize> = None;
        for idx in 0..self.active_company().applicants.len() {
            let hired = self.active_company().applicants[idx].hired_employee_id.is_some();
            if !hired {
                let stage_lbl = self.active_company().applicants[idx].stage.label();
                ui.horizontal_wrapped(|ui| {
                    let app_mut = &mut self.active_company_mut().applicants[idx];
                    if ui.add(egui::TextEdit::singleline(&mut app_mut.name).desired_width(150.0)).lost_focus() {
                        app_dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut app_mut.phone).desired_width(125.0)).lost_focus() {
                        app_dirty = true;
                    }
                    ui.label(format!("({})", stage_lbl));
                    if primary_button(ui, &pal, "Hire -> Convert to Employee").clicked() {
                        let new_id = next_unique_id("emp");
                        let comp_mut = self.active_company_mut();
                        let emp = hire_applicant_to_employee(&mut comp_mut.applicants[idx], "dept_eng", &new_id);
                        msg = format!("Hired {} as Employee {}!", emp.name, emp.id);
                        comp_mut.hr_employees.push(emp);
                        app_dirty = true;
                    }
                    if ui.button("🗑").on_hover_text("Delete applicant").clicked() {
                        del_app_idx = Some(idx);
                    }
                });
            }
        }
        if let Some(di) = del_app_idx {
            self.active_company_mut().applicants.remove(di);
            app_dirty = true;
        }
        if app_dirty {
            self.persist();
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(msg_key, msg);
        });
    }

    pub fn draw_time_off_calendar(&mut self, _ctx: &Context, ui: &mut Ui) {
        let mut dirty = false;
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let msg_key = egui::Id::new("hr_leave_msg");
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        let comp = self.active_company().clone();
        let bal = remaining_leave_balance(&comp.leave_allocations, "emp_hr_2", "lt_pl");
        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Time Off & Leave Calendar").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            status_badge(ui, &pal, &format!("Rohan Sharma Balance: {} days", bal), UiTone::Primary);
            ui.add_space(8.0);
            if primary_button(ui, &pal, "+ Request 1-Day Leave").clicked() {
                let existing = self.active_company().leave_requests.clone();
                let (emp_id, emp_name) = self
                    .active_company()
                    .hr_employees
                    .first()
                    .map(|e| (e.id.clone(), e.name.clone()))
                    .unwrap_or_else(|| ("emp_hr_2".into(), "Rohan Sharma".into()));
                let mut chosen_date = "2026-12-30".to_string();
                for day in 1..=28u32 {
                    let cand = format!("2027-01-{:02}", day);
                    let probe = LeaveRequest {
                        id: "probe".into(),
                        employee_id: emp_id.clone(),
                        employee_name: emp_name.clone(),
                        leave_type_id: "lt_pl".into(),
                        leave_type_name: "Privilege Leave".into(),
                        date_from: cand.clone(),
                        date_to: cand.clone(),
                        days: Decimal::ONE,
                        state: LeaveState::Submitted,
                        reason: "Personal".into(),
                    };
                    if validate_leave_overlap(&probe, &existing).is_ok() {
                        let first_probe = LeaveRequest {
                            date_from: chosen_date.clone(),
                            date_to: chosen_date.clone(),
                            ..probe
                        };
                        if validate_leave_overlap(&first_probe, &existing).is_err() {
                            chosen_date = cand;
                        }
                        break;
                    }
                }
                let req = LeaveRequest {
                    id: next_unique_id("lr"),
                    employee_id: emp_id,
                    employee_name: emp_name,
                    leave_type_id: "lt_pl".into(),
                    leave_type_name: "Privilege Leave".into(),
                    date_from: chosen_date.clone(),
                    date_to: chosen_date.clone(),
                    days: Decimal::ONE,
                    state: LeaveState::Submitted,
                    reason: "Personal".into(),
                };
                match validate_leave_overlap(&req, &self.active_company().leave_requests) {
                    Ok(()) => {
                        self.active_company_mut().leave_requests.push(req);
                        self.persist();
                        msg = format!("Submitted leave request for {}.", chosen_date);
                        ui.ctx().request_repaint();
                    }
                    Err(e) => msg = e,
                }
            }
        });
        ui.add_space(6.0);
        let hr_cal_key = egui::Id::new("hr_leave_visual_cal");
        let erp_tokens = tcraft_erp_ui::ErpDesignTokens::from_host(
            self.ws.theme.dark_mode,
            self.ws.theme.content_scale,
        );
        let mut cal_state = ui
            .ctx()
            .data_mut(|d| d.get_temp::<tcraft_erp_ui::CalendarViewState>(hr_cal_key))
            .unwrap_or_else(|| tcraft_erp_ui::CalendarViewState {
                year: 2026,
                month: 12,
                selected_day: chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap(),
                granularity: "Month".to_string(),
                show_sidebar: true,
                stage_filters: vec![
                    ("Submitted".to_string(), true),
                    ("Approved".to_string(), true),
                    ("Refused".to_string(), true),
                ],
            });
        let leave_events: Vec<tcraft_erp_ui::CalendarEventItem> = comp
            .leave_requests
            .iter()
            .filter_map(|l| {
                chrono::NaiveDate::parse_from_str(&l.date_from, "%Y-%m-%d").ok().map(|dt| {
                    tcraft_erp_ui::CalendarEventItem {
                        id: l.id.clone(),
                        date: dt,
                        title: format!("🌴 {} ({})", l.employee_name, l.leave_type_name),
                        stage: l.state.label().to_string(),
                    }
                })
            })
            .collect();
        let _clicked_lr = tcraft_erp_ui::erp_calendar_view(ui, &erp_tokens, &mut cal_state, &leave_events);
        ui.ctx().data_mut(|d| d.insert_temp(hr_cal_key, cal_state));

        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.label(RichText::new("Public Holidays").strong());
            for h in &comp.public_holidays {
                ui.label(format!("• {} — {}", h.date, h.name));
            }
        });

        ui.add_space(6.0);
        let mut delete_lr_idx: Option<usize> = None;
        for idx in 0..comp.leave_requests.len() {
            let lr_state = comp.leave_requests[idx].state;
            let emp_name = comp.leave_requests[idx].employee_name.clone();
            let lt_name = comp.leave_requests[idx].leave_type_name.clone();
            ui.group(|ui| {
                ui.horizontal_wrapped(|ui| {
                    let lr_mut = &mut self.active_company_mut().leave_requests[idx];
                    ui.label(RichText::new(format!("{} — {}", emp_name, lt_name)).strong());
                    if ui.add(egui::TextEdit::singleline(&mut lr_mut.date_from).desired_width(92.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("to");
                    if ui.add(egui::TextEdit::singleline(&mut lr_mut.date_to).desired_width(92.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("Days:");
                    if drag_decimal(ui, &mut lr_mut.days, 0.5, 0.5..=60.0, "").changed() {
                        dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut lr_mut.reason).desired_width(180.0)).lost_focus() {
                        dirty = true;
                    }
                    status_badge(
                        ui,
                        &pal,
                        lr_state.label(),
                        match lr_state {
                            LeaveState::HrApproved => UiTone::Success,
                            LeaveState::Refused => UiTone::Danger,
                            _ => UiTone::Warning,
                        },
                    );
                    if lr_state == LeaveState::Submitted {
                        if primary_button(ui, &pal, "Approve").clicked() {
                            lr_mut.state = LeaveState::HrApproved;
                            msg = format!("Approved leave for {}.", emp_name);
                            dirty = true;
                        }
                        if ui.button("Refuse").clicked() {
                            lr_mut.state = LeaveState::Refused;
                            dirty = true;
                        }
                    }
                    if ui.button("🗑").on_hover_text("Delete leave request").clicked() {
                        delete_lr_idx = Some(idx);
                    }
                });
            });
        }
        if let Some(d_idx) = delete_lr_idx {
            self.active_company_mut().leave_requests.remove(d_idx);
            dirty = true;
        }
        if dirty {
            self.persist();
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(msg_key, msg);
        });
    }

    pub fn draw_attendance_kiosk(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let pin_key = egui::Id::new("hr_kiosk_pin");
        let banner_key = egui::Id::new("hr_kiosk_banner");

        let mut pin_input = ui.ctx().data_mut(|d| d.get_temp::<String>(pin_key)).unwrap_or_default();
        let mut banner = ui.ctx().data_mut(|d| d.get_temp::<String>(banner_key)).unwrap_or_default();

        ui.heading(RichText::new("Attendance Kiosk (PIN / Badge)").size(pal.heading_font_size).strong());
        ui.add_space(8.0);

        if !banner.is_empty() {
            status_badge(ui, &pal, &banner, UiTone::Success);
            ui.add_space(6.0);
        }

        let emps = self.active_company().hr_employees.clone();
        ui.group(|ui| {
            ui.label(RichText::new("Tap Employee Badge or Enter Kiosk PIN (1001 / 2002)").strong());
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for emp in &emps {
                    let btn = egui::Button::new(RichText::new(format!("{}\n{}", emp.name, emp.badge_code)).size(15.0))
                        .min_size(egui::vec2(170.0, 56.0));
                    if ui.add(btn).clicked() {
                        banner = kiosk_punch_in_out(
                            &mut self.active_company_mut().attendance_punches,
                            emp,
                            "2026-12-12",
                            "09:30",
                            PunchMode::Badge,
                        );
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut pin_input).password(true).hint_text("Enter 4-digit PIN"));
                let pin_btn = egui::Button::new("Check In / Out by PIN").min_size(egui::vec2(160.0, 48.0));
                if ui.add(pin_btn).clicked() {
                    if let Some(emp) = emps.iter().find(|e| e.kiosk_pin == pin_input.trim()) {
                        banner = kiosk_punch_in_out(
                            &mut self.active_company_mut().attendance_punches,
                            emp,
                            "2026-12-12",
                            "18:00",
                            PunchMode::KioskPin,
                        );
                        self.persist();
                    } else {
                        banner = "Invalid Kiosk PIN.".to_string();
                    }
                    pin_input.clear();
                }
            });
        });

        ui.add_space(8.0);
        let punches = &self.active_company().attendance_punches;
        if !punches.is_empty() {
            let cols = vec![
                TableColumn { header: "Employee", numeric: false, width: 160.0 },
                TableColumn { header: "Date", numeric: false, width: 95.0 },
                TableColumn { header: "In", numeric: false, width: 70.0 },
                TableColumn { header: "Out", numeric: false, width: 70.0 },
                TableColumn { header: "Worked (h)", numeric: true, width: 85.0 },
            ];
            let rows: Vec<Vec<String>> = punches
                .iter()
                .map(|p| {
                    vec![
                        p.employee_name.clone(),
                        p.date.clone(),
                        p.check_in.clone(),
                        p.check_out.clone().unwrap_or_else(|| "-".into()),
                        p.worked_hours.to_string(),
                    ]
                })
                .collect();
            let mut sel = None;
            data_table(ui, &pal, "kiosk_punches_tbl", &cols, &rows, &mut sel, None);
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(pin_key, pin_input);
            d.insert_temp(banner_key, banner);
        });
    }

    pub fn draw_expense_claims(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let sel_key = egui::Id::new("hr_exp_sel");
        let mut sel_row = ui.ctx().data_mut(|d| d.get_temp::<Option<usize>>(sel_key)).unwrap_or(Some(0));

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Employee Expense Claims").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New Expense Claim").clicked() {
                let comp = self.active_company_mut();
                let (emp_id, emp_name) = comp
                    .hr_employees
                    .first()
                    .map(|e| (e.id.clone(), e.name.clone()))
                    .unwrap_or_else(|| ("emp_hr_1".into(), "Employee".into()));
                comp.expense_claims.push(tcraft_hr::ExpenseClaim {
                    id: next_unique_id("exp"),
                    employee_id: emp_id,
                    employee_name: emp_name,
                    date: "2026-12-12".into(),
                    category: "Travel & Lodging".into(),
                    description: "New expense claim".into(),
                    amount: Decimal::from(1000),
                    tax_amount: Decimal::from(50),
                    analytic_account: "Operations".into(),
                    receipt_path: None,
                    state: ExpenseState::Submitted,
                    voucher_id: None,
                });
                sel_row = Some(self.active_company().expense_claims.len() - 1);
                ui.ctx().data_mut(|d| d.insert_temp(sel_key, sel_row));
                self.persist();
                ui.ctx().request_repaint();
            }
        });
        ui.add_space(6.0);

        let claims = self.active_company().expense_claims.clone();
        if claims.is_empty() {
            empty_state_card(ui, &pal, "No Expense Claims", "No employee expense claims submitted yet.", "");
            return;
        }

        ui.columns(2, |cols| {
            cols[0].group(|ui| {
                let table_cols = vec![
                    TableColumn { header: "Employee", numeric: false, width: 120.0 },
                    TableColumn { header: "Category", numeric: false, width: 110.0 },
                    TableColumn { header: "Amount", numeric: true, width: 80.0 },
                    TableColumn { header: "State", numeric: false, width: 90.0 },
                ];
                let rows: Vec<Vec<String>> = claims
                    .iter()
                    .map(|c| {
                        vec![
                            c.employee_name.clone(),
                            c.category.clone(),
                            format!("₹{}", c.amount),
                            c.state.label().to_string(),
                        ]
                    })
                    .collect();
                data_table(ui, &pal, "hr_exp_tbl", &table_cols, &rows, &mut sel_row, None);
            });

            cols[1].group(|ui| {
                if let Some(idx) = sel_row.filter(|&i| i < claims.len()) {
                    let c = &claims[idx];
                    ui.label(RichText::new(&c.description).size(15.0).strong());
                    ui.label(format!("Employee: {} | Date: {}", c.employee_name, c.date));
                    ui.label(format!("Analytic: {} | Amount: ₹{} (Tax ₹{})", c.analytic_account, c.amount, c.tax_amount));
                    status_badge(ui, &pal, c.state.label(), UiTone::Primary);
                    ui.add_space(8.0);
                    let mut exp_dirty = false;
                    ui.horizontal(|ui| {
                        let c_mut = &mut self.active_company_mut().expense_claims[idx];
                        if ui.add(egui::TextEdit::singleline(&mut c_mut.description).desired_width(220.0)).lost_focus() {
                            exp_dirty = true;
                        }
                        if drag_decimal(ui, &mut c_mut.amount, 50.0, 0.0..=1_000_000.0, "₹").changed() {
                            exp_dirty = true;
                        }
                    });
                    if exp_dirty {
                        self.persist();
                    }
                    ui.horizontal(|ui| {
                        if c.state == ExpenseState::Submitted && primary_button(ui, &pal, "Approve & Post GL").clicked() {
                            let comp = self.active_company_mut();
                            let exp_id = crate::accounting::ensure_ledger_id(comp, &c.category, "Indirect Expenses", DrCr::Dr);
                            let pay_id = crate::accounting::ensure_ledger_id(comp, "Employee Reimbursements Payable", "Current Liabilities", DrCr::Cr);
                            let vid = next_unique_id("v_exp");
                            let mut v = Voucher::new_empty(VoucherType::Journal, &c.date);
                            v.id = vid.clone();
                            v.voucher_number = format!("EXP/{:04}", comp.vouchers.len() + 1);
                            v.narration = format!("Expense Claim: {} ({})", c.description, c.employee_name);
                            v.grand_total = c.amount + c.tax_amount;
                            v.entries = vec![
                                VoucherLedgerEntry { ledger_id: exp_id, drcr: DrCr::Dr, amount: c.amount + c.tax_amount, cost_centre: c.analytic_account.clone() },
                                VoucherLedgerEntry { ledger_id: pay_id, drcr: DrCr::Cr, amount: c.amount + c.tax_amount, cost_centre: String::new() },
                            ];
                            comp.vouchers.push(v);
                            comp.expense_claims[idx].state = ExpenseState::Posted;
                            comp.expense_claims[idx].voucher_id = Some(vid);
                            self.persist();
                        }
                        if c.state == ExpenseState::Submitted && ui.button("Refuse").clicked() {
                            self.active_company_mut().expense_claims[idx].state = ExpenseState::Refused;
                            self.persist();
                        }
                        if ui.button("🗑 Delete").clicked() {
                            self.active_company_mut().expense_claims.remove(idx);
                            sel_row = None;
                            self.persist();
                        }
                    });
                }
            });
        });

        ui.ctx().data_mut(|d| {
            d.insert_temp(sel_key, sel_row);
        });
    }

    pub fn draw_fleet_contracts(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("Fleet Contracts & Insurance Alerts").size(pal.heading_font_size).strong());
        ui.add_space(6.0);

        let mut dirty = false;
        let len = self.active_company().vehicle_contracts.len();
        ui.horizontal_wrapped(|ui| {
            kpi_card(ui, &pal, "Tracked Vehicles", &len.to_string(), None, UiTone::Primary);
            if primary_button(ui, &pal, "+ Add Vehicle Contract").clicked() {
                self.active_company_mut().vehicle_contracts.push(tcraft_hr::VehicleContract {
                    id: next_unique_id("vc"),
                    vehicle_name: "New Fleet Vehicle".into(),
                    plate_no: "MH-12-XX-0001".into(),
                    contract_type: "Insurance".into(),
                    insurer_or_lessor: "Insurer".into(),
                    expiry_date: "2027-03-31".into(),
                    monthly_cost: Decimal::from(2500),
                    odometer_km: 1000,
                });
                dirty = true;
                ui.ctx().request_repaint();
            }
        });
        ui.add_space(6.0);

        let mut del_idx: Option<usize> = None;
        for idx in 0..self.active_company().vehicle_contracts.len() {
            let alert = check_vehicle_contract_expiry(&self.active_company().vehicle_contracts[idx], "2026-12-12");
            let (lbl, tone) = match alert {
                ContractExpiryAlert::Valid => ("Valid", UiTone::Success),
                ContractExpiryAlert::ExpiringSoon => ("Expiring in 30d", UiTone::Warning),
                ContractExpiryAlert::Expired => ("Expired", UiTone::Danger),
            };
            ui.group(|ui| {
                let vc = &mut self.active_company_mut().vehicle_contracts[idx];
                ui.horizontal_wrapped(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut vc.vehicle_name).desired_width(170.0)).lost_focus() {
                        dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut vc.plate_no).desired_width(110.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("Exp:");
                    if ui.add(egui::TextEdit::singleline(&mut vc.expiry_date).desired_width(92.0)).lost_focus() {
                        dirty = true;
                    }
                    ui.label("₹/mo:");
                    if drag_decimal(ui, &mut vc.monthly_cost, 100.0, 0.0..=500_000.0, "").changed() {
                        dirty = true;
                    }
                    ui.label("Odo:");
                    if ui.add(egui::DragValue::new(&mut vc.odometer_km).range(0..=1_000_000)).changed() {
                        dirty = true;
                    }
                    status_badge(ui, &pal, lbl, tone);
                    if ui.button("🗑").on_hover_text("Delete contract").clicked() {
                        del_idx = Some(idx);
                    }
                });
            });
        }
        if let Some(d_idx) = del_idx {
            self.active_company_mut().vehicle_contracts.remove(d_idx);
            dirty = true;
        }
        if dirty {
            self.persist();
        }
    }
}
