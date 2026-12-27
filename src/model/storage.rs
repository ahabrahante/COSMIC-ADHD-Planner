// SPDX-License-Identifier: GPL-3.0-or-later

use super::{settings::Settings, task::Task};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const APP_ID: &str = "dev.ahabrahante.AdhdPlanner";
const FILE_NAME: &str = "data.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataFile {
    pub version: u32,
    pub settings: Settings,
    pub tasks: Vec<Task>,
}

impl Default for DataFile {
    fn default() -> Self {
        Self {
            version: 1,
            settings: Settings::default(),
            tasks: Vec::new(),
        }
    }
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share"))
        })
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(APP_ID)
}

pub fn data_path() -> PathBuf {
    data_dir().join(FILE_NAME)
}

pub fn load() -> DataFile {
    let path = data_path();
    let Ok(contents) = fs::read_to_string(&path) else {
        return DataFile::default();
    };
    match serde_json::from_str::<DataFile>(&contents) {
        Ok(mut data) => {
            data.settings = data.settings.normalized();
            if data.version == 0 {
                data.version = 1;
            }
            data
        }
        Err(err) => {
            eprintln!("adhd-planner: failed to load {}: {err}", path.display());
            DataFile::default()
        }
    }
}

pub fn save(data: &DataFile) -> Result<(), String> {
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("create data dir {}: {e}", dir.display()))?;
    let path = data_path();
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(data).map_err(|e| format!("serialize data: {e}"))?;
    fs::write(&tmp, body).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, &path).map_err(|e| format!("rename {}: {e}", path.display()))?;
    Ok(())
}

pub fn export_to(path: &std::path::Path, data: &DataFile) -> Result<(), String> {
    let body = serde_json::to_string_pretty(data).map_err(|e| format!("serialize data: {e}"))?;
    fs::write(path, body).map_err(|e| format!("write {}: {e}", path.display()))
}

pub fn import_from(path: &std::path::Path) -> Result<DataFile, String> {
    let contents = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut data: DataFile = serde_json::from_str(&contents).map_err(|e| format!("parse {}: {e}", path.display()))?;
    data.settings = data.settings.normalized();
    if data.version == 0 {
        data.version = 1;
    }
    Ok(data)
}
