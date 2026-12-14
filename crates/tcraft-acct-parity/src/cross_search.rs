use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchEntityKind {
    Ledger,
    Voucher,
    StockItem,
    Employee,
    BankAccount,
    Report,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceSearchEntry {
    pub kind: SearchEntityKind,
    pub company_id: String,
    pub company_name: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceSearchHit {
    pub kind: SearchEntityKind,
    pub company_id: String,
    pub company_name: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub score: i32,
}

/// Built-in static reports available in cross-company SmartFind.
pub fn builtin_report_entries(company_id: &str, company_name: &str) -> Vec<WorkspaceSearchEntry> {
    let reports = [
        ("BalanceSheet", "Balance Sheet"),
        ("ProfitAndLoss", "Profit & Loss"),
        ("TrialBalance", "Trial Balance"),
        ("CashFlowStatement", "Cash Flow Statement"),
        ("GstReturns", "GSTR-1 / GSTR-3B / IMS"),
        ("Gstr2bReconcile", "GSTR-2B Reconciliation"),
        ("BillOutstanding", "Bills Receivable / Payable"),
        ("RatioAnalysis", "Ratio Analysis"),
        ("EditLog", "Audit Edit Log"),
    ];
    reports
        .into_iter()
        .map(|(id, title)| WorkspaceSearchEntry {
            kind: SearchEntityKind::Report,
            company_id: company_id.to_string(),
            company_name: company_name.to_string(),
            id: id.to_string(),
            title: title.to_string(),
            subtitle: "Report".to_string(),
        })
        .collect()
}

/// Searches across all companies and built-in reports, boosting active company hits by 1.5x.
pub fn search_workspace_entries(
    entries: &[WorkspaceSearchEntry],
    active_company_id: &str,
    query: &str,
    limit: usize,
) -> Vec<WorkspaceSearchHit> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<WorkspaceSearchHit> = entries
        .iter()
        .filter_map(|e| {
            let t = e.title.to_lowercase();
            let s = e.subtitle.to_lowercase();
            let base = if t == q {
                100
            } else if t.starts_with(&q) {
                80
            } else if t.contains(&q) {
                60
            } else if s.contains(&q) {
                35
            } else {
                return None;
            };
            let boosted = if e.company_id == active_company_id {
                base + (base / 2)
            } else {
                base
            };
            Some(WorkspaceSearchHit {
                kind: e.kind,
                company_id: e.company_id.clone(),
                company_name: e.company_name.clone(),
                id: e.id.clone(),
                title: e.title.clone(),
                subtitle: e.subtitle.clone(),
                score: boosted,
            })
        })
        .collect();
    hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.title.cmp(&b.title)));
    hits.truncate(limit);
    hits
}
