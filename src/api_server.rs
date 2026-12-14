//! Native JSON Data Exchange (Serde & Axum) & Async Bank Webhook Engine (Tokio mpsc)

use crate::accounting::{compute_financials, LedgerBalanceCache};
use crate::auth::{constant_time_eq, csprng_hex, hmac_sha256};
use crate::gst::{compute_gstr1, compute_gstr3b};
use crate::models::{DrCr, GroupNature, Ledger, UserRole, Voucher, WorkspaceData};
use crate::sqlite_store::{load_workspace_from_sqlite, save_workspace_to_sqlite};
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Html;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tokio::sync::mpsc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BankWebhookEvent {
    pub event_id: String,
    pub bank_ref: String,
    pub amount: f64,
    pub drcr: DrCr,
    pub date: String,
    pub narration: String,
}

#[derive(Debug, Serialize)]
pub struct ApiFinancialsResponse {
    pub company_name: String,
    pub total_assets: f64,
    pub total_liabilities: f64,
    pub gross_profit: f64,
    pub net_profit: f64,
    pub sales_total: f64,
    pub purchase_total: f64,
    pub cash_and_bank: f64,
}

pub struct ApiState {
    pub db_path: PathBuf,
    pub workspace: RwLock<WorkspaceData>,
    pub balance_cache: LedgerBalanceCache,
    pub webhook_tx: mpsc::Sender<BankWebhookEvent>,
    pub webhook_secret: String,
    pub processed_webhooks: RwLock<Vec<String>>,
}

impl ApiState {
    pub fn new(
        db_path: PathBuf,
        ws: WorkspaceData,
        webhook_tx: mpsc::Sender<BankWebhookEvent>,
        webhook_secret: String,
    ) -> Self {
        let cache = LedgerBalanceCache::new();
        if let Some(c) = ws.companies.first() {
            cache.refresh(c);
        }
        Self {
            db_path,
            workspace: RwLock::new(ws),
            balance_cache: cache,
            webhook_tx,
            webhook_secret,
            processed_webhooks: RwLock::new(Vec::new()),
        }
    }
}

pub fn compute_webhook_signature(secret: &str, payload: &str) -> String {
    let digest = hmac_sha256(secret.as_bytes(), payload.as_bytes());
    digest.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn webhook_canonical_payload(event: &BankWebhookEvent) -> String {
    format!("{}:{}:{:.2}:{}", event.event_id, event.bank_ref, event.amount, event.date)
}

pub fn build_api_router(state: Arc<ApiState>) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/api/v1/ledgers", get(get_ledgers_handler).post(post_ledger_handler))
        .route("/api/v1/vouchers", get(get_vouchers_handler).post(post_voucher_handler))
        .route("/api/v1/reports/financials", get(get_financials_handler))
        .route("/api/v1/webhooks/bank", post(post_bank_webhook_handler))
        .route("/api/v1/workspace", get(get_workspace_handler))
        .route("/api/v1/workspace/sync", post(post_workspace_sync_handler))
        .route("/api/v1/partners", get(get_partners_handler).post(post_partner_handler))
        .route("/api/partners", get(get_partners_handler).post(post_partner_handler))
        .route("/api/v1/products", get(get_products_handler))
        .route("/api/v1/products/variants", get(get_product_variants_handler).post(post_product_variant_handler))
        .route("/api/products/variants", get(get_product_variants_handler).post(post_product_variant_handler))
        .route("/api/v1/activities", get(get_activities_handler).post(post_activity_handler))
        .route("/api/activities", get(get_activities_handler).post(post_activity_handler))
        .route("/api/attachments", axum::routing::post(post_attachment_handler))
        .route("/api/v1/fixed-assets", get(get_fixed_assets_handler))
        .route("/api/v1/cash-flow", get(get_cash_flow_handler))
        .route("/api/v1/gstr2b-reconcile", get(get_gstr2b_reconcile_handler))
        .route("/api/v1/stock-locations", get(get_stock_locations_handler))
        .route("/api/v1/stock-pickings", get(get_stock_pickings_handler))
        .route("/api/v1/reordering-forecast", get(get_reordering_forecast_handler))
        .route("/api/v1/crm-leads", get(get_crm_leads_handler))
        .route("/api/v1/sales-orders", get(get_sales_orders_handler))
        .route("/api/v1/pos/sync", axum::routing::post(post_pos_sync_handler))
        .route("/api/pos/sync", axum::routing::post(post_pos_sync_handler))
        .route("/portal/quote/{token}", get(get_portal_quote_html_handler))
        .route("/portal/quote/{token}/sign", axum::routing::post(post_portal_quote_sign_handler))
        .route("/api/v1/manufacturing-orders", get(get_manufacturing_orders_handler))
        .route("/api/v1/work-centers", get(get_work_centers_handler))
        .route("/api/v1/purchase-orders", get(get_purchase_orders_handler))
        .route("/api/v1/three-way-match", get(get_three_way_match_handler))
        .route("/api/v1/hr/employees", get(get_hr_employees_handler))
        .route("/api/v1/hr/expense-claims", get(get_hr_expense_claims_handler))
        .route("/api/v1/projects", get(get_projects_handler))
        .route("/api/v1/helpdesk-tickets", get(get_helpdesk_tickets_handler))
        .route("/api/v1/marketing/campaigns", get(get_marketing_campaigns_handler))
        .route("/api/v1/marketing/unsubscribe", axum::routing::post(post_marketing_unsubscribe_handler))
        .route("/api/mkt/click/{delivery_id}", get(get_mkt_click_handler))
        .route("/api/mkt/open/{delivery_id}", get(get_mkt_open_pixel_handler))
        .route("/api/mkt/unsub/{contact_id}/{hmac_sig}", get(get_mkt_unsub_hmac_handler).post(get_mkt_unsub_hmac_handler))
        .route("/api/mkt/sms/webhook/{provider}", post(post_mkt_sms_webhook_handler))
        .route("/ws/events", get(ws_events_handler))
        .route("/reports", get(report_dashboard_html))
        .route("/reports/balance-sheet", get(report_balance_sheet_html))
        .route("/reports/pnl", get(report_pnl_html))
        .route("/reports/trial-balance", get(report_trial_balance_html))
        .route("/reports/gst", get(report_gst_html))
        .route("/reports/daybook", get(report_daybook_html))
        .route("/reports/invoice/:id", get(report_invoice_html))
        .with_state(state)
}

