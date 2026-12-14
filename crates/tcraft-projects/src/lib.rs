//! Projects, Tasks, Timesheets, Team Calendar, Helpdesk, Field Service & E-Sign DMS.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
pub use tcraft_core::*;

// ---------------------------------------------------------------------------
// 1. Projects, Tasks & Profitability
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStage {
    pub id: String,
    pub name: String,
    pub seq: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMilestone {
    pub id: String,
    pub name: String,
    pub target_date: String,
    pub reached: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub customer_partner_id: Option<String>,
    pub customer_name: String,
    pub analytic_account_id: String,
    pub stages: Vec<ProjectStage>,
    pub milestones: Vec<ProjectMilestone>,
    pub budget: Decimal,
    pub invoiced_revenue: Decimal,
    pub purchase_bills_cost: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskPriority {
    Low,
    Normal,
    High,
    Urgent,
}

impl TaskPriority {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Normal => "Normal",
            Self::High => "High",
            Self::Urgent => "Urgent",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectTask {
    pub id: String,
    pub project_id: String,
    pub parent_task_id: Option<String>,
    pub title: String,
    pub stage_id: String,
    pub assignees: Vec<String>,
    pub deadline: Option<String>,
    pub priority: TaskPriority,
    pub tags: Vec<String>,
    pub blocked_by_ids: Vec<String>,
    pub planned_hours: Decimal,
    pub effective_hours: Decimal,
    pub subtasks_done: u32,
    pub subtasks_total: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimesheetEntry {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub project_id: String,
    pub task_id: String,
    pub date: String,
    pub hours: Decimal,
    pub hourly_cost: Decimal,
    pub billable: bool,
    pub linked_so_line_id: Option<String>,
    pub validated: bool,
    pub invoiced: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectProfitability {
    pub revenue: Decimal,
    pub timesheet_cost: Decimal,
    pub expense_cost: Decimal,
    pub purchase_cost: Decimal,
    pub net_profit: Decimal,
    pub margin_pct: Decimal,
}

pub fn compute_project_profitability(
    project: &Project,
    timesheets: &[TimesheetEntry],
    expense_cost: Decimal,
) -> ProjectProfitability {
    let ts_cost: Decimal = timesheets
        .iter()
        .filter(|t| t.project_id == project.id)
        .map(|t| (t.hours * t.hourly_cost).round_dp(2))
        .sum();
    let net = (project.invoiced_revenue - ts_cost - expense_cost - project.purchase_bills_cost).round_dp(2);
    let margin_pct = if project.invoiced_revenue > Decimal::ZERO {
        ((net / project.invoiced_revenue) * Decimal::from(100)).round_dp(2)
    } else {
        Decimal::ZERO
    };
    ProjectProfitability {
        revenue: project.invoiced_revenue,
        timesheet_cost: ts_cost,
        expense_cost,
        purchase_cost: project.purchase_bills_cost,
        net_profit: net,
        margin_pct,
    }
}

// ---------------------------------------------------------------------------
// 2. Calendar & Personal To-Do
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: String,
    pub title: String,
    pub date: String,
    pub start_time: String,
    pub end_time: String,
    pub rrule: Option<String>,
    pub attendees: Vec<String>,
    pub reminder_mins: i32,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: String,
    pub title: String,
    pub done: bool,
    pub due_date: Option<String>,
}

// ---------------------------------------------------------------------------
// 3. Helpdesk, Field Service & E-Sign DMS
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketSlaStatus {
    OnTrack,
    WarningSoon,
    Breached,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HelpdeskTicket {
    pub id: String,
    pub number: String,
    pub title: String,
    pub customer_name: String,
    pub stage: String,
    pub priority: TaskPriority,
    pub sla_deadline: String,
    pub hours_remaining: Decimal,
    pub rating: Option<u8>,
}

pub fn evaluate_ticket_sla(ticket: &HelpdeskTicket) -> TicketSlaStatus {
    if ticket.hours_remaining <= Decimal::ZERO {
        TicketSlaStatus::Breached
    } else if ticket.hours_remaining < Decimal::from(2) {
        TicketSlaStatus::WarningSoon
    } else {
        TicketSlaStatus::OnTrack
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldServiceOrder {
    pub id: String,
    pub number: String,
    pub title: String,
    pub customer_name: String,
    pub technician_name: String,
    pub scheduled_date: String,
    pub parts_summary: String,
    pub customer_signed_by: Option<String>,
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedDocumentRecord {
    pub id: String,
    pub folder_name: String,
    pub file_name: String,
    pub sha256_hash: String,
    pub signed_by: Option<String>,
    pub signed_at: Option<String>,
}

/// Group approved, unbilled, billable timesheet entries by `(project_id, task_id)` and mark them invoiced
/// with `linked_so_line_id` so subsequent runs never double-bill.
pub fn bill_timesheets_to_so_lines(
    entries: &mut [TimesheetEntry],
    project_id: &str,
    so_id: &str,
    hourly_rate: Decimal,
) -> Vec<(String, Decimal, Decimal)> {
    let mut by_task: std::collections::BTreeMap<String, Decimal> = std::collections::BTreeMap::new();
    let mut seq = 1usize;
    for e in entries.iter_mut() {
        if e.project_id == project_id && e.validated && e.billable && !e.invoiced && e.linked_so_line_id.is_none() {
            let line_id = format!("{}_ts_{}", so_id, seq);
            seq += 1;
            e.invoiced = true;
            e.linked_so_line_id = Some(line_id);
            *by_task.entry(e.task_id.clone()).or_insert(Decimal::ZERO) += e.hours;
        }
    }
    by_task
        .into_iter()
        .map(|(task_id, hrs)| (task_id, hrs, (hrs * hourly_rate).round_dp(2)))
        .collect()
}

/// Returns `true` if `task` has any blocking task in `blocked_by_ids` that is not yet in `"Done"` stage.
pub fn is_task_blocked(task: &ProjectTask, all_tasks: &[ProjectTask]) -> bool {
    task.blocked_by_ids.iter().any(|dep_id| {
        all_tasks
            .iter()
            .find(|t| &t.id == dep_id)
            .map(|t| !t.stage_id.eq_ignore_ascii_case("Done") && !t.stage_id.eq_ignore_ascii_case("stage_done"))
            .unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_project_profitability_and_sla() {
        let proj = Project {
            id: "p1".into(),
            name: "ERP Implementation".into(),
            customer_partner_id: None,
            customer_name: "Acme".into(),
            analytic_account_id: "aa1".into(),
            stages: Vec::new(),
            milestones: Vec::new(),
            budget: Decimal::from(500000),
            invoiced_revenue: Decimal::from(200000),
            purchase_bills_cost: Decimal::from(25000),
        };
        let ts = vec![TimesheetEntry {
            id: "ts1".into(),
            employee_id: "e1".into(),
            employee_name: "Rohan".into(),
            project_id: "p1".into(),
            task_id: "t1".into(),
            date: "2026-12-12".into(),
            hours: Decimal::from(40),
            hourly_cost: Decimal::from(1000),
            billable: true,
            linked_so_line_id: None,
            validated: true,
            invoiced: false,
        }];
        let prof = compute_project_profitability(&proj, &ts, Decimal::from(15000));
        assert_eq!(prof.timesheet_cost, Decimal::from(40000));
        assert_eq!(prof.net_profit, Decimal::from(120000));
        assert_eq!(prof.margin_pct, Decimal::from(60));

        let mut ts_mut = ts.clone();
        let billed1 = bill_timesheets_to_so_lines(&mut ts_mut, "p1", "so_1", Decimal::from(1500));
        assert_eq!(billed1.len(), 1);
        assert_eq!(billed1[0].2, Decimal::from(60000));
        // Second call must return empty (double-billing prevention)
        let billed2 = bill_timesheets_to_so_lines(&mut ts_mut, "p1", "so_1", Decimal::from(1500));
        assert!(billed2.is_empty());

        let dep = ProjectTask {
            id: "t0".into(),
            project_id: "p1".into(),
            parent_task_id: None,
            title: "Design".into(),
            stage_id: "In Progress".into(),
            assignees: vec!["A".into()],
            deadline: Some("2026-12-20".into()),
            priority: TaskPriority::Normal,
            tags: vec![],
            blocked_by_ids: vec![],
            planned_hours: Decimal::from(8),
            effective_hours: Decimal::ZERO,
            subtasks_done: 0,
            subtasks_total: 0,
        };
        let child = ProjectTask {
            id: "t1".into(),
            project_id: "p1".into(),
            parent_task_id: None,
            title: "Build".into(),
            stage_id: "Todo".into(),
            assignees: vec!["B".into()],
            deadline: Some("2026-12-25".into()),
            priority: TaskPriority::High,
            tags: vec![],
            blocked_by_ids: vec!["t0".into()],
            planned_hours: Decimal::from(16),
            effective_hours: Decimal::ZERO,
            subtasks_done: 0,
            subtasks_total: 0,
        };
        assert!(is_task_blocked(&child, &[dep, child.clone()]));

        let t_warn = HelpdeskTicket {
            id: "tk1".into(),
            number: "HD/001".into(),
            title: "Printer Jam".into(),
            customer_name: "Beta".into(),
            stage: "In Progress".into(),
            priority: TaskPriority::High,
            sla_deadline: "2026-12-12 16:00".into(),
            hours_remaining: Decimal::new(15, 1),
            rating: None,
        };
        assert_eq!(evaluate_ticket_sla(&t_warn), TicketSlaStatus::WarningSoon);
    }
}
