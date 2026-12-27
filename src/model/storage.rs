// SPDX-License-Identifier: GPL-3.0-or-later

use super::{block::{BlockKind, PlannerBlock}, settings::Settings, task::Task};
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
    #[serde(default)]
    pub tasks: Vec<Task>,
    #[serde(default)]
    pub blocks: Vec<PlannerBlock>,
}

impl Default for DataFile {
    fn default() -> Self {
        Self {
            version: 2,
            settings: Settings::default(),
            tasks: Vec::new(),
            blocks: Vec::new(),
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
    match parse_data(&contents) {
        Ok(data) => data,
        Err(err) => {
            eprintln!("adhd-planner: failed to load {}: {err}", path.display());
            DataFile::default()
        }
    }
}

fn parse_data(contents: &str) -> Result<DataFile, String> {
    let value: serde_json::Value = serde_json::from_str(contents).map_err(|e| e.to_string())?;
    let version = value.get("version").and_then(|v| v.as_u64()).unwrap_or(1);
    if version >= 2 {
        let mut data: DataFile = serde_json::from_value(value).map_err(|e| e.to_string())?;
        data.version = 2;
        data.settings = data.settings.normalized();
        return Ok(data);
    }
    migrate_v1(value)
}

fn migrate_v1(mut value: serde_json::Value) -> Result<DataFile, String> {
    let settings = value
        .get("settings")
        .cloned()
        .map(serde_json::from_value::<Settings>)
        .transpose()
        .map_err(|e| e.to_string())?
        .unwrap_or_default()
        .normalized();

    let today = today_local_iso();
    let mut tasks: Vec<Task> = Vec::new();
    let mut blocks: Vec<PlannerBlock> = Vec::new();

    let Some(arr) = value.get_mut("tasks").and_then(|v| v.as_array_mut()) else {
        return Ok(DataFile { version: 2, settings, tasks, blocks });
    };

    for item in arr.iter_mut() {
        let obj = match item.as_object() {
            Some(o) => o,
            None => continue,
        };
        let id = obj.get("id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        let title = obj.get("title").and_then(|v| v.as_str()).unwrap_or_default().to_string();
        let notes = obj.get("notes").and_then(|v| v.as_str()).map(|s| s.to_string()).filter(|s| !s.trim().is_empty());
        let estimated_minutes = obj.get("estimatedMinutes").and_then(|v| v.as_u64()).map(|n| n as u32);
        let is_done = obj.get("isDone").and_then(|v| v.as_bool()).unwrap_or(false);
        let created_at = obj.get("createdAt").and_then(|v| v.as_str()).unwrap_or(&today).to_string();
        let completed_at = obj.get("completedAt").and_then(|v| v.as_str()).map(|s| s.to_string());
        let selected_for_date = obj.get("selectedForDate").and_then(|v| v.as_str()).map(|s| s.to_string());
        let planned_start = obj.get("plannedStart").and_then(|v| v.as_str()).map(|s| s.to_string());
        let planned_end = obj.get("plannedEnd").and_then(|v| v.as_str()).map(|s| s.to_string());

        if let (Some(start), Some(end)) = (planned_start.clone(), planned_end.clone()) {
            let date = selected_for_date.clone().unwrap_or_else(|| today.clone());
            let mut block = PlannerBlock::new(
                date,
                start,
                end,
                title.clone(),
                BlockKind::Task,
                Some(id.clone()),
                notes.clone(),
                created_at.clone(),
            );
            block.remind = true;
            block.is_done = is_done;
            blocks.push(block);
        }

        tasks.push(Task {
            id,
            title,
            notes,
            estimated_minutes,
            is_done,
            created_at,
            completed_at,
            selected_for_date,
        });
    }

    Ok(DataFile { version: 2, settings, tasks, blocks })
}

fn today_local_iso() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn save(data: &DataFile) -> Result<(), String> {
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("create data dir {}: {e}", dir.display()))?;
    let path = data_path();
    let tmp = path.with_extension("json.tmp");
    let mut out = data.clone();
    out.version = 2;
    let body = serde_json::to_string_pretty(&out).map_err(|e| format!("serialize data: {e}"))?;
    fs::write(&tmp, body).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, &path).map_err(|e| format!("rename {}: {e}", path.display()))?;
    Ok(())
}

pub fn export_to(path: &std::path::Path, data: &DataFile) -> Result<(), String> {
    let mut out = data.clone();
    out.version = 2;
    let body = serde_json::to_string_pretty(&out).map_err(|e| format!("serialize data: {e}"))?;
    fs::write(path, body).map_err(|e| format!("write {}: {e}", path.display()))
}

pub fn import_from(path: &std::path::Path) -> Result<DataFile, String> {
    let contents = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut data = parse_data(&contents)?;
    data.settings = data.settings.normalized();
    data.version = 2;
    Ok(data)
}
