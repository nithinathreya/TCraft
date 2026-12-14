//! CRM Pipeline, Stages, Teams, Leads & Opportunities.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
pub use tcraft_core::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrmStage {
    pub id: String,
    pub name: String,
    pub seq: i32,
    pub is_won: bool,
    pub probability_pct: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalesTeam {
    pub id: String,
    pub name: String,
    pub leader_name: String,
    pub member_names: Vec<String>,
    pub invoiced_target: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeadKind {
    Lead,
    Opportunity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrmLead {
    pub id: String,
    pub kind: LeadKind,
    pub title: String,
    pub partner_id: Option<String>,
    pub partner_name: String,
    pub email: String,
    pub phone: String,
    pub expected_revenue: Decimal,
    pub probability: Decimal,
    pub stage_id: String,
    pub team_id: String,
    pub assignee_name: String,
    pub source: String,
    pub lost_reason: Option<String>,
    pub score: i32,
    pub has_overdue_activity: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeadAssignmentRule {
    pub id: String,
    pub source_keyword: String,
    pub min_revenue: Decimal,
    pub team_id: String,
    pub assignee_name: String,
}

/// Applies the first matching rule to assign `team_id` and `assignee_name` on a `CrmLead`.
pub fn assign_lead_by_rules(lead: &mut CrmLead, rules: &[LeadAssignmentRule]) -> bool {
    let src = lead.source.to_lowercase();
    for r in rules {
        let kw_match = r.source_keyword.is_empty() || src.contains(&r.source_keyword.to_lowercase());
        if kw_match && lead.expected_revenue >= r.min_revenue {
            lead.team_id = r.team_id.clone();
            lead.assignee_name = r.assignee_name.clone();
            return true;
        }
    }
    false
}

/// Finds pairs of duplicate lead indices sharing non-empty email or phone.
pub fn find_duplicate_leads(leads: &[CrmLead]) -> Vec<(usize, usize)> {
    let mut dupes = Vec::new();
    for i in 0..leads.len() {
        for j in (i + 1)..leads.len() {
            let email_match = !leads[i].email.trim().is_empty()
                && leads[i].email.eq_ignore_ascii_case(leads[j].email.trim());
            let phone_match = !leads[i].phone.trim().is_empty()
                && leads[i].phone.trim() == leads[j].phone.trim();
            if email_match || phone_match {
                dupes.push((i, j));
            }
        }
    }
    dupes
}

/// Merges `merge_idx` into `keep_idx`, summing expected revenue and retaining non-empty contact info.
pub fn merge_leads(leads: &mut Vec<CrmLead>, keep_idx: usize, merge_idx: usize) -> Result<(), String> {
    if keep_idx >= leads.len() || merge_idx >= leads.len() || keep_idx == merge_idx {
        return Err("Invalid lead indices for merge".to_string());
    }
    let secondary = leads[merge_idx].clone();
    let primary = &mut leads[keep_idx];
    primary.expected_revenue += secondary.expected_revenue;
    if primary.email.trim().is_empty() {
        primary.email = secondary.email;
    }
    if primary.phone.trim().is_empty() {
        primary.phone = secondary.phone;
    }
    primary.score = primary.score.max(secondary.score);
    leads.remove(merge_idx);
    Ok(())
}

/// Computes weighted expected revenue forecast across active (non-lost) opportunities.
pub fn weighted_revenue_forecast(leads: &[CrmLead]) -> Decimal {
    let hundred = Decimal::from(100);
    leads
        .iter()
        .filter(|l| l.lost_reason.is_none())
        .map(|l| (l.expected_revenue * l.probability / hundred).round_dp(2))
        .sum()
}

pub fn stage_totals(stages: &[CrmStage], leads: &[CrmLead]) -> Vec<(String, Decimal, usize)> {
    stages
        .iter()
        .map(|st| {
            let mut sum = Decimal::ZERO;
            let mut count = 0usize;
            for l in leads.iter().filter(|l| l.stage_id == st.id && l.lost_reason.is_none()) {
                sum += l.expected_revenue;
                count += 1;
            }
            (st.id.clone(), sum, count)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crm_assignment_merge_and_forecast() {
        let mut leads = vec![
            CrmLead {
                id: "l1".into(),
                kind: LeadKind::Opportunity,
                title: "ERP Rollout".into(),
                partner_id: None,
                partner_name: "Acme Corp".into(),
                email: "ops@acme.in".into(),
                phone: "9876543210".into(),
                expected_revenue: Decimal::from(100000),
                probability: Decimal::from(50),
                stage_id: "st_prop".into(),
                team_id: String::new(),
                assignee_name: String::new(),
                source: "Website".into(),
                lost_reason: None,
                score: 80,
                has_overdue_activity: false,
            },
            CrmLead {
                id: "l2".into(),
                kind: LeadKind::Lead,
                title: "Acme Followup".into(),
                partner_id: None,
                partner_name: "Acme Corp".into(),
                email: "ops@acme.in".into(),
                phone: String::new(),
                expected_revenue: Decimal::from(20000),
                probability: Decimal::from(50),
                stage_id: "st_new".into(),
                team_id: String::new(),
                assignee_name: String::new(),
                source: "Referral".into(),
                lost_reason: None,
                score: 60,
                has_overdue_activity: false,
            },
        ];
        let rules = vec![LeadAssignmentRule {
            id: "r1".into(),
            source_keyword: "web".into(),
            min_revenue: Decimal::from(50000),
            team_id: "tm_ent".into(),
            assignee_name: "Aarav".into(),
        }];
        assert!(assign_lead_by_rules(&mut leads[0], &rules));
        assert_eq!(leads[0].assignee_name, "Aarav");

        let dupes = find_duplicate_leads(&leads);
        assert_eq!(dupes, vec![(0, 1)]);
        merge_leads(&mut leads, 0, 1).unwrap();
        assert_eq!(leads.len(), 1);
        assert_eq!(leads[0].expected_revenue, Decimal::from(120000));
        assert_eq!(weighted_revenue_forecast(&leads), Decimal::from(60000));
    }
}
