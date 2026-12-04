//! Automated Background Backups (Tokio Cron-Style Scheduler & AES-256-GCM + Gzip Sealing)

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const MAGIC: &[u8; 6] = b"TCBAK1";

fn derive_aes_key(passphrase: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"TCRAFT_BACKUP_KEY_V1:");
    hasher.update(passphrase.as_bytes());
    let res = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&res);
    key
}

fn generate_nonce_12() -> [u8; 12] {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    let mut hasher = Sha256::new();
    hasher.update(nanos.to_le_bytes());
    let digest = hasher.finalize();
    let mut n = [0u8; 12];
    n.copy_from_slice(&digest[..12]);
    n
}

/// Compresses `db_path` with Gzip and encrypts/seals it using AES-256-GCM into a `.tcbak` archive.
pub fn create_encrypted_backup(
    db_path: &Path,
    out_dir: &Path,
    passphrase: &str,
) -> Result<PathBuf, String> {
    if !db_path.exists() {
        return Err(format!("Database file not found: {}", db_path.display()));
    }
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let raw_bytes = fs::read(db_path).map_err(|e| e.to_string())?;

    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&raw_bytes).map_err(|e| e.to_string())?;
    let compressed = encoder.finish().map_err(|e| e.to_string())?;

    let key = derive_aes_key(passphrase);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let nonce_bytes = generate_nonce_12();
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, compressed.as_ref())
        .map_err(|e| format!("Backup encryption error: {}", e))?;

    let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let out_path = out_dir.join(format!("TCraft_Sealed_Backup_{}.tcbak", ts));
    let mut out = Vec::with_capacity(MAGIC.len() + 12 + ciphertext.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    fs::write(&out_path, out).map_err(|e| e.to_string())?;
    Ok(out_path)
}

/// Verifies, decrypts, and decompresses a `.tcbak` sealed backup archive.
pub fn restore_encrypted_backup(
    tcbak_path: &Path,
    passphrase: &str,
    dest_db_path: &Path,
) -> Result<(), String> {
    let data = fs::read(tcbak_path).map_err(|e| e.to_string())?;
    if data.len() < MAGIC.len() + 12 || &data[..6] != MAGIC {
        return Err("Invalid .tcbak backup header".into());
    }
    let nonce = Nonce::from_slice(&data[6..18]);
    let ciphertext = &data[18..];

    let key = derive_aes_key(passphrase);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
    let compressed = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "Decryption failed: wrong key or tampered backup".to_string())?;

    let mut decoder = GzDecoder::new(&compressed[..]);
    let mut raw = Vec::new();
    decoder.read_to_end(&mut raw).map_err(|e| format!("Decompress error: {}", e))?;

    if let Some(parent) = dest_db_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    fs::write(dest_db_path, raw).map_err(|e| e.to_string())?;
    Ok(())
}

/// Spawns a periodic background Tokio backup scheduler (cron-like interval).
#[allow(dead_code)]
pub fn spawn_backup_scheduler(
    db_path: PathBuf,
    out_dir: PathBuf,
    passphrase: String,
    interval_secs: u64,
    stop_flag: Arc<AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .expect("backup runtime");
        rt.block_on(async move {
            let mut ticker = tokio::time::interval(Duration::from_secs(interval_secs.max(1)));
            ticker.tick().await; // skip immediate tick
            while !stop_flag.load(Ordering::Relaxed) {
                ticker.tick().await;
                if stop_flag.load(Ordering::Relaxed) {
                    break;
                }
                let _ = create_encrypted_backup(&db_path, &out_dir, &passphrase);
            }
        });
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypted_backup_seal_and_tamper_detection() {
        let tmp = std::env::temp_dir();
        let src_db = tmp.join("tcraft_bk_src.db");
        let dst_db = tmp.join("tcraft_bk_dst.db");
        let bk_dir = tmp.join("tcraft_bk_sealed_dir");
        let _ = fs::remove_dir_all(&bk_dir);

        fs::write(&src_db, b"SQLite format 3\0test_payload_12345").unwrap();
        let archive = create_encrypted_backup(&src_db, &bk_dir, "MySecretKey!").unwrap();
        assert!(archive.exists());

        // Wrong passphrase must fail
        assert!(restore_encrypted_backup(&archive, "WrongKey", &dst_db).is_err());

        // Correct passphrase restores exact bytes
        restore_encrypted_backup(&archive, "MySecretKey!", &dst_db).unwrap();
        assert_eq!(fs::read(&dst_db).unwrap(), fs::read(&src_db).unwrap());

        let _ = fs::remove_file(&src_db);
        let _ = fs::remove_file(&dst_db);
        let _ = fs::remove_dir_all(&bk_dir);
    }
}
