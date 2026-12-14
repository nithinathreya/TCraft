//! Agile Sprints/Versions, Burndown, WIP-Limited Kanban Boards & Timeboxed Meetings.

use crate::core::{WorkPackage, WorkPackageStatus};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VersionStatus {
    Open,
    Locked,
    Closed,
}

impl Default for VersionStatus {
    fn default() -> Self {
        Self::Open
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VersionSharing {
    None,
    Descendants,
    Hierarchy,
    Tree,
    System,
}

impl Default for VersionSharing {
    fn default() -> Self {
        Self::None
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectVersion {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub start_date: String,
    pub effective_date: String,
    pub status: VersionStatus,
    pub sharing: VersionSharing,
}

impl Default for ProjectVersion {
    fn default() -> Self {
        Self {
            id: String::new(),
            project_id: String::new(),
            name: String::new(),
            start_date: String::new(),
            effective_date: String::new(),
            status: VersionStatus::Open,
            sharing: VersionSharing::None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BurndownPoint {
    pub date: String,
    pub ideal_points: Decimal,
    pub actual_remaining_points: Decimal,
}

pub fn compute_sprint_burndown(
    version: &ProjectVersion,
    work_packages: &[WorkPackage],
) -> Vec<BurndownPoint> {
    let start = NaiveDate::parse_from_str(&version.start_date, "%Y-%m-%d").ok();
    let end = NaiveDate::parse_from_str(&version.effective_date, "%Y-%m-%d").ok();
    let (Some(sd), Some(ed)) = (start, end) else {
        return Vec::new();
    };
    if ed < sd {
        return Vec::new();
    }
    let sprint_wps: Vec<&WorkPackage> = work_packages
        .iter()
        .filter(|w| w.version_id.as_deref() == Some(version.id.as_str()))
        .collect();
    let total_pts: u32 = sprint_wps.iter().map(|w| w.story_points).sum();
    let rem_pts: u32 = sprint_wps
        .iter()
        .filter(|w| w.status.is_open())
        .map(|w| w.story_points)
        .sum();
    let days = (ed - sd).num_days().max(1);
    let mut out = Vec::new();
    for i in 0..=days {
        let d = sd + chrono::Duration::days(i);
        let frac = Decimal::from(days - i) / Decimal::from(days);
        let ideal = (Decimal::from(total_pts) * frac).round_dp(1);
        out.push(BurndownPoint {
            date: d.format("%Y-%m-%d").to_string(),
            ideal_points: ideal,
            actual_remaining_points: Decimal::from(if i == 0 { total_pts } else { rem_pts }),
        });
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KanbanBoardMode {
    Status,
    Assignee,
    Version,
    Basic,
}

impl Default for KanbanBoardMode {
    fn default() -> Self {
        Self::Status
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KanbanColumn {
    pub id: String,
    pub label: String,
    pub status: Option<WorkPackageStatus>,
    pub wip_limit: Option<usize>,
}

impl Default for KanbanColumn {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            status: None,
            wip_limit: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KanbanBoard {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub mode: KanbanBoardMode,
    pub columns: Vec<KanbanColumn>,
}

impl Default for KanbanBoard {
    fn default() -> Self {
        Self {
            id: String::new(),
            project_id: String::new(),
            name: "Delivery Board".into(),
            mode: KanbanBoardMode::Status,
            columns: vec![
                KanbanColumn { id: "col_new".into(), label: "New".into(), status: Some(WorkPackageStatus::New), wip_limit: None },
                KanbanColumn { id: "col_ip".into(), label: "In Progress".into(), status: Some(WorkPackageStatus::InProgress), wip_limit: Some(3) },
                KanbanColumn { id: "col_rev".into(), label: "In Review".into(), status: Some(WorkPackageStatus::InReview), wip_limit: Some(2) },
                KanbanColumn { id: "col_done".into(), label: "Closed".into(), status: Some(WorkPackageStatus::Closed), wip_limit: None },
            ],
        }
    }
}

pub fn move_card_between_columns(
    wps: &mut [WorkPackage],
    wp_id: &str,
    target_col: &KanbanColumn,
) -> Result<(), String> {
    let target_status = target_col
        .status
        .ok_or_else(|| "Target column is not mapped to a Work Package status.".to_string())?;
    if let Some(limit) = target_col.wip_limit {
        let cur_count = wps
            .iter()
            .filter(|w| w.id != wp_id && w.status == target_status)
            .count();
        if cur_count >= limit {
            return Err(format!(
                "WIP limit reached for '{}' ({}/{}).",
                target_col.label, cur_count, limit
            ));
        }
    }
    let wp = wps
        .iter_mut()
        .find(|w| w.id == wp_id)
        .ok_or_else(|| format!("Work Package '{}' not found.", wp_id))?;
    wp.status = target_status;
    if target_status == WorkPackageStatus::Closed {
        wp.done_ratio = Decimal::from(100);
        wp.remaining_hours = Decimal::ZERO;
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MeetingAgendaItem {
    pub id: String,
    pub title: String,
    pub duration_minutes: u32,
    pub presenter: String,
    pub linked_work_package_id: Option<String>,
    pub outcome_notes: String,
}

impl Default for MeetingAgendaItem {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            duration_minutes: 15,
            presenter: String::new(),
            linked_work_package_id: None,
            outcome_notes: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectMeeting {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub date: String,
    pub start_time_hhmm: String, // e.g. "10:00"
    pub agenda: Vec<MeetingAgendaItem>,
}

impl Default for ProjectMeeting {
    fn default() -> Self {
        Self {
            id: String::new(),
            project_id: String::new(),
            title: String::new(),
            date: String::new(),
            start_time_hhmm: "10:00".into(),
            agenda: Vec::new(),
        }
    }
}

/// Computes `(HH:MM, title, duration_minutes)` for each agenda item sequentially.
pub fn compute_agenda_schedule(meeting: &ProjectMeeting) -> Vec<(String, String, u32)> {
    let mut parts = meeting.start_time_hhmm.split(':');
    let h: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(10);
    let m: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut total_min = h * 60 + m;
    let mut out = Vec::with_capacity(meeting.agenda.len());
    for item in &meeting.agenda {
        let hh = (total_min / 60) % 24;
        let mm = total_min % 60;
        out.push((format!("{:02}:{:02}", hh, mm), item.title.clone(), item.duration_minutes));
        total_min += item.duration_minutes;
    }
    out
}