fn extract_token(headers: &HeaderMap, query: &HashMap<String, String>) -> Option<String> {
    if let Some(tok) = query.get("token").map(|s| s.trim()).filter(|s| !s.is_empty()) {
        return Some(tok.to_string());
    }
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        if let Some(rest) = auth.strip_prefix("Bearer ").or_else(|| auth.strip_prefix("bearer ")) {
            let t = rest.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn authorize_remote_request(
    ws: &WorkspaceData,
    headers: &HeaderMap,
    query: &HashMap<String, String>,
    require_write: bool,
) -> Result<Option<String>, (StatusCode, String)> {
    let active_grants: Vec<_> = ws.remote_grants.iter().filter(|g| g.active).collect();
    let token = extract_token(headers, query);
    if active_grants.is_empty() {
        if ws.lan_bind_all_interfaces {
            return Err((
                StatusCode::UNAUTHORIZED,
                "LAN mode requires at least one active Remote Access Token".to_string(),
            ));
        }
        return Ok(token);
    }
    let tok = token.ok_or((
        StatusCode::UNAUTHORIZED,
        "Remote access token required (?token=... or Authorization: Bearer ...)".to_string(),
    ))?;
    let grant = active_grants
        .into_iter()
        .find(|g| constant_time_eq(g.token.as_bytes(), tok.as_bytes()))
        .ok_or((StatusCode::UNAUTHORIZED, "Invalid or revoked access token".to_string()))?;
    if require_write
        && (grant.read_only
            || !matches!(
                grant.role,
                UserRole::Admin | UserRole::Accountant
            ))
    {
        return Err((
            StatusCode::FORBIDDEN,
            format!("Token '{}' ({}) is Read-Only", grant.label, grant.role.label()),
        ));
    }
    Ok(Some(tok))
}

fn redact_workspace_secrets(ws: &mut WorkspaceData) {
    for u in &mut ws.auth_users {
        u.password_hash = "[REDACTED]".into();
        u.salt = "[REDACTED]".into();
    }
    for g in &mut ws.remote_grants {
        g.token = "[REDACTED]".into();
    }
    for db in &mut ws.remote_dbs {
        if !db.auth_token_or_password.is_empty() {
            db.auth_token_or_password = "[REDACTED]".into();
        }
    }
    for cc in &mut ws.cloud_connectors {
        if !cc.access_token.is_empty() {
            cc.access_token = "[REDACTED]".into();
        }
    }
    if !ws.whatsapp.cloud_api_token.is_empty() {
        ws.whatsapp.cloud_api_token = "[REDACTED]".into();
    }
    for c in &mut ws.companies {
        if !c.portals.gst_gsp_client_secret.is_empty() {
            c.portals.gst_gsp_client_secret = "[REDACTED]".into();
        }
        if !c.portals.webhook_secret.is_empty() {
            c.portals.webhook_secret = "[REDACTED]".into();
        }
    }
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn render_report_shell(title: &str, company_name: &str, token: Option<&str>, body: &str) -> Html<String> {
    let q = token.map(|t| format!("?token={}", html_esc(t))).unwrap_or_default();
    Html(format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} — {company}</title>
<style>
  body {{ font-family: -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", sans-serif; margin: 0; background: #f5f7fa; color: #0f172a; }}
  header {{ background: #0e5c94; color: #fff; padding: 14px 22px; display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 12px; }}
  nav a {{ color: #e0f2fe; text-decoration: none; margin-right: 14px; font-weight: 600; font-size: 14px; }}
  nav a:hover {{ color: #fff; text-decoration: underline; }}
  main {{ max-width: 1100px; margin: 22px auto; padding: 0 16px; }}
  .card {{ background: #fff; border: 1px solid #e2e8f0; border-radius: 8px; padding: 16px; margin-bottom: 16px; box-shadow: 0 1px 2px rgba(0,0,0,.04); }}
  .kpis {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 12px; margin-bottom: 16px; }}
  .kpi-val {{ font-size: 22px; font-weight: 700; color: #0e5c94; margin-top: 6px; }}
  table {{ width: 100%; border-collapse: collapse; font-size: 14px; }}
  th, td {{ text-align: left; padding: 8px 10px; border-bottom: 1px solid #e2e8f0; }}
  th {{ background: #f8fafc; color: #334155; }}
  .num {{ text-align: right; font-variant-numeric: tabular-nums; }}
  @media print {{ header, nav {{ display: none; }} body {{ background: #fff; }} }}
</style>
</head>
<body>
<header>
  <div><strong>TCraft Browser Reports</strong> · {company}</div>
  <nav>
    <a href="/reports{q}">Dashboard</a>
    <a href="/reports/balance-sheet{q}">Balance Sheet</a>
    <a href="/reports/pnl{q}">Profit &amp; Loss</a>
    <a href="/reports/trial-balance{q}">Trial Balance</a>
    <a href="/reports/gst{q}">GST Summary</a>
    <a href="/reports/daybook{q}">Day Book</a>
  </nav>
</header>
<main>{body}</main>
</body>
</html>"#,
        title = html_esc(title),
        company = html_esc(company_name),
        q = q,
        body = body
    ))
}

async fn get_workspace_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<WorkspaceData>, (StatusCode, String)> {
    let mut ws = state.workspace.read().unwrap_or_else(|e| e.into_inner()).clone();
    authorize_remote_request(&ws, &headers, &query, false)?;
    redact_workspace_secrets(&mut ws);
    Ok(Json(ws))
}

async fn post_workspace_sync_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    Json(mut incoming): Json<WorkspaceData>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if incoming.companies.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Workspace must contain at least one company".into()));
    }
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, true)?;
    // Preserve host-side auth, grants, and credentials so remote peers cannot escalate privileges or wipe secrets.
    incoming.auth_users = ws.auth_users.clone();
    incoming.remote_grants = ws.remote_grants.clone();
    incoming.remote_dbs = ws.remote_dbs.clone();
    incoming.cloud_connectors = ws.cloud_connectors.clone();
    incoming.whatsapp.cloud_api_token = ws.whatsapp.cloud_api_token.clone();
    for c in &mut incoming.companies {
        if let Some(existing) = ws.companies.iter().find(|ec| ec.id == c.id) {
            if c.portals.gst_gsp_client_secret == "[REDACTED]" || c.portals.gst_gsp_client_secret.is_empty() {
                c.portals.gst_gsp_client_secret = existing.portals.gst_gsp_client_secret.clone();
            }
            if c.portals.webhook_secret == "[REDACTED]" || c.portals.webhook_secret.is_empty() {
                c.portals.webhook_secret = existing.portals.webhook_secret.clone();
            }
        }
    }
    let next_rev = ws.workspace_revision.max(incoming.workspace_revision) + 1;
    incoming.workspace_revision = next_rev;
    if let Some(c) = incoming.companies.first() {
        state.balance_cache.refresh(c);
    }
    save_workspace_to_sqlite(&state.db_path, &incoming)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    *ws = incoming;
    Ok(Json(serde_json::json!({ "status": "synced", "revision": next_rev })))
}

async fn report_dashboard_html(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap().clone();
    let tok = authorize_remote_request(&ws, &headers, &query, false)?;
    let comp = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    let fin = compute_financials(comp, false);
    let g3b = compute_gstr3b(comp, "");
    let net_gst_payable =
        g3b.net_payable_igst + g3b.net_payable_cgst + g3b.net_payable_sgst + g3b.net_payable_cess;
    let body = format!(
        r#"<h2>Executive Dashboard</h2>
<div class="kpis">
  <div class="card"><div>Sales Turnover</div><div class="kpi-val">₹ {:.2}</div></div>
  <div class="card"><div>Net Profit</div><div class="kpi-val">₹ {:.2}</div></div>
  <div class="card"><div>Cash &amp; Bank</div><div class="kpi-val">₹ {:.2}</div></div>
  <div class="card"><div>Net GST Payable</div><div class="kpi-val">₹ {:.2}</div></div>
</div>
<div class="card">
  <h3>Company Details</h3>
  <p><strong>GSTIN:</strong> {} &nbsp;|&nbsp; <strong>State:</strong> {} ({}) &nbsp;|&nbsp; <strong>Vouchers:</strong> {} &nbsp;|&nbsp; <strong>Revision:</strong> {}</p>
</div>"#,
        fin.sales_total,
        fin.net_profit,
        fin.cash_and_bank,
        net_gst_payable,
        html_esc(&comp.features.gstin),
        html_esc(&comp.state),
        html_esc(&comp.state_code),
        comp.vouchers.len(),
        ws.workspace_revision
    );
    Ok(render_report_shell("Dashboard", &comp.name, tok.as_deref(), &body))
}

async fn report_balance_sheet_html(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap().clone();
    let tok = authorize_remote_request(&ws, &headers, &query, false)?;
    let comp = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    let fin = compute_financials(comp, false);
    let mut liab_rows = String::new();
    for r in &fin.trial_balance {
        if r.nature == GroupNature::Liabilities && (r.closing_cr - r.closing_dr).abs() > crate::models::dec(0.01) {
            liab_rows.push_str(&format!(
                "<tr><td>{} ({})</td><td class=\"num\">₹ {:.2}</td></tr>",
                html_esc(&r.ledger_name),
                html_esc(&r.group),
                r.closing_cr - r.closing_dr
            ));
        }
    }
    let mut asset_rows = String::new();
    for r in &fin.trial_balance {
        if r.nature == GroupNature::Assets && (r.closing_dr - r.closing_cr).abs() > crate::models::dec(0.01) {
            asset_rows.push_str(&format!(
                "<tr><td>{} ({})</td><td class=\"num\">₹ {:.2}</td></tr>",
                html_esc(&r.ledger_name),
                html_esc(&r.group),
                r.closing_dr - r.closing_cr
            ));
        }
    }
    let body = format!(
        r#"<h2>Balance Sheet</h2>
<div class="card"><h3>Capital &amp; Liabilities (Total: ₹ {:.2})</h3><table><tr><th>Ledger</th><th class="num">Amount</th></tr>{}</table></div>
<div class="card"><h3>Assets (Total: ₹ {:.2})</h3><table><tr><th>Ledger</th><th class="num">Amount</th></tr>{}</table></div>"#,
        fin.total_liabilities, liab_rows, fin.total_assets, asset_rows
    );
    Ok(render_report_shell("Balance Sheet", &comp.name, tok.as_deref(), &body))
}

async fn report_pnl_html(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap().clone();
    let tok = authorize_remote_request(&ws, &headers, &query, false)?;
    let comp = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    let fin = compute_financials(comp, false);
    let body = format!(
        r#"<h2>Profit &amp; Loss Account</h2>
<div class="card">
<table>
  <tr><th>Particulars</th><th class="num">Amount (₹)</th></tr>
  <tr><td>Sales Accounts</td><td class="num">{:.2}</td></tr>
  <tr><td>Closing Stock</td><td class="num">{:.2}</td></tr>
  <tr><td>Opening Stock</td><td class="num">{:.2}</td></tr>
  <tr><td>Purchase Accounts</td><td class="num">{:.2}</td></tr>
  <tr><td>Direct Expenses</td><td class="num">{:.2}</td></tr>
  <tr><td><strong>Gross Profit</strong></td><td class="num"><strong>{:.2}</strong></td></tr>
  <tr><td>Indirect Incomes</td><td class="num">{:.2}</td></tr>
  <tr><td>Indirect Expenses</td><td class="num">{:.2}</td></tr>
  <tr><td><strong>Net Profit</strong></td><td class="num"><strong>{:.2}</strong></td></tr>
</table>
</div>"#,
        fin.sales_total,
        fin.closing_stock_value,
        fin.opening_stock_value,
        fin.purchase_total,
        fin.direct_expense,
        fin.gross_profit,
        fin.indirect_income,
        fin.indirect_expense,
        fin.net_profit
    );
    Ok(render_report_shell("Profit & Loss", &comp.name, tok.as_deref(), &body))
}

async fn report_trial_balance_html(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap().clone();
    let tok = authorize_remote_request(&ws, &headers, &query, false)?;
    let comp = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    let fin = compute_financials(comp, false);
    let mut rows = String::new();
    for r in &fin.trial_balance {
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td class=\"num\">{:.2}</td><td class=\"num\">{:.2}</td></tr>",
            html_esc(&r.ledger_name),
            html_esc(&r.group),
            r.closing_dr,
            r.closing_cr
        ));
    }
    let body = format!(
        r#"<h2>Trial Balance</h2>
<div class="card"><table><tr><th>Ledger</th><th>Group</th><th class="num">Closing Dr</th><th class="num">Closing Cr</th></tr>{}
<tr><th colspan="2">Totals</th><th class="num">{:.2}</th><th class="num">{:.2}</th></tr></table></div>"#,
        rows, fin.total_closing_dr, fin.total_closing_cr
    );
    Ok(render_report_shell("Trial Balance", &comp.name, tok.as_deref(), &body))
}

async fn report_gst_html(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap().clone();
    let tok = authorize_remote_request(&ws, &headers, &query, false)?;
    let comp = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    let g1 = compute_gstr1(comp, "");
    let g3b = compute_gstr3b(comp, "");
    let net_gst_payable =
        g3b.net_payable_igst + g3b.net_payable_cgst + g3b.net_payable_sgst + g3b.net_payable_cess;
    let body = format!(
        r#"<h2>GST Returns Summary (GSTR-1 &amp; GSTR-3B)</h2>
<div class="card">
  <table>
    <tr><th>Metric</th><th class="num">Amount (₹)</th></tr>
    <tr><td>GSTR-1 B2B Invoices</td><td class="num">{} (Taxable: {:.2})</td></tr>
    <tr><td>GSTR-1 B2CS Invoices</td><td class="num">{} (Taxable: {:.2})</td></tr>
    <tr><td>Outward Tax (CGST / SGST / IGST)</td><td class="num">{:.2} / {:.2} / {:.2}</td></tr>
    <tr><td>Eligible ITC (CGST / SGST / IGST)</td><td class="num">{:.2} / {:.2} / {:.2}</td></tr>
    <tr><td><strong>Net GST Payable</strong></td><td class="num"><strong>{:.2}</strong></td></tr>
  </table>
</div>"#,
        g1.b2b_count,
        g1.b2b_taxable,
        g1.b2cs_count,
        g1.b2cs_taxable,
        g3b.outward_cgst,
        g3b.outward_sgst,
        g3b.outward_igst,
        g3b.itc_cgst,
        g3b.itc_sgst,
        g3b.itc_igst,
        net_gst_payable
    );
    Ok(render_report_shell("GST Summary", &comp.name, tok.as_deref(), &body))
}

async fn report_daybook_html(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap().clone();
    let tok = authorize_remote_request(&ws, &headers, &query, false)?;
    let comp = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    let q = tok
        .as_deref()
        .map(|t| format!("?token={}", html_esc(t)))
        .unwrap_or_default();
    let mut rows = String::new();
    for v in comp.vouchers.iter().rev().take(100) {
        let party_name = comp
            .ledgers
            .iter()
            .find(|l| l.id == v.party_ledger_id)
            .map(|l| l.name.as_str())
            .unwrap_or(&v.party_ledger_id);
        rows.push_str(&format!(
            "<tr><td>{}</td><td><a href=\"/reports/invoice/{}{}\">{}</a></td><td>{}</td><td>{}</td><td class=\"num\">₹ {:.2}</td></tr>",
            html_esc(&v.date),
            html_esc(&v.id),
            q,
            html_esc(&v.voucher_number),
            html_esc(v.voucher_type.label()),
            html_esc(party_name),
            v.grand_total
        ));
    }
    let body = format!(
        r#"<h2>Day Book</h2>
<div class="card"><table><tr><th>Date</th><th>Voucher No</th><th>Type</th><th>Party</th><th class="num">Amount</th></tr>{}</table></div>"#,
        rows
    );
    Ok(render_report_shell("Day Book", &comp.name, tok.as_deref(), &body))
}

async fn report_invoice_html(
    State(state): State<Arc<ApiState>>,
    AxumPath(id): AxumPath<String>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Html<String>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap().clone();
    let tok = authorize_remote_request(&ws, &headers, &query, false)?;
    let comp = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    let v = comp
        .vouchers
        .iter()
        .find(|x| x.id == id)
        .ok_or((StatusCode::NOT_FOUND, "Voucher not found".to_string()))?;
    let party_name = comp
        .ledgers
        .iter()
        .find(|l| l.id == v.party_ledger_id)
        .map(|l| l.name.as_str())
        .unwrap_or(&v.party_ledger_id);
    let mut items_html = String::new();
    for it in &v.items {
        items_html.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td class=\"num\">{}</td><td class=\"num\">{:.2}</td><td class=\"num\">{:.2}</td></tr>",
            html_esc(&it.description),
            html_esc(&it.hsn_sac),
            it.qty,
            it.rate,
            it.total
        ));
    }
    let body = format!(
        r#"<div class="card">
  <div style="display:flex;justify-content:space-between;align-items:center">
    <h2>{} — {}</h2>
    <button onclick="window.print()">🖨 Print / Save PDF</button>
  </div>
  <p><strong>Date:</strong> {} &nbsp;|&nbsp; <strong>Party:</strong> {} &nbsp;|&nbsp; <strong>GSTIN:</strong> {}</p>
  <table><tr><th>Item</th><th>HSN/SAC</th><th class="num">Qty</th><th class="num">Rate</th><th class="num">Total (₹)</th></tr>{}</table>
  <p style="text-align:right;font-size:18px"><strong>Grand Total: ₹ {:.2}</strong></p>
</div>"#,
        html_esc(v.voucher_type.label()),
        html_esc(&v.voucher_number),
        html_esc(&v.date),
        html_esc(party_name),
        html_esc(&comp.features.gstin),
        items_html,
        v.grand_total
    );
    Ok(render_report_shell(&v.voucher_number, &comp.name, tok.as_deref(), &body))
}

async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "service": "tcraft-api" }))
}

async fn get_ledgers_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<Ledger>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .or_else(|| ws.companies.first())
        .ok_or((StatusCode::NOT_FOUND, "No company configured".to_string()))?;
    Ok(Json(active.ledgers.clone()))
}

async fn post_ledger_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    Json(ledger): Json<Ledger>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    if ledger.name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Ledger name cannot be empty".into()));
    }
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, true)?;
    let active_id = ws.active_company_id.clone();
    let comp = ws
        .companies
        .iter_mut()
        .find(|c| c.id == active_id)
        .ok_or((StatusCode::NOT_FOUND, "Active company not found".to_string()))?;

    if comp.ledgers.iter().any(|l| l.id == ledger.id) {
        return Err((StatusCode::CONFLICT, "Duplicate ledger ID".into()));
    }
    let lid = ledger.id.clone();
    comp.ledgers.push(ledger);
    state.balance_cache.refresh(comp);
    save_workspace_to_sqlite(&state.db_path, &ws).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": lid, "status": "created" }))))
}

async fn get_vouchers_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<Voucher>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .or_else(|| ws.companies.first())
        .ok_or((StatusCode::NOT_FOUND, "No company configured".to_string()))?;
    Ok(Json(active.vouchers.clone()))
}

async fn post_voucher_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    Json(voucher): Json<Voucher>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    if !voucher.entries.is_empty() {
        let dr: crate::models::Decimal = voucher.entries.iter().filter(|e| e.drcr == DrCr::Dr).map(|e| e.amount).sum();
        let cr: crate::models::Decimal = voucher.entries.iter().filter(|e| e.drcr == DrCr::Cr).map(|e| e.amount).sum();
        if (dr - cr).abs() > crate::models::dec(0.01) {
            return Err((
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("Unbalanced voucher: Dr {:.2} != Cr {:.2}", dr, cr),
            ));
        }
    }
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, true)?;
    let active_id = ws.active_company_id.clone();
    let comp = ws
        .companies
        .iter_mut()
        .find(|c| c.id == active_id)
        .ok_or((StatusCode::NOT_FOUND, "Active company not found".to_string()))?;

    let vid = voucher.id.clone();
    comp.vouchers.push(voucher);
    state.balance_cache.refresh(comp);
    save_workspace_to_sqlite(&state.db_path, &ws).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": vid, "status": "posted" }))))
}

async fn get_financials_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<ApiFinancialsResponse>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .or_else(|| ws.companies.first())
        .ok_or((StatusCode::NOT_FOUND, "No company configured".to_string()))?;
    let fin = compute_financials(active, false);
    Ok(Json(ApiFinancialsResponse {
        company_name: active.name.clone(),
        total_assets: crate::models::dec_to_f64(fin.total_assets),
        total_liabilities: crate::models::dec_to_f64(fin.total_liabilities),
        gross_profit: crate::models::dec_to_f64(fin.gross_profit),
        net_profit: crate::models::dec_to_f64(fin.net_profit),
        sales_total: crate::models::dec_to_f64(fin.sales_total),
        purchase_total: crate::models::dec_to_f64(fin.purchase_total),
        cash_and_bank: crate::models::dec_to_f64(fin.cash_and_bank),
    }))
}

async fn get_partners_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_core::Partner>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.partners.clone()))
}

