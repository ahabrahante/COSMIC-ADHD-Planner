// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::Message;
use crate::fl;
use crate::model::settings::Settings;
use crate::model::task::Task;
use cosmic::iced::Length;
use cosmic::prelude::*;
use cosmic::widget;

pub fn view<'a>(_tasks: &'a [Task], settings: &'a Settings) -> Element<'a, Message> {
    let space_m = cosmic::theme::spacing().space_m;

    let mut col = widget::column::with_capacity(6)
        .spacing(space_m)
        .width(Length::Fill);

    col = col.push(widget::text::title1(fl!("planner-title")));
    col = col.push(widget::text::body(fl!("planner-placeholder")));

    col = col.push(widget::text::caption(format!(
        "{}: {} · {}: {} min",
        fl!("planning-time-label"),
        settings.planning_time,
        fl!("reminder-label"),
        settings.reminder_minutes_before
    )));

    col.into()
}
