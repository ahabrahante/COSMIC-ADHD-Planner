// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    pub is_done: bool,
    pub created_at: String,
    pub completed_at: Option<String>,
    /// ISO date (YYYY-MM-DD) when selected for "Hoy"; None means only in Integral.
    pub selected_for_date: Option<String>,
    /// HH:MM 24h local time.
    pub planned_start: Option<String>,
    /// HH:MM 24h local time.
    pub planned_end: Option<String>,
}

impl Task {
    pub fn new(title: String, created_at: String) -> Self {
        Self {
            id: make_id(&created_at),
            title,
            is_done: false,
            created_at,
            completed_at: None,
            selected_for_date: None,
            planned_start: None,
            planned_end: None,
        }
    }
}

fn make_id(created_at: &str) -> String {
    // Simple unique-enough local id: timestamp + counter-free suffix from nanos if present.
    // For MVP we also append a random-ish value from the process clock.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    format!("{}-{}", created_at.replace([':', '-', '.', 'T', 'Z', '+'], ""), nanos)
}
