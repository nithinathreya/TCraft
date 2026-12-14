//! Company JSON Data Exchange (export/import envelope with deduplication).

use crate::models::{Company, Ledger, StockItem, Voucher};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TcraftJsonEnvelope {
    pub schema_version: String,
    pub exported_at: String,
    pub company_name: String,
    pub gstin: String,
    pub ledgers: Vec<Ledger>,
    pub stock_items: Vec<StockItem>,
    pub vouchers: Vec<Voucher>,
}

pub fn export_company_to_json(company: &Company) -> Result<String, String> {
    let env = TcraftJsonEnvelope {
        schema_version: "tcraft-json-1.0".into(),
        exported_at: chrono::Utc::now().to_rfc3339(),
        company_name: company.name.clone(),
        gstin: company.features.gstin.clone(),
        ledgers: company.ledgers.clone(),
        stock_items: company.stock_items.clone(),
        vouchers: company.vouchers.clone(),
    };
    serde_json::to_string_pretty(&env).map_err(|e| format!("JSON serialize failed: {e}"))
}

pub fn import_company_from_json(
    company: &mut Company,
    raw: &str,
) -> Result<(usize, usize, usize), String> {
    let env: TcraftJsonEnvelope =
        serde_json::from_str(raw).map_err(|e| format!("Invalid TCraft JSON: {e}"))?;
    let mut l_added = 0;
    for l in env.ledgers {
        if !company.ledgers.iter().any(|x| x.name.eq_ignore_ascii_case(&l.name)) {
            company.ledgers.push(l);
            l_added += 1;
        }
    }
    let mut s_added = 0;
    for s in env.stock_items {
        if !company.stock_items.iter().any(|x| x.name.eq_ignore_ascii_case(&s.name)) {
            company.stock_items.push(s);
            s_added += 1;
        }
    }
    let mut v_added = 0;
    for v in env.vouchers {
        if !company.vouchers.iter().any(|x| x.id == v.id) {
            company.vouchers.push(v);
            v_added += 1;
        }
    }
    Ok((l_added, s_added, v_added))
}
