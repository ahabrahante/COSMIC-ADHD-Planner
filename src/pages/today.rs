// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::Message;
use crate::fl;
use crate::model::task::Task;
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view<'a>(tasks: &'a [Task], today: &str) -> Element<'a, Message> {
    let space_m = cosmic::theme::spacing().space_m;
    let space_s = cosmic::theme::spacing().space_s;

    let mut col = widget::column::with_capacity(8)
        .spacing(space_m)
        .width(Length::Fill);

    col = col.push(widget::text::title1(fl!("today-title")));

    let mut today_tasks: Vec<&Task> = tasks
        .iter()
        .filter(|t| t.selected_for_date.as_deref() == Some(today))
        .collect();
    today_tasks.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    if today_tasks.is_empty() {
        col = col.push(widget::text::body(fl!("today-empty")));
    } else {
        for task in today_tasks.iter() {
            col = col.push(task_row(task));
        }
    }

    let planned = today_tasks
        .iter()
        .filter(|t| t.planned_start.is_some())
        .count();
    col = col.push(widget::text::caption(format!(
        "{}: {} · {}: {}",
        fl!("today-count"),
        today_tasks.len(),
        fl!("planned-count"),
        planned
    )));

    // Silence unused warning until Hito 3 wires full behavior.
    let _ = space_s;
    col.into()
}

fn task_row<'a>(task: &'a Task) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let mut row = widget::row::with_capacity(4)
        .spacing(space_s)
        .align_y(Alignment::Center);

    let status = if task.is_done {
        fl!("status-done")
    } else if task.planned_start.is_some() {
        fl!("status-planned")
    } else {
        fl!("status-pending")
    };

    row = row.push(widget::text::body(format!("[{status}] {}", task.title)).width(Length::Fill));

    if let (Some(start), Some(end)) = (&task.planned_start, &task.planned_end) {
        row = row.push(widget::text::caption(format!("{start}-{end}")));
    }

    if !task.is_done {
        row = row.push(
            widget::button::standard(fl!("mark-done"))
                .on_press(Message::ToggleDone(task.id.clone())),
        );
    }
    row = row.push(
        widget::button::standard(fl!("remove-from-today"))
            .on_press(Message::RemoveFromToday(task.id.clone())),
    );

    widget::container(row)
        .padding([8, 0, 8, 0])
        .width(Length::Fill)
        .into()
}