async fn post_partner_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    Json(partner): Json<tcraft_core::Partner>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, true)?;
    let active_id = ws.active_company_id.clone();
    let comp = ws.companies.iter_mut().find(|c| c.id == active_id).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    let pid = partner.id.clone();
    comp.partners.push(partner);
    save_workspace_to_sqlite(&state.db_path, &ws).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": pid, "status": "created" }))))
}

async fn get_products_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(serde_json::json!({
        "templates": active.product_templates,
        "variants": active.product_variants,
        "packagings": active.product_packagings,
    })))
}

async fn get_activities_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_core::ScheduledActivity>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.scheduled_activities.clone()))
}

async fn get_product_variants_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_core::ProductVariant>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.product_variants.clone()))
}

async fn post_product_variant_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    Json(variant): Json<tcraft_core::ProductVariant>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, true)?;
    let active_id = ws.active_company_id.clone();
    let comp = ws.companies.iter_mut().find(|c| c.id == active_id).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    let vid = variant.id.clone();
    comp.product_variants.push(variant);
    save_workspace_to_sqlite(&state.db_path, &ws).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": vid, "status": "created" }))))
}

async fn post_activity_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    Json(act): Json<tcraft_core::ScheduledActivity>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, true)?;
    let active_id = ws.active_company_id.clone();
    let comp = ws.companies.iter_mut().find(|c| c.id == active_id).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    let aid = act.id.clone();
    comp.scheduled_activities.push(act);
    save_workspace_to_sqlite(&state.db_path, &ws).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": aid, "status": "created" }))))
}

