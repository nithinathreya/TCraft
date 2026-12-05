//! Native JSON Data Exchange (Serde & Axum) & Async Bank Webhook Engine (Tokio mpsc)

use crate::accounting::{compute_financials, LedgerBalanceCache};
use crate::models::{DrCr, Ledger, Voucher, WorkspaceData};
use crate::sqlite_store::{load_workspace_from_sqlite, save_workspace_to_sqlite};
use axum::extract::{Json, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::Router;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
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
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher.update(b":");
    hasher.update(payload.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn build_api_router(state: Arc<ApiState>) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/api/v1/ledgers", get(get_ledgers_handler).post(post_ledger_handler))
        .route("/api/v1/vouchers", get(get_vouchers_handler).post(post_voucher_handler))
        .route("/api/v1/reports/financials", get(get_financials_handler))
        .route("/api/v1/webhooks/bank", post(post_bank_webhook_handler))
        .with_state(state)
}

async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "service": "tcraft-api" }))
}

async fn get_ledgers_handler(State(state): State<Arc<ApiState>>) -> Json<Vec<Ledger>> {
    let ws = state.workspace.read().unwrap();
    let active = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    Json(active.ledgers.clone())
}

async fn post_ledger_handler(
    State(state): State<Arc<ApiState>>,
    Json(ledger): Json<Ledger>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    if ledger.name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Ledger name cannot be empty".into()));
    }
    let mut ws = state.workspace.write().unwrap();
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

async fn get_vouchers_handler(State(state): State<Arc<ApiState>>) -> Json<Vec<Voucher>> {
    let ws = state.workspace.read().unwrap();
    let active = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    Json(active.vouchers.clone())
}

async fn post_voucher_handler(
    State(state): State<Arc<ApiState>>,
    Json(voucher): Json<Voucher>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    if !voucher.entries.is_empty() {
        let dr: f64 = voucher.entries.iter().filter(|e| e.drcr == DrCr::Dr).map(|e| e.amount).sum();
        let cr: f64 = voucher.entries.iter().filter(|e| e.drcr == DrCr::Cr).map(|e| e.amount).sum();
        if (dr - cr).abs() > 0.01 {
            return Err((
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("Unbalanced voucher: Dr {:.2} != Cr {:.2}", dr, cr),
            ));
        }
    }
    let mut ws = state.workspace.write().unwrap();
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

async fn get_financials_handler(State(state): State<Arc<ApiState>>) -> Json<ApiFinancialsResponse> {
    let ws = state.workspace.read().unwrap();
    let active = ws
        .companies
        .iter()
        .find(|c| c.id == ws.active_company_id)
        .unwrap_or(&ws.companies[0]);
    let fin = compute_financials(active, false);
    Json(ApiFinancialsResponse {
        company_name: active.name.clone(),
        total_assets: fin.total_assets,
        total_liabilities: fin.total_liabilities,
        gross_profit: fin.gross_profit,
        net_profit: fin.net_profit,
        sales_total: fin.sales_total,
        purchase_total: fin.purchase_total,
        cash_and_bank: fin.cash_and_bank,
    })
}

async fn post_bank_webhook_handler(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Json(event): Json<BankWebhookEvent>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, String)> {
    if !state.webhook_secret.is_empty() {
        let sig = headers
            .get("x-tcraft-signature")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let expected = compute_webhook_signature(&state.webhook_secret, &event.event_id);
        if sig != expected {
            return Err((StatusCode::UNAUTHORIZED, "Invalid webhook signature".into()));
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
                            && ((v.grand_total - ev.amount).abs() < 0.01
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
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
    join_handle: Option<std::thread::JoinHandle<()>>,
}

impl ApiServerHandle {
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

/// Starts the Axum HTTP API server on `127.0.0.1:<port>` in a dedicated Tokio runtime thread.
pub fn spawn_api_server_thread(
    db_path: PathBuf,
    port: u16,
    webhook_secret: String,
) -> Result<ApiServerHandle, String> {
    let ws = load_workspace_from_sqlite(&db_path)?
        .ok_or_else(|| "No workspace in SQLite database".to_string())?;
    let secret = if webhook_secret.trim().is_empty() {
        "tcraft-webhook-secret".to_string()
    } else {
        webhook_secret
    };
    let addr = format!("127.0.0.1:{}", port);
    let std_listener = std::net::TcpListener::bind(&addr)
        .map_err(|e| format!("Failed to bind {}: {}", addr, e))?;
    std_listener
        .set_nonblocking(true)
        .map_err(|e| format!("Failed to configure listener {}: {}", addr, e))?;

    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let join_handle = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        rt.block_on(async move {
            let (tx, rx) = mpsc::channel::<BankWebhookEvent>(256);
            let state = Arc::new(ApiState::new(
                db_path,
                ws,
                tx,
                secret,
            ));
            let _worker = spawn_bank_webhook_worker(state.clone(), rx);
            let app = build_api_router(state);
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
        url: format!("http://{}", addr),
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
        let Json(fin_resp) = get_financials_handler(State(state.clone())).await;
        assert!(!fin_resp.company_name.is_empty());
        assert!(fin_resp.total_assets > 0.0);

        // 2. Direct handler verification: POST /api/v1/webhooks/bank -> 200 OK & mpsc drain
        let sig = compute_webhook_signature("secret123", "evt_001");
        let mut headers = HeaderMap::new();
        headers.insert("x-tcraft-signature", sig.parse().unwrap());
        let event = BankWebhookEvent {
            event_id: "evt_001".into(),
            bank_ref: "HDFC-NEFT-998123".into(),
            amount: 59000.0,
            drcr: DrCr::Dr,
            date: "2026-12-01".into(),
            narration: "Bank callback".into(),
        };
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
            shutdown_tx: Some(tx_stop),
            join_handle: Some(jh),
        };
        assert_eq!(handle.url, "http://127.0.0.1:8787");
        handle.stop();

        let _ = std::fs::remove_file(&db_path);
    }
}
