//! Anmeldung: Benutzer mit Passwort (Argon2-Hash) und Sitzungen.
//!
//! Benutzer stehen in `<jobs_dir>/benutzer.json`. Gibt es die Datei, verlangt jede API-Anfrage
//! eine Sitzung (`Authorization: Bearer <sitzung>`) aus `POST /api/login`. Sitzungen leben im
//! Speicher, 12 Stunden; nach einem Neustart meldet man sich neu an.
//! Vorerst gibt es nur die Rolle `admin`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier};
use serde::{Deserialize, Serialize};

const SESSION: Duration = Duration::from_secs(12 * 3600);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub name: String,
    /// Argon2-Hash im PHC-Format.
    pub hash: String,
    pub rolle: String,
}

pub fn users_file(jobs_dir: &Path) -> PathBuf {
    jobs_dir.join("benutzer.json")
}

pub fn load_users(jobs_dir: &Path) -> Result<Vec<User>> {
    let p = users_file(jobs_dir);
    if !p.exists() {
        return Ok(Vec::new());
    }
    let s = std::fs::read_to_string(&p).with_context(|| format!("{}", p.display()))?;
    serde_json::from_str(&s).with_context(|| format!("{} nicht lesbar", p.display()))
}

fn save_users(jobs_dir: &Path, users: &[User]) -> Result<()> {
    std::fs::create_dir_all(jobs_dir)?;
    let p = users_file(jobs_dir);
    std::fs::write(&p, serde_json::to_string_pretty(users)?)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("Zufallszahlen");
    b
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn hash_password(pw: &str) -> Result<String> {
    let salt = argon2::password_hash::SaltString::encode_b64(&random_bytes::<16>())
        .map_err(|e| anyhow::anyhow!("Salt: {e}"))?;
    Ok(Argon2::default()
        .hash_password(pw.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("Hash: {e}"))?
        .to_string())
}

pub fn verify(pw: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|h| Argon2::default().verify_password(pw.as_bytes(), &h).is_ok())
        .unwrap_or(false)
}

/// Neues zufälliges Passwort, gut lesbar (ohne 0/O, 1/l).
pub fn random_password() -> String {
    const A: &[u8] = b"abcdefghijkmnpqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    random_bytes::<16>()
        .iter()
        .map(|b| A[*b as usize % A.len()] as char)
        .collect()
}

/// Passwort für einen Benutzer setzen; legt ihn an, falls er fehlt (Rolle `admin`).
pub fn set_password(jobs_dir: &Path, name: &str, pw: &str) -> Result<()> {
    if name.trim().is_empty() {
        bail!("Benutzername fehlt");
    }
    if pw.chars().count() < 10 {
        bail!("Passwort zu kurz (mindestens 10 Zeichen)");
    }
    let mut users = load_users(jobs_dir)?;
    let hash = hash_password(pw)?;
    match users.iter_mut().find(|u| u.name == name) {
        Some(u) => u.hash = hash,
        None => users.push(User {
            name: name.to_owned(),
            hash,
            rolle: "admin".into(),
        }),
    }
    save_users(jobs_dir, &users)
}

/// Sitzungen im Speicher: Token → (Benutzer, Ablauf).
#[derive(Default)]
pub struct Sessions {
    map: Mutex<HashMap<String, (String, Instant)>>,
}

impl Sessions {
    pub fn create(&self, user: &str) -> String {
        let t = hex(&random_bytes::<32>());
        let mut m = self.map.lock().unwrap();
        m.retain(|_, (_, exp)| *exp > Instant::now());
        m.insert(t.clone(), (user.to_owned(), Instant::now() + SESSION));
        t
    }

    pub fn user(&self, token: &str) -> Option<String> {
        let m = self.map.lock().unwrap();
        m.get(token)
            .filter(|(_, exp)| *exp > Instant::now())
            .map(|(u, _)| u.clone())
    }

    pub fn remove(&self, token: &str) {
        self.map.lock().unwrap().remove(token);
    }

    /// Alle Sitzungen eines Benutzers ausser der genannten beenden (nach Passwortwechsel).
    pub fn remove_others(&self, user: &str, keep: &str) {
        self.map
            .lock()
            .unwrap()
            .retain(|t, (u, _)| u != user || t == keep);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passwort_und_sitzung() {
        let dir = std::env::temp_dir().join(format!("maigrate-auth-{}", hex(&random_bytes::<4>())));
        assert!(set_password(&dir, "admin", "kurz").is_err());
        let pw = random_password();
        assert_eq!(pw.len(), 16);
        set_password(&dir, "admin", &pw).unwrap();
        let users = load_users(&dir).unwrap();
        assert_eq!(users.len(), 1);
        assert!(users[0].hash.starts_with("$argon2"));
        assert!(verify(&pw, &users[0].hash));
        assert!(!verify("falsch-falsch", &users[0].hash));
        let s = Sessions::default();
        let t = s.create("admin");
        assert_eq!(s.user(&t).as_deref(), Some("admin"));
        s.remove(&t);
        assert_eq!(s.user(&t), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