async fn post_attachment_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    Json(att): Json<tcraft_core::Attachment>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, true)?;
    let active_id = ws.active_company_id.clone();
    let comp = ws.companies.iter_mut().find(|c| c.id == active_id).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    let aid = att.id.clone();
    comp.attachments.push(att);
    save_workspace_to_sqlite(&state.db_path, &ws).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": aid, "status": "created" }))))
}

async fn get_fixed_assets_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_accounting::FixedAsset>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.fixed_assets.clone()))
}

async fn get_cash_flow_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<tcraft_accounting::CashFlowStatement>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    let from = query.get("from").map(|s| s.as_str()).unwrap_or("2026-04-01");
    let to = query.get("to").map(|s| s.as_str()).unwrap_or("2027-03-31");
    let method = if query.get("method").map(|s| s.as_str()) == Some("direct") {
        tcraft_accounting::CashFlowMethod::Direct
    } else {
        tcraft_accounting::CashFlowMethod::Indirect
    };
    Ok(Json(crate::accounting::compute_cash_flow_statement(active, from, to, method)))
}

async fn get_gstr2b_reconcile_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_accounting::Gstr2bMatchRow>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(crate::gst::reconcile_gstr2b(active)))
}

async fn get_stock_locations_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_inventory::StockLocation>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.stock_locations.clone()))
}

