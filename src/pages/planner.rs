// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::Message;
use crate::fl;
use crate::model::settings::Settings;
use crate::model::task::Task;
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view<'a>(tasks: &'a [Task], settings: &'a Settings, today: &str) -> Element<'a, Message> {
    let space_m = cosmic::theme::spacing().space_m;
    let space_s = cosmic::theme::spacing().space_s;

    let mut col = widget::column::with_capacity(10)
        .spacing(space_m)
        .width(Length::Fill);

    col = col.push(widget::text::title1(fl!("planner-title")));

    let mut planned: Vec<&Task> = tasks
        .iter()
        .filter(|t| t.selected_for_date.as_deref() == Some(today))
        .filter(|t| t.planned_start.is_some() && t.planned_end.is_some())
        .collect();
    planned.sort_by(|a, b| a.planned_start.cmp(&b.planned_start).then(a.planned_end.cmp(&b.planned_end)));

    if planned.is_empty() {
        col = col.push(widget::text::body(fl!("planner-empty")));
    } else {
        let mut prev_end: Option<&str> = None;
        for task in planned.iter() {
            let start = task.planned_start.as_deref().unwrap_or("");
            let end = task.planned_end.as_deref().unwrap_or("");
            let overlaps = prev_end.is_some_and(|pe| start < pe);
            col = col.push(planned_row(task, overlaps));
            if prev_end.map(|pe| end > pe).unwrap_or(true) {
                prev_end = Some(end);
            }
        }
    }

    let mut unscheduled: Vec<&Task> = tasks
        .iter()
        .filter(|t| t.selected_for_date.as_deref() == Some(today))
        .filter(|t| t.planned_start.is_none() || t.planned_end.is_none())
        .collect();
    unscheduled.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    col = col.push(widget::text::title3(fl!("unscheduled-title")));
    if unscheduled.is_empty() {
        col = col.push(widget::text::caption(fl!("all-scheduled")));
    } else {
        for task in unscheduled.iter() {
            let mut row = widget::row::with_capacity(3).spacing(space_s).align_y(Alignment::Center);
            row = row.push(widget::text::body(&task.title).width(Length::Fill));
            if !task.is_done {
                row = row.push(widget::button::standard(fl!("set-time")).on_press(Message::StartPlan(task.id.clone())));
            }
            col = col.push(row);
        }
    }

    col = col.push(widget::text::caption(format!(
        "{}: {} · {}: {} min",
        fl!("planning-time-label"),
        settings.planning_time,
        fl!("reminder-label"),
        settings.reminder_minutes_before
    )));

    col.into()
}

fn planned_row<'a>(task: &'a Task, overlaps: bool) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let start = task.planned_start.as_deref().unwrap_or("");
    let end = task.planned_end.as_deref().unwrap_or("");
    let mut row = widget::row::with_capacity(6).spacing(space_s).align_y(Alignment::Center);

    row = row.push(widget::text::body(format!("{start}–{end}")));
    let title = if task.is_done { format!("✓ {}", task.title) } else { task.title.clone() };
    row = row.push(widget::text::body(title).width(Length::Fill));
    if overlaps {
        row = row.push(widget::text::caption(fl!("overlap-badge")));
    }
    if !task.is_done {
        row = row.push(widget::button::standard(fl!("set-time")).on_press(Message::StartPlan(task.id.clone())));
        row = row.push(widget::button::standard(fl!("clear-time")).on_press(Message::ClearPlan(task.id.clone())));
        row = row.push(widget::button::standard(fl!("mark-done")).on_press(Message::ToggleDone(task.id.clone())));
    }

    widget::container(row).padding([8, 0, 8, 0]).width(Length::Fill).into()
}
