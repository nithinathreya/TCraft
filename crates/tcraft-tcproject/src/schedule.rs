//! 11-Type Dependency Relations, Working-Day Calendar, Gantt Auto-Scheduler & CPM.

use crate::core::{WorkPackage, WorkPackageType};
use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationType {
    Relates,
    Precedes,
    Follows,
    Blocks,
    Blocked,
    Duplicates,
    Duplicated,
    Includes,
    PartOf,
    Requires,
    Required,
}

impl Default for RelationType {
    fn default() -> Self {
        Self::Precedes
    }
}

impl RelationType {
    pub fn all() -> &'static [Self] {
        &[
            Self::Relates,
            Self::Precedes,
            Self::Follows,
            Self::Blocks,
            Self::Blocked,
            Self::Duplicates,
            Self::Duplicated,
            Self::Includes,
            Self::PartOf,
            Self::Requires,
            Self::Required,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Relates => "Relates",
            Self::Precedes => "Precedes",
            Self::Follows => "Follows",
            Self::Blocks => "Blocks",
            Self::Blocked => "Blocked",
            Self::Duplicates => "Duplicates",
            Self::Duplicated => "Duplicated",
            Self::Includes => "Includes",
            Self::PartOf => "Part Of",
            Self::Requires => "Requires",
            Self::Required => "Required",
        }
    }

    pub fn is_scheduling_edge(self) -> bool {
        matches!(self, Self::Precedes | Self::Blocks)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkPackageRelation {
    pub id: String,
    pub from_id: String,
    pub to_id: String,
    pub relation_type: RelationType,
    pub lag_days: i32,
}

impl Default for WorkPackageRelation {
    fn default() -> Self {
        Self {
            id: String::new(),
            from_id: String::new(),
            to_id: String::new(),
            relation_type: RelationType::Precedes,
            lag_days: 0,
        }
    }
}

impl WorkPackageRelation {
    pub fn clamped_lag(&self) -> i32 {
        self.lag_days.clamp(-2000, 2000)
    }
}

/// DFS cycle prevention over `Precedes`, `Blocks`, and parent-child edges.
pub fn validate_relation_addition(
    relations: &[WorkPackageRelation],
    wps: &[WorkPackage],
    from_id: &str,
    to_id: &str,
    relation_type: RelationType,
) -> Result<(), String> {
    if from_id == to_id {
        return Err("A Work Package cannot relate to itself.".to_string());
    }
    if !relation_type.is_scheduling_edge() {
        return Ok(());
    }

    // Check if `from_id` is reachable from `to_id`
    let mut stack = vec![to_id.to_string()];
    let mut visited = HashSet::new();
    while let Some(cur) = stack.pop() {
        if !visited.insert(cur.clone()) {
            continue;
        }
        if cur == from_id {
            return Err(format!(
                "Dependency cycle detected: '{}' -> '{}' creates a loop.",
                from_id, to_id
            ));
        }
        for r in relations {
            if r.relation_type.is_scheduling_edge() && r.from_id == cur {
                stack.push(r.to_id.clone());
            }
        }
        for w in wps {
            if w.parent_id.as_deref() == Some(cur.as_str()) {
                stack.push(w.id.clone());
            }
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkCalendar {
    /// Mon..=Sun working flags (default Mon–Fri true, Sat–Sun false)
    pub working_weekdays: [bool; 7],
    pub holidays: HashSet<String>, // YYYY-MM-DD
}

impl Default for WorkCalendar {
    fn default() -> Self {
        Self {
            working_weekdays: [true, true, true, true, true, false, false],
            holidays: HashSet::new(),
        }
    }
}

impl WorkCalendar {
    pub fn is_working_day(&self, date: NaiveDate) -> bool {
        let wd = date.weekday().num_days_from_monday() as usize;
        if !self.working_weekdays[wd] {
            return false;
        }
        let s = date.format("%Y-%m-%d").to_string();
        !self.holidays.contains(&s)
    }

    pub fn add_working_days(&self, date: NaiveDate, delta: i32) -> NaiveDate {
        if delta == 0 {
            let mut d = date;
            while !self.is_working_day(d) {
                d += Duration::days(1);
            }
            return d;
        }
        let step = if delta > 0 { 1 } else { -1 };
        let mut remaining = delta.abs();
        let mut cur = date;
        while remaining > 0 {
            cur += Duration::days(step);
            if self.is_working_day(cur) {
                remaining -= 1;
            }
        }
        cur
    }

    pub fn working_days_between(&self, start: NaiveDate, end: NaiveDate) -> i32 {
        if end < start {
            return 0;
        }
        if end == start {
            return if self.is_working_day(start) { 1 } else { 0 };
        }
        let mut count = 0i32;
        let mut cur = start;
        while cur <= end {
            if self.is_working_day(cur) {
                count += 1;
            }
            cur += Duration::days(1);
        }
        count
    }
}

#[derive(Debug, Clone)]
pub struct CpmSummary {
    pub rescheduled_count: usize,
    pub critical_ids: Vec<String>,
    pub project_finish_date: Option<String>,
}

/// Topological Forward Pass (auto-schedule with lag) + Backward Pass (CPM slack).
pub fn reschedule_and_compute_cpm(
    wps: &mut [WorkPackage],
    relations: &[WorkPackageRelation],
    cal: &WorkCalendar,
) -> CpmSummary {
    let mut idx_by_id: HashMap<String, usize> = HashMap::new();
    for (i, w) in wps.iter().enumerate() {
        idx_by_id.insert(w.id.clone(), i);
    }

    let precedes: Vec<(usize, usize, i32)> = relations
        .iter()
        .filter(|r| r.relation_type == RelationType::Precedes)
        .filter_map(|r| {
            let u = *idx_by_id.get(&r.from_id)?;
            let v = *idx_by_id.get(&r.to_id)?;
            Some((u, v, r.clamped_lag()))
        })
        .collect();

    // Forward pass (up to wps.len() iterations for clean convergence)
    let mut rescheduled = 0usize;
    let passes = wps.len().max(1);
    for _ in 0..passes {
        let mut changed = false;
        for &(u, v, lag) in &precedes {
            let pred_due = wps[u]
                .due_date
                .as_deref()
                .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());
            let Some(pd) = pred_due else { continue };
            let earliest_start = cal.add_working_days(pd, 1 + lag);
            if wps[v].schedule_manually {
                continue;
            }
            let cur_start = wps[v]
                .start_date
                .as_deref()
                .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());
            if cur_start.map_or(true, |cs| earliest_start > cs) {
                let dur = if wps[v].wp_type == WorkPackageType::Milestone {
                    0
                } else {
                    (wps[v].duration_working_days - 1).max(0)
                };
                let new_due = cal.add_working_days(earliest_start, dur);
                wps[v].start_date = Some(earliest_start.format("%Y-%m-%d").to_string());
                wps[v].due_date = Some(new_due.format("%Y-%m-%d").to_string());
                changed = true;
                rescheduled += 1;
            }
        }
        if !changed {
            break;
        }
    }

    // Backward pass for CPM Total Float
    let project_end = wps
        .iter()
        .filter_map(|w| w.due_date.as_deref().and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()))
        .max();

    let mut late_finish: Vec<Option<NaiveDate>> = vec![project_end; wps.len()];
    if let Some(pend) = project_end {
        for _ in 0..passes {
            let mut changed = false;
            for &(u, v, lag) in &precedes {
                let succ_due = late_finish[v].unwrap_or(pend);
                let succ_dur = if wps[v].wp_type == WorkPackageType::Milestone {
                    0
                } else {
                    (wps[v].duration_working_days - 1).max(0)
                };
                let succ_ls = cal.add_working_days(succ_due, -succ_dur);
                let candidate_lf = cal.add_working_days(succ_ls, -(1 + lag));
                if late_finish[u].map_or(true, |cur| candidate_lf < cur) {
                    late_finish[u] = Some(candidate_lf);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }

    let mut critical_ids = Vec::new();
    for (i, w) in wps.iter_mut().enumerate() {
        let early_finish = w
            .due_date
            .as_deref()
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok());
        let lf = late_finish[i];
        let float_days = match (early_finish, lf) {
            (Some(ef), Some(l)) if l >= ef => cal.working_days_between(ef, l).saturating_sub(1),
            _ => 0,
        };
        w.total_float_days = float_days;
        w.is_critical = early_finish.is_some() && float_days == 0;
        if w.is_critical {
            critical_ids.push(w.id.clone());
        }
    }

    CpmSummary {
        rescheduled_count: rescheduled,
        critical_ids,
        project_finish_date: project_end.map(|d| d.format("%Y-%m-%d").to_string()),
    }
}