async fn get_stock_pickings_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_inventory::StockPicking>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.stock_pickings.clone()))
}

async fn get_reordering_forecast_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_inventory::ReplenishmentSuggestion>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(tcraft_inventory::evaluate_reordering_rules(
        &active.reordering_rules,
        &active.stock_quants,
        &active.stock_pickings,
    )))
}

async fn get_crm_leads_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_crm::CrmLead>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.crm_leads.clone()))
}

async fn get_sales_orders_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_sales::SalesOrder>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.sales_orders.clone()))
}

async fn post_pos_sync_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    Json(orders): Json<Vec<tcraft_pos::PosOfflineOrder>>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, true)?;
    let active_id = ws.active_company_id.clone();
    let idx = ws.companies.iter().position(|c| c.id == active_id).unwrap_or(0);
    let active = ws.companies.get_mut(idx).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    let mut inserted = 0usize;
    for o in orders {
        if tcraft_pos::merge_idempotent_pos_orders(&mut active.pos_offline_queue, o) {
            inserted += 1;
        }
    }
    Ok(Json(serde_json::json!({ "status": "ok", "inserted": inserted })))
}

async fn get_portal_quote_html_handler(
    State(state): State<Arc<ApiState>>,
    axum::extract::Path(token): axum::extract::Path<String>,
) -> Result<Html<String>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    for comp in &ws.companies {
        if let Some(so) = comp.sales_orders.iter().find(|o| o.portal_token == token) {
            let mut rows = String::new();
            for l in &so.lines {
                rows.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    l.product_name, l.qty_ordered, l.unit_price, l.tax_rate_pct
                ));
            }
            let html = format!(
                "<!doctype html><html><head><title>Quotation {}</title></head><body>\
                <h1>Quotation {}</h1><p>Customer: {} | State: {}</p>\
                <table border=\"1\" cellpadding=\"6\"><tr><th>Item</th><th>Qty</th><th>Unit Price</th><th>Tax %</th></tr>{}</table>\
                <form method=\"post\" action=\"/portal/quote/{}/sign\">\
                <input name=\"signed_by\" placeholder=\"Your Name\" required />\
                <button type=\"submit\">Accept &amp; Sign Quotation</button></form></body></html>",
                so.number, so.number, so.partner_name, so.state.label(), rows, token
            );
            return Ok(Html(html));
        }
    }
    Err((StatusCode::NOT_FOUND, "Invalid portal token".into()))
}

