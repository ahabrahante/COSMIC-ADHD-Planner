// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BlockKind {
    Task,
    Appointment,
    Work,
    Meal,
    Selfcare,
    Recreation,
    Other,
}

impl BlockKind {
    pub fn default_remind(&self) -> bool {
        matches!(self, BlockKind::Task | BlockKind::Appointment)
    }

    pub fn all_non_task() -> &'static [BlockKind] {
        &[
            BlockKind::Appointment,
            BlockKind::Work,
            BlockKind::Meal,
            BlockKind::Selfcare,
            BlockKind::Recreation,
            BlockKind::Other,
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlannerBlock {
    pub id: String,
    pub date: String,  // YYYY-MM-DD local
    pub start: String, // HH:MM
    pub end: String,   // HH:MM
    pub title: String,
    pub kind: BlockKind,
    #[serde(default)]
    pub task_id: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default = "default_true")]
    pub remind: bool,
    #[serde(default)]
    pub is_done: bool,
    pub created_at: String,
}

fn default_true() -> bool {
    true
}

impl PlannerBlock {
    pub fn new(
        date: String,
        start: String,
        end: String,
        title: String,
        kind: BlockKind,
        task_id: Option<String>,
        notes: Option<String>,
        created_at: String,
    ) -> Self {
        let remind = kind.default_remind();
        Self {
            id: super::task::make_id(&created_at),
            date,
            start,
            end,
            title,
            kind,
            task_id,
            notes,
            remind,
            is_done: false,
            created_at,
        }
    }
}
