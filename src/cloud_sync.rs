use crate::models::WorkspaceData;
use serde::{Deserialize, Serialize};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RemoteDbKind {
    #[default]
    SqliteHttpSync,
    Postgres,
    MySql,
    TursoLibSql,
}

impl RemoteDbKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::SqliteHttpSync => "Remote HTTP Snapshot Sync",
            Self::Postgres => "PostgreSQL Server",
            Self::MySql => "MySQL / MariaDB Server",
            Self::TursoLibSql => "Turso / libSQL Edge DB",
        }
    }

    pub fn default_port(&self) -> u16 {
        match self {
            Self::SqliteHttpSync | Self::TursoLibSql => 443,
            Self::Postgres => 5432,
            Self::MySql => 3306,
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::SqliteHttpSync,
            Self::Postgres,
            Self::MySql,
            Self::TursoLibSql,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteDbConfig {
    pub id: String,
    pub label: String,
    pub kind: RemoteDbKind,
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub auth_token_or_password: String,
    pub endpoint_url: String,
    pub use_tls: bool,
    pub last_sync_utc: String,
    pub last_status: String,
}

impl Default for RemoteDbConfig {
    fn default() -> Self {
        Self {
            id: "db_remote_1".into(),
            label: "Primary Remote DB".into(),
            kind: RemoteDbKind::Postgres,
            enabled: false,
            host: "127.0.0.1".into(),
            port: 5432,
            database: "tcraft_books".into(),
            username: "tcraft_user".into(),
            auth_token_or_password: String::new(),
            endpoint_url: String::new(),
            use_tls: true,
            last_sync_utc: String::new(),
            last_status: "Not connected".into(),
        }
    }
}

impl RemoteDbConfig {
    pub fn connection_summary(&self) -> String {
        match self.kind {
            RemoteDbKind::Postgres => format!(
                "postgres://{}@{}:{}/{}{}",
                self.username,
                self.host,
                self.port,
                self.database,
                if self.use_tls { "?sslmode=require" } else { "" }
            ),
            RemoteDbKind::MySql => format!(
                "mysql://{}@{}:{}/{}",
                self.username, self.host, self.port, self.database
            ),
            RemoteDbKind::SqliteHttpSync | RemoteDbKind::TursoLibSql => {
                if self.endpoint_url.trim().is_empty() {
                    format!("https://{}:{}/{}", self.host, self.port, self.database)
                } else {
                    self.endpoint_url.trim().to_string()
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CloudProvider {
    #[default]
    AppleICloud,
    GoogleDrive,
    OneDrive,
    Dropbox,
}

impl CloudProvider {
    pub fn label(&self) -> &'static str {
        match self {
            Self::AppleICloud => "Apple iCloud Drive",
            Self::GoogleDrive => "Google Drive",
            Self::OneDrive => "Microsoft OneDrive",
            Self::Dropbox => "Dropbox",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::AppleICloud => "",
            Self::GoogleDrive => "▲",
            Self::OneDrive => "☁",
            Self::Dropbox => "📦",
        }
    }

    pub fn all() -> &'static [Self] {
        &[
            Self::AppleICloud,
            Self::GoogleDrive,
            Self::OneDrive,
            Self::Dropbox,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudConnectorConfig {
    pub provider: CloudProvider,
    pub enabled: bool,
    pub local_sync_dir: String,
    pub access_token: String,
    pub remote_folder_id: String,
    pub auto_backup_on_save: bool,
    pub last_synced_utc: String,
    pub last_status: String,
}

impl CloudConnectorConfig {
    pub fn for_provider(provider: CloudProvider) -> Self {
        let detected = detect_local_cloud_folder(provider)
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        Self {
            provider,
            enabled: !detected.is_empty(),
            local_sync_dir: detected,
            access_token: String::new(),
            remote_folder_id: String::new(),
            auto_backup_on_save: false,
            last_synced_utc: String::new(),
            last_status: "Ready".into(),
        }
    }
}

pub fn default_cloud_connectors() -> Vec<CloudConnectorConfig> {
    CloudProvider::all()
        .iter()
        .map(|p| CloudConnectorConfig::for_provider(*p))
        .collect()
}

pub fn detect_local_cloud_folder(provider: CloudProvider) -> Option<PathBuf> {
    let home = directories::BaseDirs::new().map(|b| b.home_dir().to_path_buf())?;
    let candidates: Vec<PathBuf> = match provider {
        CloudProvider::AppleICloud => vec![
            home.join("Library/Mobile Documents/com~apple~CloudDocs"),
            home.join("iCloudDrive"),
        ],
        CloudProvider::GoogleDrive => {
            let mut list = vec![home.join("Google Drive"), home.join("GoogleDrive")];
            if let Ok(entries) = std::fs::read_dir(home.join("Library/CloudStorage")) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("GoogleDrive") {
                        list.insert(0, entry.path());
                    }
                }
            }
            list
        }
        CloudProvider::OneDrive => {
            let mut list = vec![home.join("OneDrive")];
            if let Ok(entries) = std::fs::read_dir(home.join("Library/CloudStorage")) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.starts_with("OneDrive") {
                        list.insert(0, entry.path());
                    }
                }
            }
            list
        }
        CloudProvider::Dropbox => vec![
            home.join("Library/CloudStorage/Dropbox"),
            home.join("Dropbox"),
        ],
    };

    candidates.into_iter().find(|p| p.exists() && p.is_dir())
}

pub fn test_remote_db_connection(cfg: &RemoteDbConfig) -> Result<String, String> {
    match cfg.kind {
        RemoteDbKind::Postgres | RemoteDbKind::MySql => {
            let host = cfg.host.trim();
            if host.is_empty() {
                return Err("Host cannot be empty".into());
            }
            let port = if cfg.port == 0 {
                cfg.kind.default_port()
            } else {
                cfg.port
            };
            let addr_str = format!("{}:{}", host, port);
            let addrs: Vec<_> = addr_str
                .to_socket_addrs()
                .map_err(|e| format!("DNS resolution failed for {}: {}", addr_str, e))?
                .collect();
            let first = addrs
                .first()
                .ok_or_else(|| format!("No socket address resolved for {}", addr_str))?;
            TcpStream::connect_timeout(first, Duration::from_secs(3)).map_err(|e| {
                format!(
                    "TCP connection to {} ({}) failed: {}",
                    addr_str,
                    cfg.kind.label(),
                    e
                )
            })?;
            Ok(format!(
                "Reachable: {} ({})",
                cfg.connection_summary(),
                cfg.kind.label()
            ))
        }
        RemoteDbKind::SqliteHttpSync | RemoteDbKind::TursoLibSql => {
            let url = cfg.endpoint_url.trim();
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err("Endpoint URL must start with https:// or http://".into());
            }
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|e| e.to_string())?;
            rt.block_on(async {
                let client = reqwest::Client::builder()
                    .timeout(Duration::from_secs(5))
                    .build()
                    .map_err(|e| e.to_string())?;
                let mut req = client.get(url);
                if !cfg.auth_token_or_password.trim().is_empty() {
                    req = req.bearer_auth(cfg.auth_token_or_password.trim());
                }
                let resp = req
                    .send()
                    .await
                    .map_err(|e| format!("HTTP probe failed for {}: {}", url, e))?;
                Ok(format!(
                    "HTTP {} from {} ({})",
                    resp.status().as_u16(),
                    url,
                    cfg.kind.label()
                ))
            })
        }
    }
}

pub fn sync_workspace_to_remote_http(
    cfg: &RemoteDbConfig,
    ws: &WorkspaceData,
) -> Result<String, String> {
    let url = cfg.endpoint_url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(
            "HTTP snapshot sync requires an http:// or https:// Endpoint URL".into(),
        );
    }
    let payload = serde_json::to_string_pretty(ws).map_err(|e| e.to_string())?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|e| e.to_string())?;
        let mut req = client
            .post(url)
            .header("Content-Type", "application/json")
            .body(payload);
        if !cfg.auth_token_or_password.trim().is_empty() {
            req = req.bearer_auth(cfg.auth_token_or_password.trim());
        }
        let resp = req
            .send()
            .await
            .map_err(|e| format!("Sync POST failed: {}", e))?;
        if resp.status().is_success() {
            Ok(format!("Synced workspace to {} (HTTP {})", url, resp.status().as_u16()))
        } else {
            Err(format!("Server returned HTTP {} for {}", resp.status().as_u16(), url))
        }
    })
}

