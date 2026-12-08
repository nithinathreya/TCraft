//! SQLite persistence layer storing all TCraft workspace & company data as JSON,
//! with full database JSON export and import capabilities.

use crate::models::{Company, GroupCompany, ShortcutBinding, WorkspaceData};
use directories::ProjectDirs;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub fn sqlite_db_path() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("in", "tcraft", "tcraft") {
        let dir = proj.data_dir();
        let _ = fs::create_dir_all(dir);
        dir.join("tcraft.db")
    } else {
        PathBuf::from("tcraft.db")
    }
}

fn open_and_init(db_path: &Path) -> Result<Connection, String> {
    if let Some(parent) = db_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let conn = Connection::open(db_path).map_err(|e| format!("SQLite open error: {}", e))?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        CREATE TABLE IF NOT EXISTS workspace_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS companies (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            state TEXT NOT NULL,
            state_code TEXT NOT NULL,
            gstin TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            data_json TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS ledgers_index (
            company_id TEXT NOT NULL,
            ledger_id TEXT NOT NULL,
            name TEXT NOT NULL,
            group_name TEXT NOT NULL,
            data_json TEXT NOT NULL,
            PRIMARY KEY (company_id, ledger_id)
        );
        CREATE TABLE IF NOT EXISTS vouchers_index (
            company_id TEXT NOT NULL,
            voucher_id TEXT NOT NULL,
            voucher_number TEXT NOT NULL,
            date TEXT NOT NULL,
            voucher_type TEXT NOT NULL,
            grand_total REAL NOT NULL,
            data_json TEXT NOT NULL,
            PRIMARY KEY (company_id, voucher_id)
        );
        CREATE TABLE IF NOT EXISTS migration_state (
            migration_name TEXT PRIMARY KEY,
            last_migrated_rowid INTEGER NOT NULL,
            processed_rows INTEGER NOT NULL,
            total_rows INTEGER NOT NULL,
            status TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| format!("SQLite schema error: {}", e))?;
    Ok(conn)
}

pub fn save_workspace_to_sqlite(db_path: &Path, ws: &WorkspaceData) -> Result<(), String> {
    let mut conn = open_and_init(db_path)?;
    let tx = conn
        .transaction()
        .map_err(|e| format!("SQLite transaction error: {}", e))?;

    let group_companies_json =
        serde_json::to_string(&ws.group_companies).map_err(|e| e.to_string())?;
    let shortcuts_json = serde_json::to_string(&ws.shortcuts).map_err(|e| e.to_string())?;
    let theme_json = serde_json::to_string(&ws.theme).map_err(|e| e.to_string())?;
    let setup_mode_json = serde_json::to_string(&ws.setup_mode).map_err(|e| e.to_string())?;
    let auth_users_json = serde_json::to_string(&ws.auth_users).map_err(|e| e.to_string())?;
    let cloud_connectors_json =
        serde_json::to_string(&ws.cloud_connectors).map_err(|e| e.to_string())?;
    let remote_dbs_json = serde_json::to_string(&ws.remote_dbs).map_err(|e| e.to_string())?;
    let pos_shifts_json = serde_json::to_string(&ws.pos_shifts).map_err(|e| e.to_string())?;
    let pos_held_bills_json =
        serde_json::to_string(&ws.pos_held_bills).map_err(|e| e.to_string())?;
    let remote_grants_json =
        serde_json::to_string(&ws.remote_grants).map_err(|e| e.to_string())?;
    let whatsapp_json = serde_json::to_string(&ws.whatsapp).map_err(|e| e.to_string())?;
    let lan_bind_str = if ws.lan_bind_all_interfaces { "1" } else { "0" };
    let rev_str = ws.workspace_revision.to_string();
    let saved_views_json =
        serde_json::to_string(&ws.saved_views).map_err(|e| e.to_string())?;
    let voucher_more_details_json =
        serde_json::to_string(&ws.voucher_more_details).map_err(|e| e.to_string())?;

    let meta_pairs = [
        ("active_company_id", ws.active_company_id.as_str()),
        ("default_export_dir", ws.default_export_dir.as_str()),
        ("group_companies_json", group_companies_json.as_str()),
        ("shortcuts_json", shortcuts_json.as_str()),
        ("theme_json", theme_json.as_str()),
        ("setup_mode_json", setup_mode_json.as_str()),
        ("auth_users_json", auth_users_json.as_str()),
        ("cloud_connectors_json", cloud_connectors_json.as_str()),
        ("remote_dbs_json", remote_dbs_json.as_str()),
        ("pos_shifts_json", pos_shifts_json.as_str()),
        ("pos_held_bills_json", pos_held_bills_json.as_str()),
        ("remote_grants_json", remote_grants_json.as_str()),
        ("whatsapp_json", whatsapp_json.as_str()),
        ("lan_bind_all_interfaces", lan_bind_str),
        ("lan_peer_url", ws.lan_peer_url.as_str()),
        ("workspace_revision", rev_str.as_str()),
        ("saved_views_json", saved_views_json.as_str()),
        ("voucher_more_details_json", voucher_more_details_json.as_str()),
    ];
    for (k, v) in meta_pairs {
        tx.execute(
            "INSERT INTO workspace_meta (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![k, v],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.execute("DELETE FROM companies", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM ledgers_index", [])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM vouchers_index", [])
        .map_err(|e| e.to_string())?;

    let now = chrono::Utc::now().to_rfc3339();
    for c in &ws.companies {
        let c_json = serde_json::to_string(c).map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO companies (id, name, state, state_code, gstin, updated_at, data_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                c.id,
                c.name,
                c.state,
                c.state_code,
                c.features.gstin,
                now,
                c_json
            ],
        )
        .map_err(|e| e.to_string())?;

        for l in &c.ledgers {
            let l_json = serde_json::to_string(l).map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT OR REPLACE INTO ledgers_index (company_id, ledger_id, name, group_name, data_json)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![c.id, l.id, l.name, l.group, l_json],
            )
            .map_err(|e| e.to_string())?;
        }

        for v in &c.vouchers {
            let v_json = serde_json::to_string(v).map_err(|e| e.to_string())?;
            tx.execute(
                "INSERT OR REPLACE INTO vouchers_index (company_id, voucher_id, voucher_number, date, voucher_type, grand_total, data_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    c.id,
                    v.id,
                    v.voucher_number,
                    v.date,
                    v.voucher_type.label(),
                    v.grand_total,
                    v_json
                ],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    tx.commit().map_err(|e| format!("SQLite commit error: {}", e))?;
    Ok(())
}

pub fn load_workspace_from_sqlite(db_path: &Path) -> Result<Option<WorkspaceData>, String> {
    if !db_path.exists() {
        return Ok(None);
    }
    let conn = open_and_init(db_path)?;

    let mut stmt = conn
        .prepare("SELECT data_json FROM companies ORDER BY rowid ASC")
        .map_err(|e| e.to_string())?;
    let company_jsons = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?;

    let mut companies = Vec::new();
    for item in company_jsons {
        let json_str = item.map_err(|e| e.to_string())?;
        let comp: Company = serde_json::from_str(&json_str)
            .map_err(|e| format!("Corrupt company JSON in SQLite: {}", e))?;
        companies.push(comp);
    }

    if companies.is_empty() {
        return Ok(None);
    }

    let get_meta = |k: &str| -> Option<String> {
        conn.query_row(
            "SELECT value FROM workspace_meta WHERE key = ?1",
            params![k],
            |row| row.get::<_, String>(0),
        )
        .ok()
    };

    let active_company_id = get_meta("active_company_id")
        .filter(|id| companies.iter().any(|c| &c.id == id))
        .unwrap_or_else(|| companies[0].id.clone());
    let default_export_dir = get_meta("default_export_dir").unwrap_or_default();
    let group_companies: Vec<GroupCompany> = get_meta("group_companies_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let shortcuts: Vec<ShortcutBinding> = get_meta("shortcuts_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(crate::models::default_shortcuts);
    let theme: crate::theme_engine::ThemeConfig = get_meta("theme_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let setup_mode: crate::auth::SetupMode = get_meta("setup_mode_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(crate::auth::SetupMode::Normal);
    let auth_users: Vec<crate::auth::AuthUser> = get_meta("auth_users_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let cloud_connectors: Vec<crate::cloud_sync::CloudConnectorConfig> =
        get_meta("cloud_connectors_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(crate::cloud_sync::default_cloud_connectors);
    let remote_dbs: Vec<crate::cloud_sync::RemoteDbConfig> = get_meta("remote_dbs_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let pos_shifts: Vec<crate::pos::PosShiftSession> = get_meta("pos_shifts_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let pos_held_bills: Vec<crate::pos::PosHeldBill> = get_meta("pos_held_bills_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let remote_grants: Vec<crate::models::RemoteAccessGrant> = get_meta("remote_grants_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let whatsapp: crate::models::WhatsAppConfig = get_meta("whatsapp_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let lan_bind_all_interfaces = get_meta("lan_bind_all_interfaces").as_deref() == Some("1");
    let lan_peer_url = get_meta("lan_peer_url").unwrap_or_default();
    let workspace_revision = get_meta("workspace_revision")
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(1);
    let saved_views: Vec<crate::models::SavedReportView> = get_meta("saved_views_json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let voucher_more_details: std::collections::HashMap<String, crate::models::VoucherMoreDetails> =
        get_meta("voucher_more_details_json")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

    Ok(Some(WorkspaceData {
        companies,
        active_company_id,
        group_companies,
        shortcuts,
        default_export_dir,
        theme,
        setup_mode,
        auth_users,
        cloud_connectors,
        remote_dbs,
        pos_shifts,
        pos_held_bills,
        remote_grants,
        whatsapp,
        lan_bind_all_interfaces,
        lan_peer_url,
        workspace_revision,
        saved_views,
        voucher_more_details,
    }))
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DatabaseJsonDump {
    pub exported_at_utc: String,
    pub database_path: String,
    pub workspace: WorkspaceData,
    pub tables: DatabaseTablesJson,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DatabaseTablesJson {
    pub workspace_meta: Vec<Value>,
    pub companies: Vec<Value>,
    pub ledgers_index: Vec<Value>,
    pub vouchers_index: Vec<Value>,
}

/// Exports the entire SQLite database (all tables & JSON records) into a single `.json` file.
pub fn export_database_as_json(db_path: &Path, out_path: &Path) -> Result<(), String> {
    let mut ws = load_workspace_from_sqlite(db_path)?
        .ok_or_else(|| "SQLite database has no companies to export".to_string())?;
    let conn = open_and_init(db_path)?;

    let mut meta_rows = Vec::new();
    {
        let mut s = conn
            .prepare("SELECT key, value FROM workspace_meta ORDER BY key")
            .map_err(|e| e.to_string())?;
        let rows = s
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (k, v) = r.map_err(|e| e.to_string())?;
            let parsed_val = serde_json::from_str::<Value>(&v).unwrap_or(Value::String(v));
            meta_rows.push(serde_json::json!({ "key": k, "value": parsed_val }));
        }
    }

    let mut company_rows = Vec::new();
    {
        let mut s = conn
            .prepare("SELECT id, name, state, state_code, gstin, updated_at, data_json FROM companies ORDER BY rowid")
            .map_err(|e| e.to_string())?;
        let rows = s
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (id, name, state, state_code, gstin, updated_at, data_json) =
                r.map_err(|e| e.to_string())?;
            let data: Value = serde_json::from_str(&data_json).unwrap_or(Value::Null);
            company_rows.push(serde_json::json!({
                "id": id,
                "name": name,
                "state": state,
                "state_code": state_code,
                "gstin": gstin,
                "updated_at": updated_at,
                "data": data,
            }));
        }
    }

    let mut ledger_rows = Vec::new();
    {
        let mut s = conn
            .prepare("SELECT company_id, ledger_id, name, group_name, data_json FROM ledgers_index ORDER BY company_id, name")
            .map_err(|e| e.to_string())?;
        let rows = s
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (cid, lid, name, grp, dj) = r.map_err(|e| e.to_string())?;
            let data: Value = serde_json::from_str(&dj).unwrap_or(Value::Null);
            ledger_rows.push(serde_json::json!({
                "company_id": cid,
                "ledger_id": lid,
                "name": name,
                "group_name": grp,
                "data": data,
            }));
        }
    }

    let mut voucher_rows = Vec::new();
    {
        let mut s = conn
            .prepare("SELECT company_id, voucher_id, voucher_number, date, voucher_type, grand_total, data_json FROM vouchers_index ORDER BY date, voucher_number")
            .map_err(|e| e.to_string())?;
        let rows = s
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, f64>(5)?,
                    r.get::<_, String>(6)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for r in rows {
            let (cid, vid, vno, date, vt, total, dj) = r.map_err(|e| e.to_string())?;
            let data: Value = serde_json::from_str(&dj).unwrap_or(Value::Null);
            voucher_rows.push(serde_json::json!({
                "company_id": cid,
                "voucher_id": vid,
                "voucher_number": vno,
                "date": date,
                "voucher_type": vt,
                "grand_total": total,
                "data": data,
            }));
        }
    }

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
    for row in &mut meta_rows {
        let is_secret = row
            .get("key")
            .and_then(|v| v.as_str())
            .is_some_and(|k| {
                matches!(
                    k,
                    "auth_users_json"
                        | "remote_grants_json"
                        | "remote_dbs_json"
                        | "cloud_connectors_json"
                        | "whatsapp_json"
                )
            });
        if is_secret {
            row["value"] = serde_json::json!("[REDACTED]");
        }
    }

    let dump = DatabaseJsonDump {
        exported_at_utc: chrono::Utc::now().to_rfc3339(),
        database_path: db_path.display().to_string(),
        workspace: ws,
        tables: DatabaseTablesJson {
            workspace_meta: meta_rows,
            companies: company_rows,
            ledgers_index: ledger_rows,
            vouchers_index: voucher_rows,
        },
    };

    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let pretty = serde_json::to_string_pretty(&dump).map_err(|e| e.to_string())?;
    fs::write(out_path, pretty).map_err(|e| e.to_string())?;
    Ok(())
}

/// Imports/restores a full `WorkspaceData` from an exported database JSON file.
pub fn import_database_from_json(json_path: &Path) -> Result<WorkspaceData, String> {
    let meta = fs::metadata(json_path).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.len() > 100 * 1024 * 1024 {
        return Err("JSON import file must be a regular file under 100 MB".into());
    }
    let text = fs::read_to_string(json_path).map_err(|e| e.to_string())?;
    if let Ok(dump) = serde_json::from_str::<DatabaseJsonDump>(&text) {
        if !dump.workspace.companies.is_empty() {
            return Ok(dump.workspace);
        }
    }
    if let Ok(ws) = serde_json::from_str::<WorkspaceData>(&text) {
        if !ws.companies.is_empty() {
            return Ok(ws);
        }
    }
    Err("File is not a valid TCraft SQLite JSON export or WorkspaceData JSON".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkedMigrationState {
    pub migration_name: String,
    pub last_migrated_rowid: i64,
    pub processed_rows: usize,
    pub total_rows: usize,
    pub status: String, // "Idle" | "Paused" | "Completed"
    pub updated_at: String,
}

pub fn get_migration_state(db_path: &Path, migration_name: &str) -> Result<ChunkedMigrationState, String> {
    let conn = open_and_init(db_path)?;
    let total_rows: usize = conn
        .query_row("SELECT COUNT(*) FROM vouchers_index", [], |r| r.get::<_, i64>(0))
        .unwrap_or(0) as usize;
    let existing = conn.query_row(
        "SELECT last_migrated_rowid, processed_rows, status, updated_at FROM migration_state WHERE migration_name = ?1",
        params![migration_name],
        |r| {
            Ok(ChunkedMigrationState {
                migration_name: migration_name.to_string(),
                last_migrated_rowid: r.get(0)?,
                processed_rows: r.get::<_, i64>(1)? as usize,
                total_rows,
                status: r.get(2)?,
                updated_at: r.get(3)?,
            })
        },
    );
    Ok(existing.unwrap_or(ChunkedMigrationState {
        migration_name: migration_name.to_string(),
        last_migrated_rowid: 0,
        processed_rows: 0,
        total_rows,
        status: "Idle".into(),
        updated_at: String::new(),
    }))
}

/// Runs a single pausable chunk of background schema/data migration using `last_migrated_rowid`.
pub fn run_chunked_migration_step(
    db_path: &Path,
    migration_name: &str,
    chunk_size: usize,
) -> Result<ChunkedMigrationState, String> {
    let conn = open_and_init(db_path)?;
    let state = get_migration_state(db_path, migration_name)?;
    let mut stmt = conn
        .prepare("SELECT rowid, company_id, voucher_id, data_json FROM vouchers_index WHERE rowid > ?1 ORDER BY rowid ASC LIMIT ?2")
        .map_err(|e| e.to_string())?;
    let limit_i64 = i64::try_from(chunk_size.max(1)).unwrap_or(1000);
    let rows = stmt
        .query_map(params![state.last_migrated_rowid, limit_i64], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut last_rowid = state.last_migrated_rowid;
    let mut count = 0usize;
    for row in rows {
        let (rowid, cid, vid, data_json) = row.map_err(|e| e.to_string())?;
        // Validate & normalize JSON payload during migration chunk
        if let Ok(v) = serde_json::from_str::<crate::models::Voucher>(&data_json) {
            let normalized = serde_json::to_string(&v).map_err(|e| e.to_string())?;
            conn.execute(
                "UPDATE vouchers_index SET data_json = ?1 WHERE company_id = ?2 AND voucher_id = ?3",
                params![normalized, cid, vid],
            )
            .map_err(|e| e.to_string())?;
        }
        last_rowid = rowid;
        count += 1;
    }

    let processed = (state.processed_rows + count).min(state.total_rows);
    let status = if count < chunk_size || processed >= state.total_rows {
        "Completed".to_string()
    } else {
        "Paused".to_string()
    };
    let now = chrono::Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO migration_state (migration_name, last_migrated_rowid, processed_rows, total_rows, status, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(migration_name) DO UPDATE SET
            last_migrated_rowid = excluded.last_migrated_rowid,
            processed_rows = excluded.processed_rows,
            total_rows = excluded.total_rows,
            status = excluded.status,
            updated_at = excluded.updated_at",
        params![migration_name, last_rowid, processed as i64, state.total_rows as i64, status, now],
    )
    .map_err(|e| e.to_string())?;

    Ok(ChunkedMigrationState {
        migration_name: migration_name.to_string(),
        last_migrated_rowid: last_rowid,
        processed_rows: processed,
        total_rows: state.total_rows,
        status,
        updated_at: now,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_default_workspace;

    #[test]
    fn test_sqlite_roundtrip_and_json_export() {
        let ws = create_default_workspace();
        let tmp = std::env::temp_dir();
        let db_path = tmp.join("tcraft_test_store.db");
        let json_path = tmp.join("tcraft_test_db_export.json");
        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(&json_path);

        save_workspace_to_sqlite(&db_path, &ws).unwrap();
        let loaded = load_workspace_from_sqlite(&db_path).unwrap().unwrap();
        assert_eq!(loaded.companies.len(), ws.companies.len());
        assert_eq!(loaded.active_company_id, ws.active_company_id);
        assert_eq!(loaded.companies[0].vouchers.len(), ws.companies[0].vouchers.len());

        export_database_as_json(&db_path, &json_path).unwrap();
        let json_text = fs::read_to_string(&json_path).unwrap();
        assert!(json_text.contains("\"workspace_meta\""));
        assert!(json_text.contains("\"companies\""));
        assert!(json_text.contains("\"ledgers_index\""));
        assert!(json_text.contains("\"vouchers_index\""));

        let imported = import_database_from_json(&json_path).unwrap();
        assert_eq!(imported.companies.len(), ws.companies.len());

        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(&json_path);
    }

    #[test]
    fn test_database_persists_all_written_app_entities() {
        use crate::models::*;

        let mut ws = create_default_workspace();
        let tmp = std::env::temp_dir();
        let db_path = tmp.join("tcraft_test_all_writes.db");
        let json_path = tmp.join("tcraft_test_all_writes.json");
        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(&json_path);

        // 1. Write workspace-level settings
        ws.default_export_dir = "/tmp/tcraft_exports".into();
        ws.group_companies.push(GroupCompany {
            id: "grp_test".into(),
            name: "Test Group Co".into(),
            member_company_ids: vec!["comp_1".into(), "comp_2".into()],
        });
        ws.shortcuts.push(ShortcutBinding {
            action_id: "test_action".into(),
            label: "Test Action".into(),
            modifier: "Ctrl".into(),
            key: "Y".into(),
        });

        // 2. Write every entity type into active company
        let comp = &mut ws.companies[0];
        comp.groups.push(AccountGroup {
            name: "Cloud Infrastructure".into(),
            parent: "Indirect Expenses".into(),
            nature: GroupNature::Expenses,
            is_gross_profit: false,
        });
        comp.units.push(UnitOfMeasure {
            symbol: "HRS".into(),
            formal_name: "Hours".into(),
            uqc: "HRS-HOURS".into(),
            decimal_places: 2,
        });
        comp.cost_centres.push(CostCentre {
            id: "cc_test".into(),
            name: "R&D Division".into(),
            category: "Department".into(),
        });
        comp.currencies.push(CurrencyMaster {
            symbol: "$".into(),
            formal_name: "USD".into(),
            rate_per_base: 84.5,
        });
        comp.bank_accounts.push(BankAccount {
            id: "bank_test".into(),
            bank_name: "SBI".into(),
            account_holder: "Test Holder".into(),
            account_number: "9988776655".into(),
            ifsc_code: "SBIN0000123".into(),
            branch: "Main".into(),
            account_type: BankAccountType::Savings,
            upi_id: "test@sbi".into(),
            upi_merchant_name: "Test Merchant".into(),
            is_default: false,
            cheque_printing_enabled: true,
            opening_balance: 75000.0,
            portal_url: "https://retail.onlinesbi.sbi".into(),
            cheque_books: Vec::new(),
        });
        comp.ledgers.push(Ledger {
            id: "l_test_db".into(),
            name: "SQLite Test Customer".into(),
            group: "Sundry Debtors".into(),
            opening_balance: 12500.0,
            opening_drcr: DrCr::Dr,
            gstin: "29AABCT9999F1Z5".into(),
            state: "Karnataka".into(),
            state_code: "29".into(),
            pan: "AABCT9999F".into(),
            address: "MG Road".into(),
            phone: "9999999999".into(),
            email: "cust@test.in".into(),
            credit_limit: 100000.0,
            gst_rate: 18.0,
            is_bank_ledger: false,
            maintain_bill_by_bill: true,
            default_credit_days: 45,
        });
        comp.stock_items.push(StockItem {
            id: "item_test_db".into(),
            name: "SQLite Widget".into(),
            group: "Hardware".into(),
            category: "Standard".into(),
            unit: "HRS".into(),
            godown: "Main".into(),
            hsn_sac: "998314".into(),
            taxability: Taxability::Taxable,
            gst_rate: 18.0,
            cess_rate: 0.0,
            opening_qty: 5.0,
            opening_rate: 1000.0,
            standard_selling_price: 1500.0,
            is_service: true,
            barcode: String::new(),
        });
        comp.employees.push(Employee {
            id: "emp_test_db".into(),
            name: "Ananya Sharma".into(),
            designation: "Lead CA".into(),
            group: "Finance".into(),
            pan: "ABCDE1234F".into(),
            uan: "100998877665".into(),
            esi_number: "ESI12345".into(),
            bank_account: "1122334455".into(),
            ifsc_code: "HDFC0000123".into(),
            monthly_basic: 80000.0,
            hra: 32000.0,
            conveyance: 3000.0,
            pf_applicable: true,
            esi_applicable: false,
            pt_applicable: true,
            tds_monthly: 5000.0,
        });
        comp.vouchers.push(Voucher {
            id: "v_test_db".into(),
            voucher_type: VoucherType::Sales,
            voucher_number: "DB-INV-001".into(),
            date: "2026-11-29".into(),
            mode: VoucherMode::ItemInvoice,
            party_ledger_id: "l_test_db".into(),
            sales_or_purchase_ledger_id: "l_sales".into(),
            place_of_supply: "Karnataka".into(),
            place_of_supply_code: "29".into(),
            reverse_charge: false,
            is_post_dated: false,
            is_optional: false,
            is_cancelled: false,
            entries: vec![
                VoucherLedgerEntry {
                    ledger_id: "l_test_db".into(),
                    drcr: DrCr::Dr,
                    amount: 11800.0,
                    cost_centre: "R&D Division".into(),
                },
                VoucherLedgerEntry {
                    ledger_id: "l_sales".into(),
                    drcr: DrCr::Cr,
                    amount: 11800.0,
                    cost_centre: String::new(),
                },
            ],
            items: vec![VoucherItemLine {
                stock_item_id: "item_test_db".into(),
                description: "SQLite Widget".into(),
                hsn_sac: "998314".into(),
                godown: "Main".into(),
                qty: 10.0,
                unit: "HRS".into(),
                rate: 1000.0,
                discount_pct: 0.0,
                taxable_value: 10000.0,
                gst_rate: 18.0,
                cgst: 900.0,
                sgst: 900.0,
                igst: 0.0,
                cess: 0.0,
                total: 11800.0,
            }],
            total_taxable: 10000.0,
            total_cgst: 900.0,
            total_sgst: 900.0,
            total_igst: 0.0,
            total_cess: 0.0,
            grand_total: 11800.0,
            narration: "Persisted via SQLite".into(),
            irn: "IRN123".into(),
            ack_no: "ACK123".into(),
            ack_date: "2026-11-29".into(),
            eway_bill_no: "EWB999".into(),
            bank_account_id: "bank_test".into(),
            cheque_no: "CHQ777".into(),
            reconciled_date: Some("2026-11-30".into()),
            bank_ref: "NEFT-777".into(),
            bill_allocations: vec![BillAllocation {
                ledger_id: "l_test_db".into(),
                bill_name: "DB-INV-001".into(),
                reference_type: BillReferenceType::NewRef,
                credit_period_days: 45,
                due_date: "2027-01-13".into(),
                amount: 11800.0,
                drcr: DrCr::Dr,
            }],
            bank_tx_type: crate::models::BankTransactionType::Cheque,
            round_off: 0.0,
        });
        comp.edit_logs.push(EditLogEntry {
            timestamp: "2026-11-29T12:00:00Z".into(),
            action: "CREATE".into(),
            entity_type: "Voucher".into(),
            entity_id: "v_test_db".into(),
            summary: "Created DB-INV-001".into(),
            user: "admin".into(),
        });

        // 3. Save to SQLite, reload from SQLite, export to JSON, and re-import from JSON
        save_workspace_to_sqlite(&db_path, &ws).unwrap();
        let from_db = load_workspace_from_sqlite(&db_path).unwrap().unwrap();
        export_database_as_json(&db_path, &json_path).unwrap();
        let from_json = import_database_from_json(&json_path).unwrap();

        // 4. Verify SQLite index tables directly via SQL queries
        let conn = Connection::open(&db_path).unwrap();
        let ledger_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM ledgers_index WHERE company_id = 'comp_1' AND ledger_id = 'l_test_db'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(ledger_count, 1, "SQLite ledgers_index must contain newly written ledger");

        let voucher_total: f64 = conn
            .query_row(
                "SELECT grand_total FROM vouchers_index WHERE company_id = 'comp_1' AND voucher_id = 'v_test_db'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!((voucher_total - 11800.0).abs() < 0.01, "SQLite vouchers_index must contain newly written voucher");

        // 5. Verify every written entity survived both SQLite reload and JSON export/import
        for target in [&from_db, &from_json] {
            assert_eq!(target.default_export_dir, "/tmp/tcraft_exports");
            assert!(target.group_companies.iter().any(|g| g.id == "grp_test"));
            assert!(target.shortcuts.iter().any(|s| s.action_id == "test_action"));

            let c = &target.companies[0];
            assert!(c.groups.iter().any(|g| g.name == "Cloud Infrastructure"));
            assert!(c.units.iter().any(|u| u.symbol == "HRS"));
            assert!(c.cost_centres.iter().any(|cc| cc.id == "cc_test"));
            assert!(c.currencies.iter().any(|cu| cu.formal_name == "USD"));
            assert!(c.bank_accounts.iter().any(|b| b.id == "bank_test"));
            assert!(c.ledgers.iter().any(|l| l.id == "l_test_db" && l.maintain_bill_by_bill && l.default_credit_days == 45));
            assert!(c.stock_items.iter().any(|i| i.id == "item_test_db" && i.is_service));
            assert!(c.employees.iter().any(|e| e.id == "emp_test_db" && (e.monthly_basic - 80000.0).abs() < 0.01));
            let v = c.vouchers.iter().find(|v| v.id == "v_test_db").expect("Voucher persisted");
            assert_eq!(v.bill_allocations.len(), 1);
            assert_eq!(v.bill_allocations[0].bill_name, "DB-INV-001");
            assert_eq!(v.reconciled_date.as_deref(), Some("2026-11-30"));
            assert!(c.edit_logs.iter().any(|el| el.entity_id == "v_test_db"));
        }

        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(&json_path);
    }

    #[test]
    fn test_pausable_chunked_migration_resumes_from_last_migrated_id() {
        let ws = create_default_workspace();
        let db_path = std::env::temp_dir().join("tcraft_chunk_mig_test.db");
        let _ = fs::remove_file(&db_path);
        save_workspace_to_sqlite(&db_path, &ws).unwrap();

        // Step 1: Migrate 2 rows at a time
        let s1 = run_chunked_migration_step(&db_path, "vouchers_v2_schema", 2).unwrap();
        assert_eq!(s1.processed_rows, 2);
        assert!(s1.total_rows >= 4);
        assert_eq!(s1.status, "Paused");

        // Step 2: Pause & resume from last_migrated_rowid
        let s2 = run_chunked_migration_step(&db_path, "vouchers_v2_schema", 2).unwrap();
        assert_eq!(s2.processed_rows, 4.min(s2.total_rows));

        // Step 3: Finish remaining chunks
        let s3 = run_chunked_migration_step(&db_path, "vouchers_v2_schema", 1000).unwrap();
        assert_eq!(s3.status, "Completed");
        assert_eq!(s3.processed_rows, s3.total_rows);

        let _ = fs::remove_file(&db_path);
    }
}
