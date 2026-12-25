// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::Message;
use crate::fl;
use crate::model::task::Task;
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view<'a>(tasks: &'a [Task], draft: &'a str) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;

    let mut col = widget::column::with_capacity(8)
        .spacing(space_m)
        .width(Length::Fill);

    col = col.push(widget::text::title1(fl!("integral-title")));

    let input_row = widget::row::with_capacity(2)
        .spacing(space_s)
        .push(
            widget::text_input(fl!("task-input-placeholder"), draft)
                .on_input(Message::DraftChanged)
                .on_submit(|_| Message::AddTask)
                .width(Length::Fill),
        )
        .push(widget::button::suggested(fl!("add-task")).on_press(Message::AddTask));
    col = col.push(input_row);

    let pending: Vec<&Task> = tasks.iter().filter(|t| !t.is_done).collect();
    let done_count = tasks.iter().filter(|t| t.is_done).count();

    if pending.is_empty() {
        col = col.push(widget::text::body(fl!("integral-empty")));
    } else {
        for task in pending {
            col = col.push(task_row(task));
        }
    }

    col = col.push(widget::text::caption(format!(
        "{}: {} · {}: {}",
        fl!("pending-count"),
        tasks.iter().filter(|t| !t.is_done).count(),
        fl!("done-count"),
        done_count
    )));

    col.into()
}

fn task_row<'a>(task: &'a Task) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let mut row = widget::row::with_capacity(4)
        .spacing(space_s)
        .align_y(Alignment::Center);

    row = row.push(widget::text::body(&task.title).width(Length::Fill));

    if task.selected_for_date.is_some() {
        row = row.push(widget::text::caption(fl!("selected-for-today")));
    }

    row = row.push(
        widget::button::standard(fl!("send-to-today"))
            .on_press(Message::SelectForToday(task.id.clone())),
    );
    row = row.push(
        widget::button::standard(fl!("mark-done"))
            .on_press(Message::ToggleDone(task.id.clone())),
    );

    widget::container(row)
        .padding([8, 0, 8, 0])
        .width(Length::Fill)
        .into()
}
