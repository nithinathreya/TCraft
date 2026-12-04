//! SmartFind Universal Search Engine
//! In-memory trigram & inverted-index fuzzy search across Ledgers, Vouchers, Stock Items, and Employees.

use crate::models::Company;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SearchEntityKind {
    Ledger,
    Voucher,
    StockItem,
    Employee,
}

impl SearchEntityKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Ledger => "Ledger",
            Self::Voucher => "Voucher",
            Self::StockItem => "Stock Item",
            Self::Employee => "Employee",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SearchHit {
    pub kind: SearchEntityKind,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub score: f64,
}

#[derive(Debug, Clone)]
struct IndexedDoc {
    kind: SearchEntityKind,
    id: String,
    title: String,
    subtitle: String,
    searchable_lower: String,
    trigrams: HashSet<String>,
}

pub struct SmartFindIndex {
    docs: Vec<IndexedDoc>,
    trigram_postings: HashMap<String, Vec<usize>>,
}

fn extract_trigrams(s: &str) -> HashSet<String> {
    let normalized = format!("  {}  ", s.to_lowercase());
    let chars: Vec<char> = normalized.chars().collect();
    let mut set = HashSet::new();
    if chars.len() >= 3 {
        for win in chars.windows(3) {
            let tri: String = win.iter().collect();
            set.insert(tri);
        }
    }
    set
}

impl SmartFindIndex {
    pub fn build(company: &Company) -> Self {
        let mut docs = Vec::new();

        for l in &company.ledgers {
            let searchable = format!(
                "{} {} {} {} {} {:.2}",
                l.name, l.group, l.gstin, l.state, l.pan, l.opening_balance
            )
            .to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::Ledger,
                id: l.id.clone(),
                title: l.name.clone(),
                subtitle: format!("{} | GSTIN: {} | Op: ₹ {:.2}", l.group, if l.gstin.is_empty() { "-" } else { &l.gstin }, l.opening_balance),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for v in &company.vouchers {
            let items_desc: String = v
                .items
                .iter()
                .map(|i| format!("{} {}", i.description, i.hsn_sac))
                .collect::<Vec<_>>()
                .join(" ");
            let searchable = format!(
                "{} {} {} {:.2} {} {} {} {}",
                v.voucher_number,
                v.voucher_type.label(),
                v.date,
                v.grand_total,
                v.narration,
                v.eway_bill_no,
                v.irn,
                items_desc
            )
            .to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::Voucher,
                id: v.id.clone(),
                title: format!("{} ({})", v.voucher_number, v.voucher_type.label()),
                subtitle: format!("{} | ₹ {:.2} | {}", v.date, v.grand_total, v.narration),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for it in &company.stock_items {
            let searchable = format!(
                "{} {} {} {} {:.2}",
                it.name, it.hsn_sac, it.group, it.godown, it.standard_selling_price
            )
            .to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::StockItem,
                id: it.id.clone(),
                title: it.name.clone(),
                subtitle: format!("HSN: {} | GST: {:.0}% | Rate: ₹ {:.2}", it.hsn_sac, it.gst_rate, it.standard_selling_price),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for emp in &company.employees {
            let searchable = format!(
                "{} {} {} {} {}",
                emp.name, emp.designation, emp.group, emp.pan, emp.uan
            )
            .to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::Employee,
                id: emp.id.clone(),
                title: emp.name.clone(),
                subtitle: format!("{} ({}) | Basic: ₹ {:.2}", emp.designation, emp.group, emp.monthly_basic),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        let mut trigram_postings: HashMap<String, Vec<usize>> = HashMap::new();
        for (idx, doc) in docs.iter().enumerate() {
            for tri in &doc.trigrams {
                trigram_postings.entry(tri.clone()).or_default().push(idx);
            }
        }

        Self {
            docs,
            trigram_postings,
        }
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<SearchHit> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let q_tris = extract_trigrams(&q);
        let mut candidate_overlap: HashMap<usize, usize> = HashMap::new();
        for tri in &q_tris {
            if let Some(postings) = self.trigram_postings.get(tri) {
                for &doc_idx in postings {
                    *candidate_overlap.entry(doc_idx).or_insert(0) += 1;
                }
            }
        }

        // Also include substring matches even for short 1-2 char queries
        if q.len() < 3 {
            for (idx, doc) in self.docs.iter().enumerate() {
                if doc.searchable_lower.contains(&q) {
                    candidate_overlap.entry(idx).or_insert(1);
                }
            }
        }

        let mut hits: Vec<SearchHit> = candidate_overlap
            .into_iter()
            .filter_map(|(idx, overlap)| {
                let doc = &self.docs[idx];
                let exact_bonus = if doc.searchable_lower.contains(&q) {
                    1.0
                } else {
                    0.0
                };
                let union = (q_tris.len() + doc.trigrams.len()).saturating_sub(overlap).max(1);
                let jaccard = overlap as f64 / union as f64;
                let score = exact_bonus + jaccard;
                if exact_bonus > 0.0 || jaccard >= 0.08 {
                    Some(SearchHit {
                        kind: doc.kind.clone(),
                        id: doc.id.clone(),
                        title: doc.title.clone(),
                        subtitle: doc.subtitle.clone(),
                        score,
                    })
                } else {
                    None
                }
            })
            .collect();

        hits.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        hits.truncate(limit);
        hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_default_workspace;

    #[test]
    fn test_smart_find_fuzzy_and_exact_queries() {
        let ws = create_default_workspace();
        let idx = SmartFindIndex::build(&ws.companies[0]);

        // Exact partial GSTIN / name / amount
        let gst_hits = idx.search("27AAACB", 10);
        assert!(!gst_hits.is_empty());

        // Fuzzy query with typo ("Shre Gnesh" or "HDFC Bnk")
        let fuzzy_hits = idx.search("HDFC Bnk", 10);
        assert!(fuzzy_hits.iter().any(|h| h.title.contains("HDFC")));
    }
}
