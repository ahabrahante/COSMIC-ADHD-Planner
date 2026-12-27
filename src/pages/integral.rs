// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::Message;
use crate::fl;
use crate::model::task::Task;
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view<'a>(
    tasks: &'a [Task],
    draft: &'a str,
    editing_id: Option<&'a str>,
    editing_title: &'a str,
    editing_notes: &'a str,
    delete_confirm_id: Option<&'a str>,
    show_done: bool,
) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let space_m = cosmic::theme::spacing().space_m;

    let mut col = widget::column::with_capacity(12)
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
    let done: Vec<&Task> = tasks.iter().filter(|t| t.is_done).collect();

    if pending.is_empty() {
        col = col.push(widget::text::body(fl!("integral-empty")));
    } else {
        for task in pending.iter() {
            col = col.push(task_row(task, editing_id, editing_title, editing_notes, delete_confirm_id));
        }
    }

    let toggle_label = if show_done { fl!("hide-done") } else { fl!("show-done") };
    col = col.push(widget::button::text(format!("{toggle_label} ({})", done.len())).on_press(Message::ToggleShowDone));

    if show_done {
        if done.is_empty() {
            col = col.push(widget::text::caption(fl!("no-done-tasks")));
        } else {
            for task in done.iter() {
                col = col.push(task_row(task, editing_id, editing_title, editing_notes, delete_confirm_id));
            }
        }
    }

    col = col.push(widget::text::caption(format!("{}: {} · {}: {}",
        fl!("pending-count"), tasks.iter().filter(|t| !t.is_done).count(),
        fl!("done-count"), tasks.iter().filter(|t| t.is_done).count())));

    col.into()
}

fn task_row<'a>(
    task: &'a Task,
    editing_id: Option<&'a str>,
    editing_title: &'a str,
    editing_notes: &'a str,
    delete_confirm_id: Option<&'a str>,
) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let is_editing = editing_id == Some(task.id.as_str());
    let is_confirming_delete = delete_confirm_id == Some(task.id.as_str());

    let mut col = widget::column::with_capacity(2).spacing(4);

    let mut row = widget::row::with_capacity(6).spacing(space_s).align_y(Alignment::Center);

    if is_editing {
        row = row.push(
            widget::text_input(fl!("edit-task-placeholder"), editing_title)
                .on_input(Message::EditChanged)
                .on_submit(|_| Message::SaveEdit)
                .width(Length::Fill),
        );
        row = row.push(widget::button::suggested(fl!("save")).on_press(Message::SaveEdit));
        row = row.push(widget::button::standard(fl!("cancel")).on_press(Message::CancelEdit));
        col = col.push(row);
        col = col.push(
            widget::text_input(fl!("notes-placeholder"), editing_notes)
                .on_input(Message::EditNotesChanged)
                .on_submit(|_| Message::SaveEdit)
                .width(Length::Fill),
        );
    } else {
        let title = if task.is_done { format!("✓ {}", task.title) } else { task.title.clone() };
        row = row.push(widget::text::body(title).width(Length::Fill));
        if task.selected_for_date.is_some() && !task.is_done {
            row = row.push(widget::text::caption(fl!("selected-for-today")));
        }
        if !task.is_done {
            row = row.push(widget::button::standard(fl!("send-to-today")).on_press(Message::SelectForToday(task.id.clone())));
        }
        row = row.push(widget::button::standard(if task.is_done { fl!("mark-undone") } else { fl!("mark-done") }).on_press(Message::ToggleDone(task.id.clone())));
        row = row.push(widget::button::standard(fl!("edit")).on_press(Message::StartEdit(task.id.clone())));
        if is_confirming_delete {
            row = row.push(widget::text::caption(fl!("confirm-delete")));
            row = row.push(widget::button::destructive(fl!("delete")).on_press(Message::ConfirmDelete(task.id.clone())));
            row = row.push(widget::button::standard(fl!("cancel")).on_press(Message::CancelDelete));
        } else {
            row = row.push(widget::button::standard(fl!("delete")).on_press(Message::RequestDelete(task.id.clone())));
        }
        col = col.push(row);
        if let Some(notes) = task.notes.as_deref().filter(|n| !n.trim().is_empty()) {
            col = col.push(widget::text::caption(format!("{}: {}", fl!("notes-label"), notes)));
        }
    }

    widget::container(col).padding([8, 0, 8, 0]).width(Length::Fill).into()
}
