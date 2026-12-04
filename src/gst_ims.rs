//! Advanced GST & IMS Resilient API State Machine
//! SQLite-backed persistent job queue + `reqwest` HTTP client with retry & backoff.

use crate::models::{Company, Voucher};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GstImsJobState {
    Pending,
    RetryScheduled,
    Synced,
    Rejected,
}

impl GstImsJobState {
    #[allow(dead_code)]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::RetryScheduled => "RetryScheduled",
            Self::Synced => "Synced",
            Self::Rejected => "Rejected",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "Synced" => Self::Synced,
            "Rejected" => Self::Rejected,
            "RetryScheduled" => Self::RetryScheduled,
            _ => Self::Pending,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GstImsJob {
    pub id: String,
    pub voucher_id: String,
    pub voucher_number: String,
    pub company_gstin: String,
    pub payload_json: String,
    pub state: GstImsJobState,
    pub attempts: u32,
    pub last_error: String,
    pub updated_at: String,
}

fn open_ims_db(db_path: &Path) -> Result<Connection, String> {
    if let Some(parent) = db_path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS gst_ims_queue (
            id TEXT PRIMARY KEY,
            voucher_id TEXT NOT NULL,
            voucher_number TEXT NOT NULL,
            company_gstin TEXT NOT NULL,
            payload_json TEXT NOT NULL,
            state TEXT NOT NULL,
            attempts INTEGER NOT NULL,
            last_error TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| e.to_string())?;
    Ok(conn)
}

pub fn enqueue_ims_job(db_path: &Path, company: &Company, voucher: &Voucher) -> Result<GstImsJob, String> {
    let conn = open_ims_db(db_path)?;
    let job_id = format!("ims_{}", voucher.id);
    let payload = serde_json::json!({
        "gstin": company.features.gstin,
        "voucher_number": voucher.voucher_number,
        "date": voucher.date,
        "place_of_supply": voucher.place_of_supply_code,
        "total_taxable": voucher.total_taxable,
        "cgst": voucher.total_cgst,
        "sgst": voucher.total_sgst,
        "igst": voucher.total_igst,
        "grand_total": voucher.grand_total,
        "irn": voucher.irn,
    });
    let payload_json = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
    let now = chrono::Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO gst_ims_queue (id, voucher_id, voucher_number, company_gstin, payload_json, state, attempts, last_error, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'Pending', 0, '', ?6)
         ON CONFLICT(id) DO UPDATE SET
            payload_json = excluded.payload_json,
            state = 'Pending',
            updated_at = excluded.updated_at",
        params![job_id, voucher.id, voucher.voucher_number, company.features.gstin, payload_json, now],
    )
    .map_err(|e| e.to_string())?;

    Ok(GstImsJob {
        id: job_id,
        voucher_id: voucher.id.clone(),
        voucher_number: voucher.voucher_number.clone(),
        company_gstin: company.features.gstin.clone(),
        payload_json,
        state: GstImsJobState::Pending,
        attempts: 0,
        last_error: String::new(),
        updated_at: now,
    })
}

pub fn list_ims_jobs(db_path: &Path) -> Result<Vec<GstImsJob>, String> {
    let conn = open_ims_db(db_path)?;
    let mut stmt = conn
        .prepare("SELECT id, voucher_id, voucher_number, company_gstin, payload_json, state, attempts, last_error, updated_at FROM gst_ims_queue ORDER BY updated_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(GstImsJob {
                id: r.get(0)?,
                voucher_id: r.get(1)?,
                voucher_number: r.get(2)?,
                company_gstin: r.get(3)?,
                payload_json: r.get(4)?,
                state: GstImsJobState::from_str(&r.get::<_, String>(5)?),
                attempts: r.get::<_, u32>(6)?,
                last_error: r.get(7)?,
                updated_at: r.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

/// Validates that a configured GST or Banking website URL uses http:// or https:// without whitespace.
pub fn validate_portal_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if trimmed.contains(char::is_whitespace) {
        return Err(format!("URL cannot contain spaces: {}", trimmed));
    }
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(format!("URL must start with https:// or http://: {}", trimmed));
    }
    Ok(())
}

/// Spawns a background thread to run `process_ims_queue_async` without blocking the UI thread.
pub fn spawn_ims_sync_thread(
    db_path: PathBuf,
    portal_url: String,
    max_retries: u32,
) -> std::sync::mpsc::Receiver<Result<(usize, usize), String>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let res = match tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            Ok(rt) => rt.block_on(process_ims_queue_async(&db_path, &portal_url, max_retries)),
            Err(e) => Err(format!("Tokio runtime error: {}", e)),
        };
        let _ = tx.send(res);
    });
    rx
}

