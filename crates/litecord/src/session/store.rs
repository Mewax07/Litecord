use std::{
    fs::{self},
    path::{Path, PathBuf},
    str,
};

use anyhow::{Context, Ok, Result};
use serde::{Deserialize, Serialize};

use crate::session::crypto::{SALT_LEN, SessionKey};

const APP_NAME: &str = ".litecord";

fn app_dir() -> Result<PathBuf> {
    let base = dirs::data_dir().context("Unable to locate the user data folder.")?;
    let dir = base.join(APP_NAME);
    let _ = fs::create_dir_all(&dir);
    Ok(dir)
}

fn sessions_dir() -> Result<PathBuf> {
    let dir = app_dir()?.join("sessions");
    let _ = fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn index_path() -> Result<PathBuf> {
    Ok(app_dir()?.join("index.json"))
}

fn session_path(user_id: &str) -> Result<PathBuf> {
    let safe_id: String = user_id
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
        .collect();

    anyhow::ensure!(!safe_id.is_empty(), "Invalid user_id: {}.", user_id);
    Ok(sessions_dir()?.join(format!("{}.dat", safe_id)))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredSession {
    pub token: String,
    pub user_id: String,
    pub email: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct SessionIndex {
    entries: Vec<IndexEntry>,
    active: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct IndexEntry {
    user_id: String,
    email: String,
}

#[allow(unused)]
impl SessionIndex {
    fn load() -> Result<Self> {
        let path = index_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let json = fs::read_to_string(&path).context("Failed to read the index.")?;
        serde_json::from_str(&json).context("Corrupted index.")
    }

    fn save(&self) -> Result<()> {
        let path = index_path()?;
        let json = serde_json::to_string_pretty(self)?;

        let tmp = path.with_extension("tmp");
        fs::write(&tmp, &json).context("Temporary index write failed.")?;
        fs::rename(&tmp, &path).context("Failed index replacement.")?;
        Ok(())
    }

    fn upsert(&mut self, session: &StoredSession) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.user_id == session.user_id) {
            e.email = session.email.clone();
        } else {
            self.entries.push(IndexEntry {
                user_id: session.user_id.clone(),
                email: session.email.clone(),
            });
        }
        self.active = Some(session.user_id.clone());
    }

    fn remove(&mut self, user_id: &str) {
        self.entries.retain(|e| e.user_id != user_id);
        if self.active.as_deref() == Some(user_id) {
            self.active = self.entries.first().map(|e| e.user_id.clone());
        }
    }

    fn contains(&self, user_id: &str) -> bool {
        self.entries.iter().any(|e| e.user_id == user_id)
    }
}

pub fn list_all_sessions() -> Result<Vec<(StoredSession, bool)>> {
    let index = SessionIndex::load()?;

    let sessions = index
        .entries
        .into_iter()
        .map(|entry| {
            let is_active = index.active.as_deref() == Some(&entry.user_id);

            (
                StoredSession {
                    token: String::new(),
                    user_id: entry.user_id,
                    email: entry.email,
                },
                is_active,
            )
        })
        .collect();

    Ok(sessions)
}

pub fn get_active_session_info() -> Result<Option<StoredSession>> {
    let index = SessionIndex::load()?;
    Ok(index.active.and_then(|user_id| {
        index
            .entries
            .iter()
            .find(|e| e.user_id == user_id)
            .map(|e| StoredSession {
                token: String::new(),
                user_id: e.user_id.clone(),
                email: e.email.clone(),
            })
    }))
}

fn write_session_file(path: &Path, session: &StoredSession, pin: &str) -> Result<()> {
    let json = serde_json::to_vec(session)?;
    let (key, salt) = SessionKey::new_from_pin(pin)?;
    let blob = key.encrypt(&json, &salt)?;

    let tmp = path.with_extension("tmp");
    fs::write(&tmp, &blob).context("Temporary session file write failed.")?;
    fs::rename(&tmp, &path).context("Failed replace session file.")?;
    Ok(())
}

fn read_session_file(path: &Path, pin: &str) -> Result<StoredSession> {
    let blob = fs::read(path).context("session file read failed.")?;

    anyhow::ensure!(blob.len() > SALT_LEN, "Session file corrupted.");
    let salt: [u8; SALT_LEN] = blob[..SALT_LEN].try_into().context("Invalid salt")?;

    let key = SessionKey::from_pin_and_salt(pin, &salt)?;
    let json = key.decrypt(&blob)?;

    serde_json::from_slice(&json).context("Session data corrupted")
}

pub fn save_session(session: &StoredSession, pin: &str) -> Result<()> {
    write_session_file(&session_path(&session.user_id)?, session, pin)?;

    let mut index = SessionIndex::load()?;
    index.upsert(session);
    index.save()
}

pub fn load_active_session(pin: &str) -> Result<Option<StoredSession>> {
    let index = SessionIndex::load()?;
    match index.active {
        Some(user_id) => load_session_by_id(&user_id, pin),
        None => Ok(None),
    }
}

pub fn load_session_by_id(user_id: &str, pin: &str) -> Result<Option<StoredSession>> {
    let path = session_path(user_id)?;
    if !path.exists() {
        return Ok(None);
    }
    Ok(Some(read_session_file(&path, pin)?))
}

pub fn switch_session(user_id: &str) -> Result<()> {
    let mut index = SessionIndex::load()?;
    anyhow::ensure!(index.contains(user_id), "No sessions known for user_id={}", user_id);
    index.active = Some(user_id.to_string());
    index.save()
}

pub fn delete_session(user_id: &str) -> Result<()> {
    let path = session_path(user_id)?;
    if path.exists() {
        fs::remove_file(&path).with_context(|| format!("Failed to delete {}", path.display()))?;
    }

    let mut index = SessionIndex::load()?;
    index.remove(user_id);
    index.save()
}

pub fn delete_all_sessions() -> Result<()> {
    let dir = sessions_dir()?;
    if dir.exists() {
        fs::remove_dir_all(&dir).context("Failed to delete the sessions folder")?;
    }
    let path = index_path()?;
    if path.exists() {
        fs::remove_file(&path).context("Failed to delete the index")?;
    }
    Ok(())
}

pub fn has_active_session() -> Result<bool> {
    let index = SessionIndex::load()?;
    Ok(index.active.is_some())
}
