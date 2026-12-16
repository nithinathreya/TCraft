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
    Partner,
    ProductVariant,
    Activity,
    FixedAsset,
    BillOfEntry,
    StockPicking,
    StockLot,
    CrmLead,
    SalesOrder,
    BillOfMaterial,
    ManufacturingOrder,
    PurchaseOrder,
    HrEmployee,
    ExpenseClaim,
    ProjectTask,
    HelpdeskTicket,
    MarketingCampaign,
}

impl SearchEntityKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Ledger => "Ledger",
            Self::Voucher => "Voucher",
            Self::StockItem => "Stock Item",
            Self::Employee => "Employee",
            Self::Partner => "Partner",
            Self::ProductVariant => "Product Variant",
            Self::Activity => "Activity",
            Self::FixedAsset => "Fixed Asset",
            Self::BillOfEntry => "Bill of Entry",
            Self::StockPicking => "Stock Picking",
            Self::StockLot => "Lot / Serial",
            Self::CrmLead => "CRM Opportunity",
            Self::SalesOrder => "Sales Order",
            Self::BillOfMaterial => "Bill of Material",
            Self::ManufacturingOrder => "Manufacturing Order",
            Self::PurchaseOrder => "Purchase Order",
            Self::HrEmployee => "HR Employee",
            Self::ExpenseClaim => "Expense Claim",
            Self::ProjectTask => "Project Task",
            Self::HelpdeskTicket => "Helpdesk Ticket",
            Self::MarketingCampaign => "Marketing Campaign",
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

pub type Trigram = [char; 3];

#[derive(Debug, Clone)]
struct IndexedDoc {
    kind: SearchEntityKind,
    id: String,
    title: String,
    subtitle: String,
    searchable_lower: String,
    trigrams: HashSet<Trigram>,
}

pub struct SmartFindIndex {
    docs: Vec<IndexedDoc>,
    trigram_postings: HashMap<Trigram, Vec<usize>>,
}

