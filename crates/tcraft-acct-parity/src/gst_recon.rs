use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImsAction {
    Pending,
    Accept,
    Reject,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImsRecord {
    pub id: String,
    pub invoice_type: String, // B2B, B2BA, CDNR, CDNRA, B2BDNA
    pub supplier_gstin: String,
    pub invoice_no: String,
    pub portal_taxable: Decimal,
    pub portal_tax_total: Decimal,
    pub books_tax_total: Option<Decimal>,
    pub action: ImsAction,
    pub declared_itc_reduction: Decimal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImsReconcileSummary {
    pub matched_count: usize,
    pub mismatched_count: usize,
    pub eligible_itc: Decimal,
    pub total_itc_reduction: Decimal,
}

pub fn reconcile_gstr2b_ims(records: &[ImsRecord]) -> ImsReconcileSummary {
    let mut matched = 0usize;
    let mut mismatched = 0usize;
    let mut eligible = Decimal::ZERO;
    let mut reduction = Decimal::ZERO;
    for r in records {
        match r.books_tax_total {
            Some(bt) if (bt - r.portal_tax_total).abs() <= Decimal::ONE => matched += 1,
            _ => mismatched += 1,
        }
        if r.action == ImsAction::Accept {
            let red = r.declared_itc_reduction.max(Decimal::ZERO);
            eligible += (r.portal_tax_total - red).max(Decimal::ZERO);
            reduction += red;
        }
    }
    ImsReconcileSummary {
        matched_count: matched,
        mismatched_count: mismatched,
        eligible_itc: eligible.round_dp(2),
        total_itc_reduction: reduction.round_dp(2),
    }
}
