//! Hierarchical Projects, Work Packages, Role-Gated Workflows, Journals & Rollups.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectHealth {
    OnTrack,
    AtRisk,
    OffTrack,
    NotStarted,
    Finished,
    Discontinued,
}

impl Default for ProjectHealth {
    fn default() -> Self {
        Self::OnTrack
    }
}

impl ProjectHealth {
    pub fn all() -> &'static [Self] {
        &[
            Self::OnTrack,
            Self::AtRisk,
            Self::OffTrack,
            Self::NotStarted,
            Self::Finished,
            Self::Discontinued,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::OnTrack => "On Track",
            Self::AtRisk => "At Risk",
            Self::OffTrack => "Off Track",
            Self::NotStarted => "Not Started",
            Self::Finished => "Finished",
            Self::Discontinued => "Discontinued",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub description: String,
    pub pathstring: String,
    pub health: ProjectHealth,
    pub cost_centre_id: Option<String>,
    pub customer_ledger_id: Option<String>,
    pub enabled_modules: Vec<String>,
}

impl Default for ProjectNode {
    fn default() -> Self {
        Self {
            id: String::new(),
            parent_id: None,
            name: String::new(),
            description: String::new(),
            pathstring: String::new(),
            health: ProjectHealth::OnTrack,
            cost_centre_id: None,
            customer_ledger_id: None,
            enabled_modules: vec![
                "tasks".into(),
                "gantt".into(),
                "board".into(),
                "time_cost".into(),
                "meetings".into(),
            ],
        }
    }
}

pub fn rebuild_project_paths(projects: &mut [ProjectNode]) {
    let by_id: HashMap<String, (Option<String>, String)> = projects
        .iter()
        .map(|p| (p.id.clone(), (p.parent_id.clone(), p.name.clone())))
        .collect();
    for p in projects.iter_mut() {
        let mut parts = Vec::new();
        let mut cur = Some(p.id.clone());
        let mut seen = HashSet::new();
        while let Some(id) = cur {
            if !seen.insert(id.clone()) {
                break;
            }
            if let Some((parent, name)) = by_id.get(&id) {
                parts.push(name.clone());
                cur = parent.clone();
            } else {
                break;
            }
        }
        parts.reverse();
        p.pathstring = parts.join("/");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkPackageType {
    Task,
    Milestone,
    Phase,
    Feature,
    Bug,
    Epic,
    UserStory,
}

impl Default for WorkPackageType {
    fn default() -> Self {
        Self::Task
    }
}

impl WorkPackageType {
    pub fn all() -> &'static [Self] {
        &[
            Self::Task,
            Self::Milestone,
            Self::Phase,
            Self::Feature,
            Self::Bug,
            Self::Epic,
            Self::UserStory,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Task => "Task",
            Self::Milestone => "Milestone",
            Self::Phase => "Phase",
            Self::Feature => "Feature",
            Self::Bug => "Bug",
            Self::Epic => "Epic",
            Self::UserStory => "User Story",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkPackageStatus {
    New,
    InSpecification,
    Scheduled,
    InProgress,
    InReview,
    OnHold,
    Closed,
    Rejected,
}

impl Default for WorkPackageStatus {
    fn default() -> Self {
        Self::New
    }
}

impl WorkPackageStatus {
    pub fn all() -> &'static [Self] {
        &[
            Self::New,
            Self::InSpecification,
            Self::Scheduled,
            Self::InProgress,
            Self::InReview,
            Self::OnHold,
            Self::Closed,
            Self::Rejected,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::InSpecification => "In Spec",
            Self::Scheduled => "Scheduled",
            Self::InProgress => "In Progress",
            Self::InReview => "In Review",
            Self::OnHold => "On Hold",
            Self::Closed => "Closed",
            Self::Rejected => "Rejected",
        }
    }

    pub fn is_open(self) -> bool {
        !matches!(self, Self::Closed | Self::Rejected)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkPackagePriority {
    Low,
    Normal,
    High,
    Immediate,
}

impl Default for WorkPackagePriority {
    fn default() -> Self {
        Self::Normal
    }
}

impl WorkPackagePriority {
    pub fn all() -> &'static [Self] {
        &[Self::Low, Self::Normal, Self::High, Self::Immediate]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Normal => "Normal",
            Self::High => "High",
            Self::Immediate => "Immediate",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkPackage {
    pub id: String,
    pub project_id: String,
    pub parent_id: Option<String>,
    pub subject: String,
    pub description: String,
    pub wp_type: WorkPackageType,
    pub status: WorkPackageStatus,
    pub priority: WorkPackagePriority,
    pub assignee_employee_id: Option<String>,
    pub version_id: Option<String>,
    pub budget_id: Option<String>,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub duration_working_days: i32,
    pub schedule_manually: bool,
    pub estimated_hours: Decimal,
    pub remaining_hours: Decimal,
    pub done_ratio: Decimal,
    pub story_points: u32,
    // Derived rollups & CPM metadata
    pub derived_estimated_hours: Decimal,
    pub derived_remaining_hours: Decimal,
    pub derived_done_ratio: Decimal,
    pub total_float_days: i32,
    pub is_critical: bool,
}

impl Default for WorkPackage {
    fn default() -> Self {
        Self {
            id: String::new(),
            project_id: String::new(),
            parent_id: None,
            subject: String::new(),
            description: String::new(),
            wp_type: WorkPackageType::Task,
            status: WorkPackageStatus::New,
            priority: WorkPackagePriority::Normal,
            assignee_employee_id: None,
            version_id: None,
            budget_id: None,
            start_date: None,
            due_date: None,
            duration_working_days: 1,
            schedule_manually: false,
            estimated_hours: Decimal::ZERO,
            remaining_hours: Decimal::ZERO,
            done_ratio: Decimal::ZERO,
            story_points: 0,
            derived_estimated_hours: Decimal::ZERO,
            derived_remaining_hours: Decimal::ZERO,
            derived_done_ratio: Decimal::ZERO,
            total_float_days: 0,
            is_critical: false,
        }
    }
}

impl WorkPackage {
    pub fn effective_estimated_hours(&self) -> Decimal {
        if self.derived_estimated_hours > Decimal::ZERO {
            self.derived_estimated_hours
        } else {
            self.estimated_hours
        }
    }

    pub fn effective_remaining_hours(&self) -> Decimal {
        if self.derived_estimated_hours > Decimal::ZERO {
            self.derived_remaining_hours
        } else {
            self.remaining_hours
        }
    }

    pub fn effective_done_ratio(&self) -> Decimal {
        if self.derived_estimated_hours > Decimal::ZERO {
            self.derived_done_ratio
        } else {
            self.done_ratio
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkflowRule {
    pub wp_type: WorkPackageType,
    pub from_status: WorkPackageStatus,
    pub to_status: WorkPackageStatus,
    pub allowed_role: String,
}

impl Default for WorkflowRule {
    fn default() -> Self {
        Self {
            wp_type: WorkPackageType::Task,
            from_status: WorkPackageStatus::New,
            to_status: WorkPackageStatus::InProgress,
            allowed_role: "Any".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkPackageJournal {
    pub id: String,
    pub wp_id: String,
    pub field: String,
    pub old_value: String,
    pub new_value: String,
    pub user: String,
    pub timestamp_utc: String,
}

impl Default for WorkPackageJournal {
    fn default() -> Self {
        Self {
            id: String::new(),
            wp_id: String::new(),
            field: String::new(),
            old_value: String::new(),
            new_value: String::new(),
            user: "admin".into(),
            timestamp_utc: String::new(),
        }
    }
}

/// Validates role-aware workflow rules (when rules exist for that type) and appends a journal diff.
pub fn transition_work_package_status(
    wp: &mut WorkPackage,
    to_status: WorkPackageStatus,
    rules: &[WorkflowRule],
    user_role: &str,
    user: &str,
    ts: &str,
    journals: &mut Vec<WorkPackageJournal>,
) -> Result<(), String> {
    let from = wp.status;
    if from == to_status {
        return Ok(());
    }
    let has_type_rules = rules.iter().any(|r| r.wp_type == wp.wp_type);
    if has_type_rules && user_role != "Admin" {
        let allowed = rules.iter().any(|r| {
            r.wp_type == wp.wp_type
                && r.from_status == from
                && r.to_status == to_status
                && (r.allowed_role == "Any" || r.allowed_role.eq_ignore_ascii_case(user_role))
        });
        if !allowed {
            return Err(format!(
                "Workflow rule denies {:?} transition {} -> {} for role '{}'.",
                wp.wp_type,
                from.label(),
                to_status.label(),
                user_role
            ));
        }
    }
    wp.status = to_status;
    if to_status == WorkPackageStatus::Closed {
        wp.done_ratio = Decimal::from(100);
        wp.remaining_hours = Decimal::ZERO;
    }
    journals.push(WorkPackageJournal {
        id: format!("wpj_{}_{}", journals.len() + 1, chrono::Utc::now().timestamp_millis()),
        wp_id: wp.id.clone(),
        field: "status".into(),
        old_value: from.label().into(),
        new_value: to_status.label().into(),
        user: user.into(),
        timestamp_utc: ts.into(),
    });
    Ok(())
}

/// Bottom-up tree pass computing derived hours, work-weighted `% done`, and parent date bounds.
pub fn rollup_parent_work_packages(wps: &mut [WorkPackage]) {
    let ids: Vec<String> = wps.iter().map(|w| w.id.clone()).collect();
    let parent_map: HashMap<String, Option<String>> = wps
        .iter()
        .map(|w| (w.id.clone(), w.parent_id.clone()))
        .collect();

    // Compute depth for each node so we process deepest nodes first
    let depth_of = |id: &str| -> usize {
        let mut d = 0usize;
        let mut cur = parent_map.get(id).and_then(|p| p.clone());
        let mut seen = HashSet::new();
        while let Some(pid) = cur {
            if !seen.insert(pid.clone()) {
                break;
            }
            d += 1;
            cur = parent_map.get(&pid).and_then(|p| p.clone());
        }
        d
    };

    let mut ordered: Vec<(usize, String)> = ids.into_iter().map(|id| (depth_of(&id), id)).collect();
    ordered.sort_by(|a, b| b.0.cmp(&a.0));

    // Reset derived fields first
    for wp in wps.iter_mut() {
        wp.derived_estimated_hours = Decimal::ZERO;
        wp.derived_remaining_hours = Decimal::ZERO;
        wp.derived_done_ratio = Decimal::ZERO;
    }

    for (_, pid) in ordered {
        let child_indices: Vec<usize> = wps
            .iter()
            .enumerate()
            .filter(|(_, w)| w.parent_id.as_deref() == Some(pid.as_str()))
            .map(|(i, _)| i)
            .collect();
        if child_indices.is_empty() {
            continue;
        }

        let mut sum_est = Decimal::ZERO;
        let mut sum_rem = Decimal::ZERO;
        let mut sum_done = Decimal::ZERO;
        let mut min_start: Option<NaiveDate> = None;
        let mut max_due: Option<NaiveDate> = None;

        for ci in &child_indices {
            let c = &wps[*ci];
            sum_est += c.effective_estimated_hours();
            sum_rem += c.effective_remaining_hours();
            sum_done += c.effective_done_ratio();
            if let Some(sd) = c.start_date.as_deref().and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()) {
                min_start = Some(min_start.map_or(sd, |m| m.min(sd)));
            }
            if let Some(dd) = c.due_date.as_deref().and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()) {
                max_due = Some(max_due.map_or(dd, |m| m.max(dd)));
            }
        }

        let derived_done = if sum_est > Decimal::ZERO {
            (((sum_est - sum_rem).max(Decimal::ZERO) / sum_est) * Decimal::from(100)).round_dp(1)
        } else {
            (sum_done / Decimal::from(child_indices.len() as u64)).round_dp(1)
        };

        if let Some(parent) = wps.iter_mut().find(|w| w.id == pid) {
            parent.derived_estimated_hours = sum_est.round_dp(2);
            parent.derived_remaining_hours = sum_rem.round_dp(2);
            parent.derived_done_ratio = derived_done;
            if !parent.schedule_manually {
                if let Some(ms) = min_start {
                    parent.start_date = Some(ms.format("%Y-%m-%d").to_string());
                }
                if let Some(md) = max_due {
                    parent.due_date = Some(md.format("%Y-%m-%d").to_string());
                }
            }
        }
    }
}
