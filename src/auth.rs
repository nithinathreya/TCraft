use crate::models::UserRole;
use aes_gcm::aead::rand_core::RngCore;
use aes_gcm::aead::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SetupMode {
    #[default]
    Unconfigured,
    Normal,
    Developer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub role: UserRole,
    pub password_hash: String,
    pub salt: String,
    pub active: bool,
    pub created_at: String,
    pub created_by: String,
}

const PBKDF2_ITERS: u32 = 100_000;
const PBKDF2_PREFIX: &str = "$pbkdf2-sha256$100000$";

/// Fills `buf` with cryptographically secure random bytes from the OS CSPRNG.
pub fn csprng_bytes(buf: &mut [u8]) {
    OsRng.fill_bytes(buf);
}

/// Returns `num_bytes` of OS CSPRNG entropy encoded as lowercase hex.
pub fn csprng_hex(num_bytes: usize) -> String {
    let mut buf = vec![0u8; num_bytes];
    csprng_bytes(&mut buf);
    buf.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Constant-time byte slice comparison to prevent timing side-channels.
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Computes RFC 2104 HMAC-SHA256.
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let mut h = Sha256::new();
        h.update(key);
        k_block[..32].copy_from_slice(&h.finalize());
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k_block[i];
        opad[i] ^= k_block[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(message);
    let inner_digest = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_digest);
    let mut out = [0u8; 32];
    out.copy_from_slice(&outer.finalize());
    out
}

/// Derives a 32-byte key using PBKDF2-HMAC-SHA256.
pub fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32) -> [u8; 32] {
    let mut msg = Vec::with_capacity(salt.len() + 4);
    msg.extend_from_slice(salt);
    msg.extend_from_slice(&1u32.to_be_bytes());
    let mut u = hmac_sha256(password, &msg);
    let mut out = u;
    for _ in 1..iterations {
        u = hmac_sha256(password, &u);
        for i in 0..32 {
            out[i] ^= u[i];
        }
    }
    out
}

fn legacy_sha256_hash(password: &str, salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt.as_bytes());
    hasher.update(b"::");
    hasher.update(password.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn hash_password(password: &str, salt: &str) -> String {
    let dk = pbkdf2_hmac_sha256(password.as_bytes(), salt.as_bytes(), PBKDF2_ITERS);
    let hex: String = dk.iter().map(|b| format!("{:02x}", b)).collect();
    format!("{}{}", PBKDF2_PREFIX, hex)
}

pub fn create_auth_user(
    username: &str,
    display_name: &str,
    password: &str,
    role: UserRole,
    created_by: &str,
) -> Result<AuthUser, String> {
    let uname = username.trim().to_string();
    if uname.is_empty() {
        return Err("Username cannot be empty".into());
    }
    if password.len() < 8 {
        return Err("Password must be at least 8 characters".into());
    }
    let now = chrono::Utc::now();
    let salt = format!("tc_{}", csprng_hex(16));
    let password_hash = hash_password(password, &salt);
    Ok(AuthUser {
        id: format!("auth_{}", csprng_hex(8)),
        username: uname.clone(),
        display_name: if display_name.trim().is_empty() {
            uname
        } else {
            display_name.trim().to_string()
        },
        role,
        password_hash,
        salt,
        active: true,
        created_at: now.format("%Y-%m-%d %H:%M UTC").to_string(),
        created_by: created_by.to_string(),
    })
}

pub fn verify_password(user: &AuthUser, password: &str) -> bool {
    if !user.active {
        return false;
    }
    if user.password_hash.starts_with(PBKDF2_PREFIX) {
        let computed = hash_password(password, &user.salt);
        constant_time_eq(computed.as_bytes(), user.password_hash.as_bytes())
    } else {
        // Backward compatibility for legacy SHA-256 hashes
        let computed = legacy_sha256_hash(password, &user.salt);
        constant_time_eq(computed.as_bytes(), user.password_hash.as_bytes())
    }
}

pub fn authenticate<'a>(
    users: &'a [AuthUser],
    username: &str,
    password: &str,
) -> Result<&'a AuthUser, String> {
    let uname = username.trim();
    let user = users
        .iter()
        .find(|u| u.username.eq_ignore_ascii_case(uname))
        .ok_or_else(|| format!("User '{}' not found", uname))?;
    if !user.active {
        return Err(format!("User '{}' is deactivated", uname));
    }
    if !verify_password(user, password) {
        return Err("Invalid password".into());
    }
    Ok(user)
}

/// Strictly enforces that ONLY an active Administrator can add new users.
pub fn add_user_by_admin(
    actor: Option<&AuthUser>,
    users: &mut Vec<AuthUser>,
    username: &str,
    display_name: &str,
    password: &str,
    role: UserRole,
) -> Result<AuthUser, String> {
    let admin = actor.ok_or_else(|| "Not logged in".to_string())?;
    if !admin.active || admin.role != UserRole::Admin {
        return Err("Access denied: only an Administrator can add new users".into());
    }
    let uname = username.trim();
    if users
        .iter()
        .any(|u| u.username.eq_ignore_ascii_case(uname))
    {
        return Err(format!("Username '{}' already exists", uname));
    }
    let new_user = create_auth_user(uname, display_name, password, role, &admin.username)?;
    users.push(new_user.clone());
    Ok(new_user)
}

pub fn default_developer_admin() -> AuthUser {
    create_auth_user(
        "dev",
        "Developer Admin",
        "dev12345",
        UserRole::Admin,
        "setup_wizard",
    )
    .expect("valid default dev admin")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auth_admin_only_user_creation_and_login() {
        let admin = create_auth_user("admin", "Main Admin", "secret123", UserRole::Admin, "setup")
            .unwrap();
        let mut users = vec![admin.clone()];

        // Admin can add an Accountant
        let acct = add_user_by_admin(
            Some(&admin),
            &mut users,
            "priya",
            "Priya CA",
            "pass4567",
            UserRole::Accountant,
        )
        .unwrap();
        assert_eq!(acct.role, UserRole::Accountant);

        // Non-admin cannot add users
        let err = add_user_by_admin(
            Some(&acct),
            &mut users,
            "viewer1",
            "Viewer",
            "pass7890",
            UserRole::Viewer,
        )
        .unwrap_err();
        assert!(err.contains("only an Administrator"));

        // Weak password rejected
        assert!(add_user_by_admin(
            Some(&admin),
            &mut users,
            "short",
            "Short",
            "123",
            UserRole::Viewer,
        )
        .is_err());

        // Authenticate works with right password and fails with wrong password
        assert!(authenticate(&users, "priya", "pass4567").is_ok());
        assert!(authenticate(&users, "priya", "wrong").is_err());
    }
}