async fn post_portal_quote_sign_handler(
    State(state): State<Arc<ApiState>>,
    axum::extract::Path(token): axum::extract::Path<String>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    let signer = body.get("signed_by").and_then(|v| v.as_str()).unwrap_or("Customer").to_string();
    for comp in &mut ws.companies {
        if let Some(so) = comp.sales_orders.iter_mut().find(|o| o.portal_token == token) {
            so.portal_signed_by = Some(signer.clone());
            so.portal_signed_at = Some(chrono::Local::now().format("%Y-%m-%d %H:%M").to_string());
            so.state = tcraft_sales::SalesOrderState::Confirmed;
            return Ok(Json(serde_json::json!({ "status": "confirmed", "order": so.number, "signed_by": signer })));
        }
    }
    Err((StatusCode::NOT_FOUND, "Invalid portal token".into()))
}

async fn get_manufacturing_orders_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_mrp::ManufacturingOrder>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.manufacturing_orders.clone()))
}

async fn get_work_centers_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_mrp::WorkCenter>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.work_centers.clone()))
}

async fn get_purchase_orders_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_purchase::PurchaseOrder>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.purchase_orders.clone()))
}

async fn get_three_way_match_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_purchase::ThreeWayMatchRow>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(tcraft_purchase::compute_three_way_match(&active.purchase_orders)))
}

async fn get_hr_employees_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_hr::HrEmployeeProfile>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.hr_employees.clone()))
}

async fn get_hr_expense_claims_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_hr::ExpenseClaim>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.expense_claims.clone()))
}

async fn get_projects_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_projects::Project>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.projects.clone()))
}

async fn get_helpdesk_tickets_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Vec<tcraft_projects::HelpdeskTicket>>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(active.helpdesk_tickets.clone()))
}

async fn get_marketing_campaigns_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let ws = state.workspace.read().unwrap_or_else(|e| e.into_inner());
    authorize_remote_request(&ws, &headers, &query, false)?;
    let active = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()).ok_or((StatusCode::NOT_FOUND, "No active company".into()))?;
    Ok(Json(serde_json::json!({
        "email_campaigns": active.email_campaigns,
        "sms_campaigns": active.sms_campaigns,
    })))
}

async fn post_marketing_unsubscribe_handler(
    State(state): State<Arc<ApiState>>,
    Json(body): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    let target = body.get("contact").and_then(|v| v.as_str()).unwrap_or("");
    let is_bounce = body.get("bounce").and_then(|v| v.as_bool()).unwrap_or(false);
    let mut updated = 0usize;
    for comp in &mut ws.companies {
        updated += tcraft_marketing::handle_unsubscribe_or_bounce(&mut comp.mailing_contacts, target, is_bounce);
    }
    Json(serde_json::json!({ "status": "ok", "updated": updated }))
}

async fn get_mkt_click_handler(
    axum::extract::Path(_delivery_id): axum::extract::Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> axum::response::Redirect {
    let target = query.get("u").map(|s| s.as_str()).unwrap_or("/");
    axum::response::Redirect::temporary(target)
}

async fn get_mkt_open_pixel_handler(
    axum::extract::Path(_delivery_id): axum::extract::Path<String>,
) -> ([(axum::http::header::HeaderName, &'static str); 1], &'static [u8]) {
    // 1x1 transparent PNG
    const PNG_1X1: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D,
        0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
        0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00,
        0x0A, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
        0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];
    ([(axum::http::header::CONTENT_TYPE, "image/png")], PNG_1X1)
}

async fn get_mkt_unsub_hmac_handler(
    State(state): State<Arc<ApiState>>,
    axum::extract::Path((contact_id, hmac_sig)): axum::extract::Path<(String, String)>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let secret = if state.webhook_secret.is_empty() {
        b"tcraft_mkt_unsub_secret".as_slice()
    } else {
        state.webhook_secret.as_bytes()
    };
    if !tcraft_marketing::verify_unsubscribe_hmac(&contact_id, &hmac_sig, secret) {
        return Err((StatusCode::UNAUTHORIZED, "Invalid unsubscribe HMAC".into()));
    }
    let mut ws = state.workspace.write().unwrap_or_else(|e| e.into_inner());
    let mut updated = 0usize;
    for comp in &mut ws.companies {
        for c in &mut comp.mailing_contacts {
            if c.id == contact_id {
                c.unsubscribed = true;
                updated += 1;
            }
        }
    }
    Ok(Json(serde_json::json!({ "status": "unsubscribed", "updated": updated })))
}

async fn post_mkt_sms_webhook_handler(
    axum::extract::Path(provider): axum::extract::Path<String>,
    Json(body): Json<serde_json::Value>,
) -> Json<serde_json::Value> {
    let delivery_id = body.get("delivery_id").and_then(|v| v.as_str()).unwrap_or("");
    let status = body.get("status").and_then(|v| v.as_str()).unwrap_or("Delivered");
    Json(serde_json::json!({
        "status": "ok",
        "provider": provider,
        "delivery_id": delivery_id,
        "recorded_status": status
    }))
}

async fn ws_events_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "stream": "events" }))
}