pub fn save_progress_to_cloud(
    cfg: &CloudConnectorConfig,
    ws: &WorkspaceData,
) -> Result<String, String> {
    let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let filename = format!("TCraft_Cloud_Backup_{}.json", ts);
    let json = serde_json::to_string_pretty(ws).map_err(|e| e.to_string())?;

    let mut results = Vec::new();

    // 1. Local sync folder (works natively for Apple iCloud Drive, Google Drive Desktop, OneDrive, Dropbox)
    let dir_str = cfg.local_sync_dir.trim();
    if !dir_str.is_empty() {
        let target_dir = Path::new(dir_str).join("TCraft_Backups");
        std::fs::create_dir_all(&target_dir)
            .map_err(|e| format!("Failed to create {}: {}", target_dir.display(), e))?;
        let out_file = target_dir.join(&filename);
        std::fs::write(&out_file, &json)
            .map_err(|e| format!("Failed to write {}: {}", out_file.display(), e))?;
        results.push(format!("Saved to {}", out_file.display()));
    }

    // 2. Direct Cloud API upload when OAuth access token is configured
    let token = cfg.access_token.trim();
    if !token.is_empty() && cfg.provider != CloudProvider::AppleICloud {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        let api_msg = rt.block_on(async {
            let client = reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .build()
                .map_err(|e| e.to_string())?;
            match cfg.provider {
                CloudProvider::GoogleDrive => {
                    let resp = client
                        .post("https://www.googleapis.com/upload/drive/v3/files?uploadType=media")
                        .bearer_auth(token)
                        .header("Content-Type", "application/json")
                        .body(json.clone())
                        .send()
                        .await
                        .map_err(|e| format!("Google Drive upload error: {}", e))?;
                    if resp.status().is_success() {
                        Ok("Uploaded to Google Drive API".to_string())
                    } else {
                        Err(format!("Google Drive API HTTP {}", resp.status().as_u16()))
                    }
                }
                CloudProvider::OneDrive => {
                    let url = format!(
                        "https://graph.microsoft.com/v1.0/me/drive/root:/TCraft_Backups/{}:/content",
                        filename
                    );
                    let resp = client
                        .put(&url)
                        .bearer_auth(token)
                        .header("Content-Type", "application/json")
                        .body(json.clone())
                        .send()
                        .await
                        .map_err(|e| format!("OneDrive upload error: {}", e))?;
                    if resp.status().is_success() {
                        Ok("Uploaded to Microsoft OneDrive API".to_string())
                    } else {
                        Err(format!("OneDrive API HTTP {}", resp.status().as_u16()))
                    }
                }
                CloudProvider::Dropbox => {
                    let arg = format!(
                        "{{\"path\":\"/TCraft_Backups/{}\",\"mode\":\"overwrite\",\"autorename\":true}}",
                        filename
                    );
                    let resp = client
                        .post("https://content.dropboxapi.com/2/files/upload")
                        .bearer_auth(token)
                        .header("Dropbox-API-Arg", arg)
                        .header("Content-Type", "application/octet-stream")
                        .body(json.clone())
                        .send()
                        .await
                        .map_err(|e| format!("Dropbox upload error: {}", e))?;
                    if resp.status().is_success() {
                        Ok("Uploaded to Dropbox API".to_string())
                    } else {
                        Err(format!("Dropbox API HTTP {}", resp.status().as_u16()))
                    }
                }
                CloudProvider::AppleICloud => unreachable!(),
            }
        })?;
        results.push(api_msg);
    }

    if results.is_empty() {
        return Err(format!(
            "Configure a local sync folder or API access token for {}",
            cfg.provider.label()
        ));
    }

    Ok(results.join(" | "))
}

