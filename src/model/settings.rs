// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub reminder_minutes_before: u8,
    /// HH:MM 24h local time.
    pub planning_time: String,
    pub notifications_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            reminder_minutes_before: 10,
            planning_time: "09:00".to_string(),
            notifications_enabled: true,
        }
    }
}

impl Settings {
    pub fn normalized(mut self) -> Self {
        self.reminder_minutes_before = match self.reminder_minutes_before {
            15 => 15,
            _ => 10,
        };
        if !is_hhmm(&self.planning_time) {
            self.planning_time = "09:00".to_string();
        }
        self
    }
}

pub fn is_hhmm(value: &str) -> bool {
    let Some((h, m)) = value.split_once(':') else {
        return false;
    };
    if h.len() != 2 || m.len() != 2 {
        return false;
    }
    let (Ok(h), Ok(m)) = (h.parse::<u8>(), m.parse::<u8>()) else {
        return false;
    };
    h < 24 && m < 60
}