async fn post_bank_webhook_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Json(event): Json<BankWebhookEvent>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    if state.webhook_secret.trim().is_empty() {
        return Err((StatusCode::UNAUTHORIZED, "Webhook secret is not configured".into()));
    }
    let sig = headers
        .get("x-tcraft-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let canonical = webhook_canonical_payload(&event);
    let expected = compute_webhook_signature(&state.webhook_secret, &canonical);
    if !constant_time_eq(sig.as_bytes(), expected.as_bytes()) {
        return Err((StatusCode::UNAUTHORIZED, "Invalid webhook signature".into()));
    }
    if event.event_id.trim().is_empty() || !event.amount.is_finite() || event.amount <= 0.0 {
        return Err((StatusCode::BAD_REQUEST, "Invalid webhook event payload".into()));
    }
    {
        let processed = state.processed_webhooks.read().unwrap_or_else(|e| e.into_inner());
        if processed.iter().any(|id| id == &event.event_id) {
            return Err((StatusCode::CONFLICT, "Duplicate webhook event_id".into()));
        }
    }

    let eid = event.event_id.clone();
    state
        .webhook_tx
        .send(event)
        .await
        .map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "Webhook worker unavailable".into()))?;

    Ok((
        StatusCode::OK,
        Json(serde_json::json!({ "status": "queued", "event_id": eid })),
    ))
}

/// Spawns the background Tokio worker consuming `BankWebhookEvent`s from the mpsc channel.
pub fn spawn_bank_webhook_worker(
    state: Arc<ApiState>,
    mut rx: mpsc::Receiver<BankWebhookEvent>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(ev) = rx.recv().await {
            {
                let mut ws = state.workspace.write().unwrap();
                let active_id = ws.active_company_id.clone();
                if let Some(comp) = ws.companies.iter_mut().find(|c| c.id == active_id) {
                    // Auto-mark matching unreconciled bank voucher if bank_ref or amount matches
                    for v in &mut comp.vouchers {
                        if v.reconciled_date.is_none()
                            && ((v.grand_total - crate::models::dec(ev.amount)).abs() < crate::models::dec(0.01)
                                || (!ev.bank_ref.is_empty() && v.bank_ref == ev.bank_ref))
                        {
                            v.reconciled_date = Some(ev.date.clone());
                            if v.bank_ref.is_empty() {
                                v.bank_ref = ev.bank_ref.clone();
                            }
                            break;
                        }
                    }
                    state.balance_cache.refresh(comp);
                }
                let _ = save_workspace_to_sqlite(&state.db_path, &ws);
            }
            state.processed_webhooks.write().unwrap().push(ev.event_id);
        }
    })
}

/// Handle to a running Axum JSON API & PrimeBanking Webhook server thread.
pub struct ApiServerHandle {
    pub url: String,
    state: Arc<ApiState>,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
    join_handle: Option<std::thread::JoinHandle<()>>,
}

impl ApiServerHandle {
    /// Updates the live in-memory workspace served by the running Axum server (tokens, vouchers, ledgers).
    pub fn update_workspace(&self, ws: &WorkspaceData) {
        if let Some(c) = ws.companies.iter().find(|c| c.id == ws.active_company_id).or_else(|| ws.companies.first()) {
            self.state.balance_cache.refresh(c);
        }
        *self.state.workspace.write().unwrap() = ws.clone();
    }

    /// Reads the latest workspace snapshot from the running Axum server (including LAN client pushes).
    pub fn latest_workspace(&self) -> WorkspaceData {
        self.state.workspace.read().unwrap().clone()
    }

    /// Signals graceful shutdown and waits for the Axum server thread to exit and release its port.
    pub fn stop(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(jh) = self.join_handle.take() {
            let _ = jh.join();
        }
    }
}

