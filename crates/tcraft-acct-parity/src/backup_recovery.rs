use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackupFrequency {
    Hourly,
    DailyAt(u8, u8),
    Weekly(u8, u8, u8),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupScheduleSpec {
    pub id: String,
    pub name: String,
    pub destination_dir: String,
    pub cloud_provider: Option<String>,
    pub frequency: BackupFrequency,
    pub retention_count: usize,
    pub encrypted: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupRecordEntry {
    pub id: String,
    pub schedule_id: String,
    pub file_path: String,
    pub created_utc: String,
    pub size_bytes: u64,
    pub sha256_hex: String,
    pub status: String,
}

/// Generates a deterministic 32-character base32-style recovery key from 20 bytes of entropy.
pub fn encode_recovery_key(entropy: &[u8; 20]) -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut out = String::with_capacity(32);
    let mut bits: u32 = 0;
    let mut bit_count: u8 = 0;
    for &b in entropy {
        bits = (bits << 8) | (b as u32);
        bit_count += 8;
        while bit_count >= 5 {
            bit_count -= 5;
            out.push(ALPHABET[((bits >> bit_count) & 0x1F) as usize] as char);
        }
    }
    out
}

/// Builds a macOS launchd plist invoking `<exe> --run-backup <schedule_id>`.
pub fn build_launchd_plist(exe_path: &str, schedule: &BackupScheduleSpec) -> String {
    let (hour, minute) = match schedule.frequency {
        BackupFrequency::Hourly => (0, 0),
        BackupFrequency::DailyAt(h, m) | BackupFrequency::Weekly(_, h, m) => (h.min(23), m.min(59)),
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>Label</key><string>com.tcraft.autobackup.{}</string>
  <key>ProgramArguments</key><array>
    <string>{}</string><string>--run-backup</string><string>{}</string>
  </array>
  <key>StartCalendarInterval</key><dict>
    <key>Hour</key><integer>{}</integer><key>Minute</key><integer>{}</integer>
  </dict>
</dict></plist>"#,
        schedule.id, exe_path, schedule.id, hour, minute
    )
}

/// Builds a Linux systemd user timer unit file.
pub fn build_systemd_timer(schedule: &BackupScheduleSpec) -> String {
    let on_cal = match schedule.frequency {
        BackupFrequency::Hourly => "hourly".to_string(),
        BackupFrequency::DailyAt(h, m) => format!("*-*-* {:02}:{:02}:00", h.min(23), m.min(59)),
        BackupFrequency::Weekly(_, h, m) => format!("Sun *-*-* {:02}:{:02}:00", h.min(23), m.min(59)),
    };
    format!(
        "[Unit]\nDescription=TCraft Auto Backup ({})\n\n[Timer]\nOnCalendar={}\nPersistent=true\n\n[Install]\nWantedBy=timers.target\n",
        schedule.name, on_cal
    )
}