pub fn list_cloud_backups(cfg: &CloudConnectorConfig) -> Vec<PathBuf> {
    let dir_str = cfg.local_sync_dir.trim();
    if dir_str.is_empty() {
        return Vec::new();
    }
    let target_dir = Path::new(dir_str).join("TCraft_Backups");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&target_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    files.sort();
    files.reverse();
    files
}

pub fn restore_workspace_from_cloud_file(path: &Path) -> Result<WorkspaceData, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let ws: WorkspaceData =
        serde_json::from_str(&text).map_err(|e| format!("Invalid cloud backup JSON: {}", e))?;
    if ws.companies.is_empty() {
        return Err("Cloud backup contains zero companies".into());
    }
    Ok(ws)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sample_data::create_default_workspace;

    #[test]
    fn test_cloud_backup_save_and_restore_roundtrip() {
        let tmp = std::env::temp_dir().join(format!(
            "tcraft_cloud_test_{}",
            chrono::Utc::now().timestamp_millis()
        ));
        std::fs::create_dir_all(&tmp).unwrap();
        let cfg = CloudConnectorConfig {
            provider: CloudProvider::AppleICloud,
            enabled: true,
            local_sync_dir: tmp.display().to_string(),
            access_token: String::new(),
            remote_folder_id: String::new(),
            auto_backup_on_save: false,
            last_synced_utc: String::new(),
            last_status: String::new(),
        };
        let ws = create_default_workspace();
        let msg = save_progress_to_cloud(&cfg, &ws).unwrap();
        assert!(msg.contains("TCraft_Backups"));
        let files = list_cloud_backups(&cfg);
        assert_eq!(files.len(), 1);
        let restored = restore_workspace_from_cloud_file(&files[0]).unwrap();
        assert_eq!(restored.companies.len(), ws.companies.len());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_remote_db_connection_summary_and_validation() {
        let pg = RemoteDbConfig::default();
        assert!(pg.connection_summary().starts_with("postgres://"));
        let bad = RemoteDbConfig {
            host: String::new(),
            ..Default::default()
        };
        assert!(test_remote_db_connection(&bad).is_err());
    }
}
