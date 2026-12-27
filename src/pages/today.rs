// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::Message;
use crate::fl;
use crate::model::{block::PlannerBlock, task::Task};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view<'a>(
    tasks: &'a [Task],
    blocks: &'a [PlannerBlock],
    today: &str,
    planning_id: Option<&'a str>,
    planning_start: &'a str,
    planning_end: &'a str,
    editing_estimate_id: Option<&'a str>,
    editing_estimate: &'a str,
) -> Element<'a, Message> {
    let space_m = cosmic::theme::spacing().space_m;
    let mut col = widget::column::with_capacity(10).spacing(space_m).width(Length::Fill);
    col = col.push(widget::text::title1(fl!("today-title")));

    let mut today_tasks: Vec<&Task> = tasks.iter().filter(|t| t.selected_for_date.as_deref() == Some(today)).collect();
    today_tasks.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    if today_tasks.is_empty() {
        col = col.push(widget::text::body(fl!("today-empty")));
    } else {
        for task in today_tasks.iter() {
            let block = blocks.iter().find(|b| b.kind == crate::model::block::BlockKind::Task && b.task_id.as_deref() == Some(task.id.as_str()) && b.date == today);
            col = col.push(task_row(task, block, planning_id, planning_start, planning_end, editing_estimate_id, editing_estimate));
        }
    }

    let planned = today_tasks.iter().filter(|t| blocks.iter().any(|b| b.kind == crate::model::block::BlockKind::Task && b.task_id.as_deref() == Some(t.id.as_str()) && b.date == today)).count();
    col = col.push(widget::text::caption(format!("{}: {} · {}: {} · {}: {}",
        fl!("today-count"), today_tasks.len(), fl!("planned-count"), planned, fl!("unplanned-count"), today_tasks.len().saturating_sub(planned))));

    col.into()
}

fn task_row<'a>(
    task: &'a Task,
    block: Option<&'a PlannerBlock>,
    planning_id: Option<&'a str>,
    planning_start: &'a str,
    planning_end: &'a str,
    editing_estimate_id: Option<&'a str>,
    editing_estimate: &'a str,
) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let is_planning = planning_id == Some(task.id.as_str());
    let is_editing_est = editing_estimate_id == Some(task.id.as_str());

    let mut col = widget::column::with_capacity(3).spacing(4);
    let mut row = widget::row::with_capacity(8).spacing(space_s).align_y(Alignment::Center);

    let status = if task.is_done { fl!("status-done") } else if block.is_some() { fl!("status-planned") } else { fl!("status-pending") };
    row = row.push(widget::text::body(format!("[{status}] {}", task.title)).width(Length::Fill));

    if let Some(b) = block {
        row = row.push(widget::text::caption(format!("{}–{}", b.start, b.end)));
    } else if !task.is_done {
        row = row.push(widget::text::caption(fl!("not-scheduled")));
    }

    if is_planning {
        row = row.push(widget::text_input(fl!("time-start-placeholder"), planning_start).on_input(Message::PlanStartChanged).width(Length::Fixed(90.0)));
        row = row.push(widget::text_input(fl!("time-end-placeholder"), planning_end).on_input(Message::PlanEndChanged).on_submit(|_| Message::SavePlan).width(Length::Fixed(90.0)));
        row = row.push(widget::button::suggested(fl!("save")).on_press(Message::SavePlan));
        row = row.push(widget::button::standard(fl!("cancel")).on_press(Message::CancelPlan));
    } else if !task.is_done {
        row = row.push(widget::button::standard(fl!("schedule-in-agenda")).on_press(Message::StartPlan(task.id.clone())));
        if block.is_some() {
            row = row.push(widget::button::standard(fl!("clear-time")).on_press(Message::ClearPlan(task.id.clone())));
        }
        row = row.push(widget::button::standard(fl!("mark-done")).on_press(Message::ToggleDone(task.id.clone())));
        row = row.push(widget::button::standard(fl!("edit-estimate")).on_press(Message::StartEditEstimate(task.id.clone())));
        row = row.push(widget::button::standard(fl!("remove-from-today")).on_press(Message::RemoveFromToday(task.id.clone())));
    } else {
        row = row.push(widget::button::standard(fl!("remove-from-today")).on_press(Message::RemoveFromToday(task.id.clone())));
    }

    col = col.push(row);

    if let Some(notes) = task.notes.as_deref().filter(|n| !n.trim().is_empty()) {
        col = col.push(widget::text::caption(format!("{}: {}", fl!("notes-label"), notes)));
    }
    let est = task.estimated_minutes.map(|m| format!("{} min", m)).unwrap_or_else(|| fl!("no-estimate"));
    if is_editing_est {
        let mut erow = widget::row::with_capacity(3).spacing(space_s).align_y(Alignment::Center);
        erow = erow.push(widget::text::caption(fl!("estimate-minutes-label")));
        erow = erow.push(widget::text_input("30", editing_estimate).on_input(Message::EditEstimateChanged).on_submit(|_| Message::SaveEstimate).width(Length::Fixed(80.0)));
        erow = erow.push(widget::button::suggested(fl!("save")).on_press(Message::SaveEstimate));
        erow = erow.push(widget::button::standard(fl!("cancel")).on_press(Message::CancelEditEstimate));
        col = col.push(erow);
    } else {
        col = col.push(widget::text::caption(format!("{}: {}", fl!("estimate-label"), est)));
    }

    widget::container(col).padding([8, 0, 8, 0]).width(Length::Fill).into()
}
