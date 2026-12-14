//! Project Management, Hierarchical Work Packages, Gantt/CPM Scheduling,
//! Effective-Dated Costing, GST Billing Bridge, Agile Sprints & Meetings.
//! Uses `rust_decimal::Decimal` strictly for all money, hours, rates, and ratios.

pub mod agile;
pub mod core;
pub mod cost;
pub mod schedule;

pub use agile::*;
pub use core::*;
pub use cost::*;
pub use schedule::*;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TcProjectWorkspace {
    pub projects: Vec<ProjectNode>,
    pub work_packages: Vec<WorkPackage>,
    pub workflow_rules: Vec<WorkflowRule>,
    pub journals: Vec<WorkPackageJournal>,
    pub relations: Vec<WorkPackageRelation>,
    pub calendar: WorkCalendar,
    pub hourly_rates: Vec<HourlyRate>,
    pub cost_types: Vec<CostType>,
    pub cost_rates: Vec<CostRate>,
    pub budgets: Vec<ProjectBudget>,
    pub time_entries: Vec<TimeEntry>,
    pub cost_entries: Vec<CostEntry>,
    pub versions: Vec<ProjectVersion>,
    pub boards: Vec<KanbanBoard>,
    pub meetings: Vec<ProjectMeeting>,
}

impl TcProjectWorkspace {
    pub fn seeded_demo() -> Self {
        let mut ws = Self::default();
        ws.projects = vec![
            ProjectNode {
                id: "prj_client_a".into(),
                parent_id: None,
                name: "ClientA".into(),
                description: "Enterprise automation account".into(),
                health: ProjectHealth::OnTrack,
                ..Default::default()
            },
            ProjectNode {
                id: "prj_erp".into(),
                parent_id: Some("prj_client_a".into()),
                name: "ERP-Rollout".into(),
                description: "GST, Inventory & Manufacturing deployment".into(),
                health: ProjectHealth::AtRisk,
                cost_centre_id: Some("CC-ERP".into()),
                ..Default::default()
            },
        ];
        rebuild_project_paths(&mut ws.projects);

        ws.versions = vec![ProjectVersion {
            id: "ver_s1".into(),
            project_id: "prj_erp".into(),
            name: "Sprint 1 — Core Setup".into(),
            start_date: "2026-12-10".into(),
            effective_date: "2026-12-24".into(),
            status: VersionStatus::Open,
            sharing: VersionSharing::Hierarchy,
        }];

        ws.boards = vec![KanbanBoard {
            id: "brd_erp".into(),
            project_id: "prj_erp".into(),
            ..Default::default()
        }];

        ws.work_packages = vec![
            WorkPackage {
                id: "wp_phase".into(),
                project_id: "prj_erp".into(),
                subject: "Phase 1 — Discovery & Build".into(),
                wp_type: WorkPackageType::Phase,
                status: WorkPackageStatus::InProgress,
                priority: WorkPackagePriority::High,
                start_date: Some("2026-12-10".into()),
                due_date: Some("2026-12-22".into()),
                duration_working_days: 9,
                ..Default::default()
            },
            WorkPackage {
                id: "wp_1".into(),
                project_id: "prj_erp".into(),
                parent_id: Some("wp_phase".into()),
                version_id: Some("ver_s1".into()),
                subject: "Configure Chart of Accounts & GST".into(),
                wp_type: WorkPackageType::Task,
                status: WorkPackageStatus::Closed,
                priority: WorkPackagePriority::High,
                start_date: Some("2026-12-10".into()),
                due_date: Some("2026-12-14".into()),
                duration_working_days: 3,
                estimated_hours: Decimal::from(16),
                remaining_hours: Decimal::ZERO,
                done_ratio: Decimal::from(100),
                story_points: 5,
                ..Default::default()
            },
            WorkPackage {
                id: "wp_2".into(),
                project_id: "prj_erp".into(),
                parent_id: Some("wp_phase".into()),
                version_id: Some("ver_s1".into()),
                subject: "Migrate Opening Stock & BOMs".into(),
                wp_type: WorkPackageType::Task,
                status: WorkPackageStatus::InProgress,
                priority: WorkPackagePriority::Immediate,
                start_date: Some("2026-12-15".into()),
                due_date: Some("2026-12-18".into()),
                duration_working_days: 4,
                estimated_hours: Decimal::from(24),
                remaining_hours: Decimal::from(10),
                done_ratio: Decimal::from(58),
                story_points: 8,
                ..Default::default()
            },
            WorkPackage {
                id: "wp_ms".into(),
                project_id: "prj_erp".into(),
                parent_id: Some("wp_phase".into()),
                version_id: Some("ver_s1".into()),
                subject: "Go-Live Signoff".into(),
                wp_type: WorkPackageType::Milestone,
                status: WorkPackageStatus::New,
                priority: WorkPackagePriority::High,
                start_date: Some("2026-12-21".into()),
                due_date: Some("2026-12-21".into()),
                duration_working_days: 0,
                story_points: 2,
                ..Default::default()
            },
        ];

        ws.relations = vec![
            WorkPackageRelation {
                id: "rel_1".into(),
                from_id: "wp_1".into(),
                to_id: "wp_2".into(),
                relation_type: RelationType::Precedes,
                lag_days: 0,
            },
            WorkPackageRelation {
                id: "rel_2".into(),
                from_id: "wp_2".into(),
                to_id: "wp_ms".into(),
                relation_type: RelationType::Precedes,
                lag_days: 0,
            },
        ];
        reschedule_and_compute_cpm(&mut ws.work_packages, &ws.relations, &ws.calendar);
        rollup_parent_work_packages(&mut ws.work_packages);

        ws.hourly_rates = vec![
            HourlyRate {
                id: "hr_global".into(),
                employee_id: "emp_1".into(),
                project_id: None,
                valid_from: "2026-01-01".into(),
                rate_per_hour: Decimal::from(1200),
            },
            HourlyRate {
                id: "hr_proj".into(),
                employee_id: "emp_1".into(),
                project_id: Some("prj_erp".into()),
                valid_from: "2026-12-01".into(),
                rate_per_hour: Decimal::from(1800),
            },
        ];

        ws.cost_types = vec![CostType {
            id: "ct_travel".into(),
            name: "On-Site Travel".into(),
            unit_name: "km".into(),
            sac_code: "996411".into(),
        }];
        ws.cost_rates = vec![CostRate {
            id: "cr_1".into(),
            cost_type_id: "ct_travel".into(),
            valid_from: "2026-01-01".into(),
            unit_cost: Decimal::from(15),
        }];

        ws.budgets = vec![ProjectBudget {
            id: "bgt_erp".into(),
            project_id: "prj_erp".into(),
            name: "Phase 1 Budget".into(),
            base_amount: Decimal::from(20000),
            labor_items: vec![LaborBudgetItem {
                employee_id: "emp_1".into(),
                planned_hours: Decimal::from(40),
                planned_rate: Decimal::from(1800),
            }],
            material_items: vec![MaterialBudgetItem {
                cost_type_id: "ct_travel".into(),
                planned_units: Decimal::from(500),
                planned_unit_cost: Decimal::from(15),
            }],
        }];

        ws.time_entries = vec![TimeEntry {
            id: "te_1".into(),
            project_id: "prj_erp".into(),
            wp_id: "wp_1".into(),
            employee_id: "emp_1".into(),
            activity_name: "GST & Ledger Setup".into(),
            spent_on: "2026-12-12".into(),
            hours: Decimal::from(8),
            rate: Decimal::from(1800),
            billable: true,
            notes: "Configured GSTR-1/3B mappings".into(),
            ..Default::default()
        }];

        ws.cost_entries = vec![CostEntry {
            id: "ce_1".into(),
            project_id: "prj_erp".into(),
            wp_id: "wp_2".into(),
            cost_type_id: "ct_travel".into(),
            spent_on: "2026-12-13".into(),
            units: Decimal::from(120),
            unit_cost: Decimal::from(15),
            billable: true,
            notes: "Warehouse audit visit".into(),
            ..Default::default()
        }];

        ws.meetings = vec![ProjectMeeting {
            id: "mtg_1".into(),
            project_id: "prj_erp".into(),
            title: "Weekly ERP Sync".into(),
            date: "2026-12-15".into(),
            start_time_hhmm: "10:30".into(),
            agenda: vec![
                MeetingAgendaItem {
                    id: "ag_1".into(),
                    title: "Review Stock Migration Progress".into(),
                    duration_minutes: 20,
                    presenter: "Admin".into(),
                    linked_work_package_id: Some("wp_2".into()),
                    outcome_notes: String::new(),
                },
                MeetingAgendaItem {
                    id: "ag_2".into(),
                    title: "Go-Live Readiness Checklist".into(),
                    duration_minutes: 25,
                    presenter: "PM".into(),
                    linked_work_package_id: Some("wp_ms".into()),
                    outcome_notes: String::new(),
                },
            ],
        }];

        ws
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_project_tree_paths() {
        let mut projects = vec![
            ProjectNode { id: "p1".into(), name: "ClientA".into(), ..Default::default() },
            ProjectNode { id: "p2".into(), parent_id: Some("p1".into()), name: "ERP-Rollout".into(), ..Default::default() },
            ProjectNode { id: "p3".into(), parent_id: Some("p2".into()), name: "Phase-1".into(), ..Default::default() },
        ];
        rebuild_project_paths(&mut projects);
        assert_eq!(projects[2].pathstring, "ClientA/ERP-Rollout/Phase-1");
    }

    #[test]
    fn test_workflow_transition_and_journal() {
        let rules = vec![WorkflowRule {
            wp_type: WorkPackageType::Task,
            from_status: WorkPackageStatus::New,
            to_status: WorkPackageStatus::InProgress,
            allowed_role: "Manager".into(),
        }];
        let mut wp = WorkPackage { id: "w1".into(), wp_type: WorkPackageType::Task, status: WorkPackageStatus::New, ..Default::default() };
        let mut journals = Vec::new();
        assert!(transition_work_package_status(&mut wp, WorkPackageStatus::InProgress, &rules, "Viewer", "u", "t", &mut journals).is_err());
        assert!(transition_work_package_status(&mut wp, WorkPackageStatus::InProgress, &rules, "Manager", "u", "t", &mut journals).is_ok());
        assert_eq!(journals.len(), 1);
        assert_eq!(journals[0].new_value, "In Progress");
    }

    #[test]
    fn test_parent_rollup_dates_and_weighted_done_ratio() {
        let mut wps = vec![
            WorkPackage { id: "p".into(), ..Default::default() },
            WorkPackage {
                id: "c1".into(), parent_id: Some("p".into()),
                start_date: Some("2026-12-01".into()), due_date: Some("2026-12-05".into()),
                estimated_hours: Decimal::from(10), remaining_hours: Decimal::ZERO, done_ratio: Decimal::from(100),
                ..Default::default()
            },
            WorkPackage {
                id: "c2".into(), parent_id: Some("p".into()),
                start_date: Some("2026-12-04".into()), due_date: Some("2026-12-10".into()),
                estimated_hours: Decimal::from(30), remaining_hours: Decimal::from(15), done_ratio: Decimal::from(50),
                ..Default::default()
            },
        ];
        rollup_parent_work_packages(&mut wps);
        assert_eq!(wps[0].derived_estimated_hours, Decimal::from(40));
        assert_eq!(wps[0].derived_remaining_hours, Decimal::from(15));
        assert_eq!(wps[0].derived_done_ratio, Decimal::from_str_exact("62.5", ).unwrap());
        assert_eq!(wps[0].start_date.as_deref(), Some("2026-12-01"));
        assert_eq!(wps[0].due_date.as_deref(), Some("2026-12-10"));
    }

    #[test]
    fn test_relation_cycle_rejection() {
        let wps = vec![
            WorkPackage { id: "a".into(), ..Default::default() },
            WorkPackage { id: "b".into(), ..Default::default() },
        ];
        let rels = vec![WorkPackageRelation { id: "r1".into(), from_id: "a".into(), to_id: "b".into(), relation_type: RelationType::Precedes, lag_days: 0 }];
        assert!(validate_relation_addition(&rels, &wps, "a", "a", RelationType::Precedes).is_err());
        assert!(validate_relation_addition(&rels, &wps, "b", "a", RelationType::Precedes).is_err());
        assert!(validate_relation_addition(&rels, &wps, "a", "b", RelationType::Relates).is_ok());
    }

    #[test]
    fn test_working_day_calendar_skips_weekends_and_holidays() {
        let mut cal = WorkCalendar::default();
        cal.holidays.insert("2026-12-14".into()); // Monday holiday
        let fri = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
        let next = cal.add_working_days(fri, 1);
        assert_eq!(next.format("%Y-%m-%d").to_string(), "2026-12-15"); // skips Sat/Sun + Mon holiday
    }

    #[test]
    fn test_gantt_cascade_with_lag_and_critical_path() {
        let cal = WorkCalendar::default();
        let mut wps = vec![
            WorkPackage { id: "t1".into(), start_date: Some("2026-12-07".into()), due_date: Some("2026-12-08".into()), duration_working_days: 2, ..Default::default() },
            WorkPackage { id: "t2".into(), start_date: Some("2026-12-07".into()), due_date: Some("2026-12-07".into()), duration_working_days: 2, ..Default::default() },
        ];
        let rels = vec![WorkPackageRelation { id: "r1".into(), from_id: "t1".into(), to_id: "t2".into(), relation_type: RelationType::Precedes, lag_days: 1 }];
        let summary = reschedule_and_compute_cpm(&mut wps, &rels, &cal);
        assert_eq!(wps[1].start_date.as_deref(), Some("2026-12-10"));
        assert!(summary.critical_ids.contains(&"t2".to_string()));
    }

    #[test]
    fn test_effective_dated_hourly_rate_project_override() {
        let rates = vec![
            HourlyRate { id: "g".into(), employee_id: "e1".into(), project_id: None, valid_from: "2026-01-01".into(), rate_per_hour: Decimal::from(1000) },
            HourlyRate { id: "p".into(), employee_id: "e1".into(), project_id: Some("pr1".into()), valid_from: "2026-06-01".into(), rate_per_hour: Decimal::from(1500) },
        ];
        assert_eq!(resolve_hourly_rate(&rates, "e1", "pr1", "2026-05-01"), Decimal::from(1000));
        assert_eq!(resolve_hourly_rate(&rates, "e1", "pr1", "2026-06-15"), Decimal::from(1500));
    }

    #[test]
    fn test_budget_burn_and_unbilled_gst_invoice_lines() {
        let budgets = vec![ProjectBudget { id: "b1".into(), project_id: "p1".into(), base_amount: Decimal::from(10000), ..Default::default() }];
        let te = vec![TimeEntry { id: "t1".into(), project_id: "p1".into(), activity_name: "Dev".into(), spent_on: "2026-12-10".into(), hours: Decimal::from(4), rate: Decimal::from(1000), billable: true, ..Default::default() }];
        let fin = compute_project_financials("p1", &budgets, &te, &[]);
        assert_eq!(fin.total_spent, Decimal::from(4000));
        assert_eq!(fin.spent_ratio_pct, Decimal::from(40));
        let lines = build_billable_invoice_lines("p1", &te, &[], &[]);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].taxable_amount, Decimal::from(4000));
    }

    #[test]
    fn test_kanban_wip_limit_enforcement() {
        let col = KanbanColumn { id: "c1".into(), label: "In Progress".into(), status: Some(WorkPackageStatus::InProgress), wip_limit: Some(1) };
        let mut wps = vec![
            WorkPackage { id: "w1".into(), status: WorkPackageStatus::InProgress, ..Default::default() },
            WorkPackage { id: "w2".into(), status: WorkPackageStatus::New, ..Default::default() },
        ];
        assert!(move_card_between_columns(&mut wps, "w2", &col).is_err());
    }

    #[test]
    fn test_sprint_burndown_and_meeting_agenda_schedule() {
        let ver = ProjectVersion { id: "v1".into(), start_date: "2026-12-01".into(), effective_date: "2026-12-05".into(), ..Default::default() };
        let wps = vec![WorkPackage { id: "w1".into(), version_id: Some("v1".into()), story_points: 10, status: WorkPackageStatus::InProgress, ..Default::default() }];
        let bd = compute_sprint_burndown(&ver, &wps);
        assert_eq!(bd.len(), 5);
        assert_eq!(bd[0].ideal_points, Decimal::from(10));
        assert_eq!(bd[4].ideal_points, Decimal::ZERO);

        let mtg = ProjectMeeting {
            id: "m1".into(), start_time_hhmm: "10:00".into(),
            agenda: vec![
                MeetingAgendaItem { title: "Kickoff".into(), duration_minutes: 15, ..Default::default() },
                MeetingAgendaItem { title: "Sprint Plan".into(), duration_minutes: 30, ..Default::default() },
            ],
            ..Default::default()
        };
        let sched = compute_agenda_schedule(&mtg);
        assert_eq!(sched[0].0, "10:00");
        assert_eq!(sched[1].0, "10:15");
    }
}
