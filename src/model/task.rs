// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub estimated_minutes: Option<u32>,
    pub is_done: bool,
    pub created_at: String,
    pub completed_at: Option<String>,
    /// ISO date (YYYY-MM-DD) when selected for "Hoy"; None means only in Integral.
    #[serde(default)]
    pub selected_for_date: Option<String>,
}

impl Task {
    pub fn new(title: String, created_at: String) -> Self {
        Self {
            id: make_id(&created_at),
            title,
            notes: None,
            estimated_minutes: None,
            is_done: false,
            created_at,
            completed_at: None,
            selected_for_date: None,
        }
    }
}

pub fn make_id(seed: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let clean: String = seed
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    format!("{}-{}-{}", clean, nanos, std::process::id())
}