fn extract_trigrams(s: &str) -> HashSet<Trigram> {
    let normalized = format!("  {}  ", s.to_lowercase());
    let chars: Vec<char> = normalized.chars().collect();
    let mut set = HashSet::with_capacity(chars.len());
    if chars.len() >= 3 {
        for win in chars.windows(3) {
            set.insert([win[0], win[1], win[2]]);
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

        for p in &company.partners {
            let searchable = format!("{} {} {} {} {}", p.name, p.legal_name, p.gstin, p.email, p.phone).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::Partner,
                id: p.id.clone(),
                title: p.name.clone(),
                subtitle: format!("{} | GSTIN: {} | {}", p.partner_type.label(), if p.gstin.is_empty() { "-" } else { &p.gstin }, p.email),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for pv in &company.product_variants {
            let searchable = format!("{} {} {} {}", pv.sku, pv.barcode, pv.attr_combo, pv.sale_price).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::ProductVariant,
                id: pv.id.clone(),
                title: format!("{} ({})", pv.sku, pv.attr_combo),
                subtitle: format!("Barcode: {} | Sale: ₹ {:.2}", pv.barcode, pv.sale_price),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for act in &company.scheduled_activities {
            let searchable = format!("{} {} {} {}", act.summary, act.entity_type, act.due_date, act.state.label()).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::Activity,
                id: act.id.clone(),
                title: act.summary.clone(),
                subtitle: format!("{} · {} · Due {}", act.entity_type, act.state.label(), act.due_date),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for fa in &company.fixed_assets {
            let searchable = format!("{} {} {} {}", fa.code, fa.name, fa.category, fa.acquisition_date).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::FixedAsset,
                id: fa.id.clone(),
                title: format!("{} ({})", fa.name, fa.code),
                subtitle: format!("{} · Original ₹{:.2}", fa.category, fa.original_value),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for boe in &company.bills_of_entry {
            let searchable = format!("{} {} {} {}", boe.boe_number, boe.port_code, boe.supplier_name, boe.boe_date).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::BillOfEntry,
                id: boe.id.clone(),
                title: format!("BOE {}", boe.boe_number),
                subtitle: format!("Port {} · {} · Duty ₹{:.2}", boe.port_code, boe.supplier_name, boe.total_customs_duty),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for pk in &company.stock_pickings {
            let searchable = format!("{} {} {} {}", pk.name, pk.partner_name, pk.origin, pk.picking_type.label()).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::StockPicking,
                id: pk.id.clone(),
                title: pk.name.clone(),
                subtitle: format!("{} · {} · {}", pk.picking_type.label(), pk.partner_name, pk.state.label()),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for lot in &company.stock_lots {
            let searchable = format!("{} {} {:?}", lot.code, lot.product_name, lot.tracking_type).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::StockLot,
                id: lot.id.clone(),
                title: lot.code.clone(),
                subtitle: format!("{} · {:?}", lot.product_name, lot.tracking_type),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for lead in &company.crm_leads {
            let searchable = format!("{} {} {} {}", lead.title, lead.partner_name, lead.assignee_name, lead.source).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::CrmLead,
                id: lead.id.clone(),
                title: lead.title.clone(),
                subtitle: format!("{} · ₹{} ({}%)", lead.partner_name, lead.expected_revenue, lead.probability),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for so in &company.sales_orders {
            let searchable = format!("{} {} {}", so.number, so.partner_name, so.state.label()).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::SalesOrder,
                id: so.id.clone(),
                title: so.number.clone(),
                subtitle: format!("{} · {}", so.partner_name, so.state.label()),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for bom in &company.boms {
            let searchable = format!("{} {} {:?}", bom.code, bom.product_name, bom.bom_type).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::BillOfMaterial,
                id: bom.id.clone(),
                title: bom.code.clone(),
                subtitle: format!("{} · v{}", bom.product_name, bom.version),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for mo in &company.manufacturing_orders {
            let searchable = format!("{} {} {}", mo.number, mo.product_name, mo.state.label()).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::ManufacturingOrder,
                id: mo.id.clone(),
                title: mo.number.clone(),
                subtitle: format!("{} · {} ({})", mo.product_name, mo.qty_to_produce, mo.state.label()),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for po in &company.purchase_orders {
            let searchable = format!("{} {} {}", po.number, po.vendor_name, po.state.label()).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::PurchaseOrder,
                id: po.id.clone(),
                title: po.number.clone(),
                subtitle: format!("{} · {}", po.vendor_name, po.state.label()),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for emp in &company.hr_employees {
            let searchable = format!("{} {} {}", emp.name, emp.badge_code, emp.skills.join(" ")).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::HrEmployee,
                id: emp.id.clone(),
                title: emp.name.clone(),
                subtitle: format!("{} · {}", emp.badge_code, emp.skills.join(", ")),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for exp in &company.expense_claims {
            let searchable = format!("{} {} {}", exp.employee_name, exp.category, exp.description).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::ExpenseClaim,
                id: exp.id.clone(),
                title: exp.description.clone(),
                subtitle: format!("{} · ₹{} ({})", exp.employee_name, exp.amount, exp.state.label()),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for tsk in &company.project_tasks {
            let searchable = format!("{} {} {}", tsk.title, tsk.assignees.join(" "), tsk.tags.join(" ")).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::ProjectTask,
                id: tsk.id.clone(),
                title: tsk.title.clone(),
                subtitle: format!("{} · {}/{}h", tsk.assignees.join(", "), tsk.effective_hours, tsk.planned_hours),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for tk in &company.helpdesk_tickets {
            let searchable = format!("{} {} {} {}", tk.number, tk.title, tk.customer_name, tk.stage).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::HelpdeskTicket,
                id: tk.id.clone(),
                title: format!("{} — {}", tk.number, tk.title),
                subtitle: format!("{} · {}", tk.customer_name, tk.stage),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        for ec in &company.email_campaigns {
            let searchable = format!("{} {} {}", ec.name, ec.subject, ec.utm_campaign).to_lowercase();
            docs.push(IndexedDoc {
                kind: SearchEntityKind::MarketingCampaign,
                id: ec.id.clone(),
                title: ec.name.clone(),
                subtitle: format!("Email · {} · {} sent", ec.state.label(), ec.sent_count),
                trigrams: extract_trigrams(&searchable),
                searchable_lower: searchable,
            });
        }

        let mut trigram_postings: HashMap<Trigram, Vec<usize>> = HashMap::new();
        for (idx, doc) in docs.iter().enumerate() {
            for &tri in &doc.trigrams {
                trigram_postings.entry(tri).or_default().push(idx);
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