/// Starts the Axum HTTP API server on `127.0.0.1:<port>` (or `0.0.0.0:<port>` for LAN) in a dedicated Tokio runtime thread.
pub fn spawn_api_server_thread(
    db_path: PathBuf,
    port: u16,
    webhook_secret: String,
) -> Result<ApiServerHandle, String> {
    let ws = load_workspace_from_sqlite(&db_path)?
        .ok_or_else(|| "No workspace in SQLite database".to_string())?;
    let secret = if webhook_secret.trim().is_empty() {
        csprng_hex(24)
    } else {
        webhook_secret
    };
    let bind_host = if ws.lan_bind_all_interfaces {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };
    let addr = format!("{}:{}", bind_host, port);
    let display_url = if ws.lan_bind_all_interfaces {
        format!("http://{}:{}", crate::lan_sync::detect_local_lan_ip(), port)
    } else {
        format!("http://127.0.0.1:{}", port)
    };
    let std_listener = std::net::TcpListener::bind(&addr)
        .map_err(|e| format!("Failed to bind {}: {}", addr, e))?;
    std_listener
        .set_nonblocking(true)
        .map_err(|e| format!("Failed to configure listener {}: {}", addr, e))?;

    let (tx, rx) = mpsc::channel::<BankWebhookEvent>(256);
    let state = Arc::new(ApiState::new(db_path, ws, tx, secret));
    let state_for_thread = state.clone();

    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let join_handle = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        rt.block_on(async move {
            let _worker = spawn_bank_webhook_worker(state_for_thread.clone(), rx);
            let app = build_api_router(state_for_thread);
            if let Ok(listener) = tokio::net::TcpListener::from_std(std_listener) {
                let _ = axum::serve(listener, app)
                    .with_graceful_shutdown(async move {
                        let _ = shutdown_rx.await;
                    })
                    .await;
            }
        });
    });

    Ok(ApiServerHandle {
        url: display_url,
        state,
        shutdown_tx: Some(shutdown_tx),
        join_handle: Some(join_handle),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_default_workspace;

    #[tokio::test]
    async fn test_axum_json_api_and_async_webhook_worker() {
        let ws = create_default_workspace();
        let db_path = std::env::temp_dir().join("tcraft_api_test.db");
        let _ = std::fs::remove_file(&db_path);
        save_workspace_to_sqlite(&db_path, &ws).unwrap();

        let (tx, rx) = mpsc::channel(32);
        let state = Arc::new(ApiState::new(
            db_path.clone(),
            ws,
            tx,
            "secret123".into(),
        ));
        let worker = spawn_bank_webhook_worker(state.clone(), rx);
        let _router = build_api_router(state.clone());

        // 1. Direct handler verification: GET financials JSON
        let Json(fin_resp) = get_financials_handler(
            State(state.clone()),
            HeaderMap::new(),
            Query(HashMap::new()),
        )
        .await
        .unwrap();
        assert!(!fin_resp.company_name.is_empty());
        assert!(fin_resp.total_assets > 0.0);

        // 2. Direct handler verification: POST /api/v1/webhooks/bank -> 200 OK & mpsc drain
        let event = BankWebhookEvent {
            event_id: "evt_001".into(),
            bank_ref: "HDFC-NEFT-998123".into(),
            amount: 59000.0,
            drcr: DrCr::Dr,
            date: "2026-12-01".into(),
            narration: "Bank callback".into(),
        };
        let sig = compute_webhook_signature("secret123", &webhook_canonical_payload(&event));
        let mut headers = HeaderMap::new();
        headers.insert("x-tcraft-signature", sig.parse().unwrap());
        let (status, _) = post_bank_webhook_handler(State(state.clone()), headers, Json(event))
            .await
            .unwrap();
        assert_eq!(status, StatusCode::OK);

        // Give worker a moment to drain mpsc
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert!(state.processed_webhooks.read().unwrap().contains(&"evt_001".to_string()));
        assert!(state.balance_cache.get("l_hdfc").is_some());
        worker.abort();

        // 3. Graceful shutdown handle stops worker thread cleanly
        let (tx_stop, rx_stop) = tokio::sync::oneshot::channel::<()>();
        let jh = std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            rt.block_on(async move {
                let _ = rx_stop.await;
            });
        });
        let handle = ApiServerHandle {
            url: "http://127.0.0.1:8787".into(),
            state: state.clone(),
            shutdown_tx: Some(tx_stop),
            join_handle: Some(jh),
        };
        assert_eq!(handle.url, "http://127.0.0.1:8787");
        handle.stop();

        let _ = std::fs::remove_file(&db_path);
    }

    #[tokio::test]
    async fn test_browser_reports_and_remote_access_grants() {
        let mut ws = create_default_workspace();
        ws.remote_grants.push(crate::models::RemoteAccessGrant {
            id: "gr_1".into(),
            label: "External Auditor".into(),
            role: crate::models::UserRole::Auditor,
            token: "audit_tok_123".into(),
            read_only: true,
            active: true,
            created_by: "admin".into(),
            created_at: "2026-12-07".into(),
        });

        let (tx, _rx) = mpsc::channel(8);
        let db_path = std::env::temp_dir().join("tcraft_reports_test.db");
        let state = Arc::new(ApiState::new(db_path.clone(), ws.clone(), tx, "sec".into()));

        // Missing token rejected when active grants exist
        let empty_q = HashMap::new();
        let err = report_dashboard_html(State(state.clone()), HeaderMap::new(), Query(empty_q.clone()))
            .await
            .unwrap_err();
        assert_eq!(err.0, StatusCode::UNAUTHORIZED);

        // Valid auditor token renders HTML dashboard & reports
        let mut q = HashMap::new();
        q.insert("token".into(), "audit_tok_123".into());
        let Html(dash) = report_dashboard_html(State(state.clone()), HeaderMap::new(), Query(q.clone()))
            .await
            .unwrap();
        assert!(dash.contains("TCraft Browser Reports"));
        assert!(dash.contains("Sales Turnover"));

        let Html(bs) = report_balance_sheet_html(State(state.clone()), HeaderMap::new(), Query(q.clone()))
            .await
            .unwrap();
        assert!(bs.contains("Balance Sheet"));

        // Read-only auditor token cannot write via LAN sync
        let write_err = post_workspace_sync_handler(
            State(state.clone()),
            HeaderMap::new(),
            Query(q),
            Json(ws),
        )
        .await
        .unwrap_err();
        assert_eq!(write_err.0, StatusCode::FORBIDDEN);

        let _ = std::fs::remove_file(&db_path);
    }

    #[tokio::test]
    async fn test_live_http_token_auth_lan_sync_and_browser_reports() {
        let mut ws = create_default_workspace();
        ws.lan_bind_all_interfaces = true;
        ws.remote_grants.push(crate::models::RemoteAccessGrant {
            id: "gr_ro".into(),
            label: "CA Auditor".into(),
            role: crate::models::UserRole::Auditor,
            token: "tok_ro_999".into(),
            read_only: true,
            active: true,
            created_by: "admin".into(),
            created_at: "2026-12-07".into(),
        });
        ws.remote_grants.push(crate::models::RemoteAccessGrant {
            id: "gr_rw".into(),
            label: "LAN Cashier".into(),
            role: crate::models::UserRole::Accountant,
            token: "tok_rw_777".into(),
            read_only: false,
            active: true,
            created_by: "admin".into(),
            created_at: "2026-12-07".into(),
        });

        let db_path = std::env::temp_dir().join("tcraft_live_http_token_test.db");
        crate::sqlite_store::save_workspace_to_sqlite(&db_path, &ws).unwrap();

        let (tx, _rx) = mpsc::channel(8);
        let state = Arc::new(ApiState::new(db_path.clone(), ws.clone(), tx, "sec".into()));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let app = build_api_router(state.clone());
        let srv = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let base = format!("http://{}", addr);
        let client = reqwest::Client::new();

        // 1. No token -> 401
        let r_unauth = client.get(format!("{}/reports", base)).send().await.unwrap();
        assert_eq!(r_unauth.status().as_u16(), 401);

        // 2. Wrong token -> 401
        let r_bad = client
            .get(format!("{}/reports?token=wrong", base))
            .send()
            .await
            .unwrap();
        assert_eq!(r_bad.status().as_u16(), 401);

        // 3. Read-only Auditor token -> 200 on HTML reports & workspace pull, 403 on write sync
        let r_ok = client
            .get(format!("{}/reports?token=tok_ro_999", base))
            .send()
            .await
            .unwrap();
        assert_eq!(r_ok.status().as_u16(), 200);
        let html_body = r_ok.text().await.unwrap();
        assert!(html_body.contains("TCraft Browser Reports"));

        let r_ws_pull = client
            .get(format!("{}/api/v1/workspace", base))
            .bearer_auth("tok_ro_999")
            .send()
            .await
            .unwrap();
        assert_eq!(r_ws_pull.status().as_u16(), 200);

        let r_ro_write = client
            .post(format!("{}/api/v1/workspace/sync", base))
            .bearer_auth("tok_ro_999")
            .json(&ws)
            .send()
            .await
            .unwrap();
        assert_eq!(r_ro_write.status().as_u16(), 403);

        // 4. Read/Write token -> 200 on workspace sync and increments revision
        let r_rw_write = client
            .post(format!("{}/api/v1/workspace/sync", base))
            .bearer_auth("tok_rw_777")
            .json(&ws)
            .send()
            .await
            .unwrap();
        assert_eq!(r_rw_write.status().as_u16(), 200);
        let sync_json: serde_json::Value = r_rw_write.json().await.unwrap();
        assert!(sync_json["revision"].as_u64().unwrap() >= 2);

        srv.abort();
        let _ = std::fs::remove_file(&db_path);
    }
}