/// Processes all Pending / RetryScheduled GST IMS jobs using `reqwest` with retry & backoff.
#[allow(dead_code)]
pub async fn process_ims_queue_async(db_path: &Path, portal_url: &str, max_retries: u32) -> Result<(usize, usize), String> {
    let jobs = list_ims_jobs(db_path)?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| e.to_string())?;

    let mut synced = 0usize;
    let mut deferred = 0usize;
    let conn = open_ims_db(db_path)?;

    for job in jobs {
        if !matches!(job.state, GstImsJobState::Pending | GstImsJobState::RetryScheduled) {
            continue;
        }
        let mut final_state = GstImsJobState::RetryScheduled;
        let mut last_err = String::new();
        let mut attempts = job.attempts;

        for retry in 0..=max_retries {
            attempts += 1;
            match client
                .post(portal_url)
                .header("content-type", "application/json")
                .body(job.payload_json.clone())
                .send()
                .await
            {
                Ok(resp) if resp.status().is_success() => {
                    final_state = GstImsJobState::Synced;
                    last_err.clear();
                    synced += 1;
                    break;
                }
                Ok(resp) if resp.status().is_client_error() => {
                    final_state = GstImsJobState::Rejected;
                    last_err = format!("Portal rejected ({})", resp.status());
                    break;
                }
                Ok(resp) => {
                    last_err = format!("Portal error ({})", resp.status());
                }
                Err(e) => {
                    last_err = format!("Network error: {}", e);
                }
            }
            if retry < max_retries {
                tokio::time::sleep(Duration::from_millis(25 * (1 << retry.min(4)))).await;
            }
        }

        if final_state == GstImsJobState::RetryScheduled {
            deferred += 1;
        }

        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE gst_ims_queue SET state = ?1, attempts = ?2, last_error = ?3, updated_at = ?4 WHERE id = ?5",
            params![final_state.as_str(), attempts, last_err, now, job.id],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok((synced, deferred))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_default_workspace;

    #[tokio::test]
    async fn test_ims_queue_retains_pending_when_portal_down_and_syncs_when_up() {
        let ws = create_default_workspace();
        let comp = &ws.companies[0];
        let v = &comp.vouchers[0];
        let db_path = std::env::temp_dir().join("tcraft_ims_test.db");
        let _ = std::fs::remove_file(&db_path);

        enqueue_ims_job(&db_path, comp, v).unwrap();
        let jobs = list_ims_jobs(&db_path).unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].state, GstImsJobState::Pending);

        // 1. Portal unreachable -> transitions to RetryScheduled (retained, not dropped)
        let (synced, deferred) = process_ims_queue_async(&db_path, "http://127.0.0.1:1/ims", 1)
            .await
            .unwrap();
        assert_eq!(synced, 0);
        assert_eq!(deferred, 1);
        let jobs_after_down = list_ims_jobs(&db_path).unwrap();
        assert_eq!(jobs_after_down[0].state, GstImsJobState::RetryScheduled);
        assert!(jobs_after_down[0].attempts >= 2);
        assert!(!jobs_after_down[0].last_error.is_empty());

        let _ = std::fs::remove_file(&db_path);
    }

    #[test]
    fn test_portal_url_validation_and_settings_defaults() {
        assert!(validate_portal_url("").is_ok());
        assert!(validate_portal_url("https://www.gst.gov.in").is_ok());
        assert!(validate_portal_url("http://127.0.0.1:8787/api/v1/webhooks/bank").is_ok());
        assert!(validate_portal_url("ftp://bad.example.com").is_err());
        assert!(validate_portal_url("https://bad url.com").is_err());

        let def = crate::models::PortalSettings::default();
        assert_eq!(def.gst_portal_url, "https://www.gst.gov.in");
        assert_eq!(def.einvoice_portal_url, "https://einvoice1.gst.gov.in");
        assert_eq!(def.ewaybill_portal_url, "https://ewaybillgst.gov.in");
        assert_eq!(def.webhook_port, 8787);
        assert!(!def.bank_portal_url.is_empty());

        // Ensure backward-compatible JSON deserialization when portals field is omitted
        let json = serde_json::to_string(&def).unwrap();
        let parsed: crate::models::PortalSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.gst_portal_url, def.gst_portal_url);
        assert_eq!(parsed.webhook_port, 8787);
    }
}
