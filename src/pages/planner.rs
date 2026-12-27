// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::Message;
use crate::fl;
use crate::model::settings::Settings;
use crate::model::task::Task;
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view<'a>(
    tasks: &'a [Task],
    settings: &'a Settings,
    today: &str,
    timer_seconds_left: u32,
    timer_running: bool,
    timer_done: bool,
    status: &'a str,
    planning_time_draft: &'a str,
) -> Element<'a, Message> {
    let space_m = cosmic::theme::spacing().space_m;
    let space_s = cosmic::theme::spacing().space_s;

    let mut col = widget::column::with_capacity(14)
        .spacing(space_m)
        .width(Length::Fill);

    col = col.push(widget::text::title1(fl!("planner-title")));

    // Planning session (10 minutes)
    col = col.push(widget::text::title3(fl!("planning-session-title")));
    col = col.push(widget::text::body(format!(
        "{} {} · {} {}",
        fl!("planning-time-label"),
        settings.planning_time,
        fl!("session-length-label"),
        "10:00"
    )));

    let time_row = widget::row::with_capacity(3)
        .spacing(space_s)
        .align_y(Alignment::Center)
        .push(widget::text::body(fl!("set-planning-time-label")))
        .push(
            widget::text_input("HH:MM", planning_time_draft)
                .on_input(Message::PlanningTimeDraftChanged)
                .on_submit(|_| Message::SavePlanningTime)
                .width(Length::Fixed(110.0)),
        )
        .push(widget::button::standard(fl!("save")).on_press(Message::SavePlanningTime));
    col = col.push(time_row);

    let mins = timer_seconds_left / 60;
    let secs = timer_seconds_left % 60;
    let timer_text = format!("{:02}:{:02}", mins, secs);
    let timer_state = if timer_done {
        fl!("timer-done")
    } else if timer_running {
        fl!("timer-running")
    } else {
        fl!("timer-paused")
    };
    col = col.push(widget::text::title2(format!("{}  ({})", timer_text, timer_state)));

    let mut controls = widget::row::with_capacity(5).spacing(space_s).align_y(Alignment::Center);
    if !timer_running && timer_seconds_left == 600 && !timer_done {
        controls = controls.push(widget::button::suggested(fl!("timer-start")).on_press(Message::PlanningTimerStart));
    } else if timer_running {
        controls = controls.push(widget::button::standard(fl!("timer-pause")).on_press(Message::PlanningTimerPause));
        controls = controls.push(widget::button::standard(fl!("timer-finish")).on_press(Message::PlanningTimerFinish));
    } else {
        if timer_seconds_left > 0 && !timer_done {
            controls = controls.push(widget::button::suggested(fl!("timer-resume")).on_press(Message::PlanningTimerResume));
        }
        if timer_seconds_left != 600 {
            controls = controls.push(widget::button::standard(fl!("timer-reset")).on_press(Message::PlanningTimerReset));
        }
        if !timer_done && timer_seconds_left > 0 && timer_seconds_left != 600 {
            controls = controls.push(widget::button::standard(fl!("timer-finish")).on_press(Message::PlanningTimerFinish));
        }
    }
    col = col.push(controls);

    if !status.is_empty() {
        col = col.push(widget::text::caption(status));
    }

    col = col.push(widget::divider::horizontal::default());
    col = col.push(widget::text::title3(fl!("planned-blocks-title")));

    // Show planning session as a block in the day (10 minutes).
    let planning_end = add_minutes_hhmm(&settings.planning_time, 10).unwrap_or_else(|| settings.planning_time.clone());
    col = col.push(
        widget::container(
            widget::row::with_capacity(2)
                .spacing(space_s)
                .align_y(Alignment::Center)
                .push(widget::text::body(format!("{}–{}", settings.planning_time, planning_end)))
                .push(widget::text::body(fl!("planning-session-block")).width(Length::Fill)),
        )
        .padding([8, 0, 8, 0])
        .width(Length::Fill),
    );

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

    let notif_label = if settings.notifications_enabled { fl!("notifications-on") } else { fl!("notifications-off") };
    let mut notif_row = widget::row::with_capacity(4).spacing(space_s).align_y(Alignment::Center);
    notif_row = notif_row.push(widget::text::body(format!("{}:", fl!("notifications-label"))));
    notif_row = notif_row.push(widget::button::standard(notif_label).on_press(Message::ToggleNotificationsEnabled));
    notif_row = notif_row.push(widget::button::standard("10 min").on_press(Message::SetReminderMinutes(10)));
    notif_row = notif_row.push(widget::button::standard("15 min").on_press(Message::SetReminderMinutes(15)));
    col = col.push(notif_row);

    let mut data_row = widget::row::with_capacity(3).spacing(space_s).align_y(Alignment::Center);
    data_row = data_row.push(widget::text::body(format!("{}:", fl!("data-label"))));
    data_row = data_row.push(widget::button::standard(fl!("export-data")).on_press(Message::ExportRequested));
    data_row = data_row.push(widget::button::standard(fl!("import-data")).on_press(Message::ImportRequested));
    col = col.push(data_row);

    col = col.push(widget::text::caption(format!(
        "{}: {} min",
        fl!("reminder-label"),
        settings.reminder_minutes_before
    )));

    col.into()
}

fn add_minutes_hhmm(hhmm: &str, minutes: u32) -> Option<String> {
    let (h, m) = hhmm.split_once(':')?;
    let h: u32 = h.parse().ok()?;
    let m: u32 = m.parse().ok()?;
    if h > 23 || m > 59 { return None; }
    let total = (h * 60 + m + minutes) % (24 * 60);
    Some(format!("{:02}:{:02}", total / 60, total % 60))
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
