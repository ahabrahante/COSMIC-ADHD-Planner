// SPDX-License-Identifier: GPL-3.0-or-later

use crate::app::{Message, BlockFormState};
use crate::fl;
use crate::model::{block::{BlockKind, PlannerBlock}, settings::Settings, task::Task};
use cosmic::iced::{Alignment, Length};
use cosmic::prelude::*;
use cosmic::widget;

pub fn view<'a>(
    tasks: &'a [Task],
    blocks: &'a [PlannerBlock],
    settings: &'a Settings,
    today: &str,
    timer_seconds_left: u32,
    timer_running: bool,
    timer_done: bool,
    status: &'a str,
    planning_time_draft: &'a str,
    block_form: Option<&'a BlockFormState>,
    confirm_delete_block_id: Option<&'a str>,
) -> Element<'a, Message> {
    let now_hhmm = chrono::Local::now().format("%H:%M").to_string();
    let now_hhmm = now_hhmm.as_str();
    let space_m = cosmic::theme::spacing().space_m;
    let space_s = cosmic::theme::spacing().space_s;

    let mut col = widget::column::with_capacity(20).spacing(space_m).width(Length::Fill);
    col = col.push(widget::text::title1(fl!("planner-title")));

    // Planning session
    col = col.push(widget::text::title3(fl!("planning-session-title")));
    col = col.push(widget::text::body(format!("{} {} · {} 10:00", fl!("planning-time-label"), settings.planning_time, fl!("session-length-label"))));

    let time_row = widget::row::with_capacity(3).spacing(space_s).align_y(Alignment::Center)
        .push(widget::text::body(fl!("set-planning-time-label")))
        .push(widget::text_input("HH:MM", planning_time_draft).on_input(Message::PlanningTimeDraftChanged).on_submit(|_| Message::SavePlanningTime).width(Length::Fixed(110.0)))
        .push(widget::button::standard(fl!("save")).on_press(Message::SavePlanningTime));
    col = col.push(time_row);

    let mins = timer_seconds_left / 60;
    let secs = timer_seconds_left % 60;
    let timer_state = if timer_done { fl!("timer-done") } else if timer_running { fl!("timer-running") } else { fl!("timer-paused") };
    col = col.push(widget::text::title2(format!("{:02}:{:02}  ({})", mins, secs, timer_state)));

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
    col = col.push(widget::text::title3(fl!("agenda-title")));

    // New block buttons
    let mut new_row = widget::row::with_capacity(7).spacing(space_s).align_y(Alignment::Center);
    new_row = new_row.push(widget::text::body(format!("{}:", fl!("new-block-label"))));
    for kind in BlockKind::all_non_task() {
        let label = match kind {
            BlockKind::Appointment => fl!("kind-appointment"),
            BlockKind::Work => fl!("kind-work"),
            BlockKind::Meal => fl!("kind-meal"),
            BlockKind::Selfcare => fl!("kind-selfcare"),
            BlockKind::Recreation => fl!("kind-recreation"),
            BlockKind::Other => fl!("kind-other"),
            BlockKind::Task => fl!("kind-task"),
        };
        new_row = new_row.push(widget::button::standard(label).on_press(Message::NewBlock(kind.clone())));
    }
    col = col.push(new_row);

    // Block form
    if let Some(form) = block_form {
        col = col.push(block_form_view(form));
    }

    // Build agenda items: planning session block + day blocks
    let mut day_blocks: Vec<&PlannerBlock> = blocks.iter().filter(|b| b.date == today).collect();
    day_blocks.sort_by(|a, b| a.start.cmp(&b.start).then(a.end.cmp(&b.end)));

    // Inject planning session as a virtual display row (not stored as PlannerBlock)
    let planning_end = add_minutes_hhmm(&settings.planning_time, 10).unwrap_or_else(|| settings.planning_time.clone());
    let mut display: Vec<AgendaRow> = Vec::new();
    display.push(AgendaRow::PlanningSession { start: settings.planning_time.clone(), end: planning_end });
    for b in &day_blocks {
        display.push(AgendaRow::Block(*b));
    }
    display.sort_by(|a, b| a.start().cmp(b.start()).then(a.end().cmp(b.end())));

    // Determine current/next
    let current_idx = display.iter().position(|r| r.start() <= now_hhmm && now_hhmm < r.end());
    let next_idx = if current_idx.is_some() { None } else { display.iter().position(|r| r.start() > now_hhmm) };

    if display.is_empty() {
        col = col.push(widget::text::body(fl!("planner-empty")));
    } else {
        let mut prev_end: Option<String> = None;
        for (i, row_item) in display.iter().enumerate() {
            let start = row_item.start().to_string();
            let end = row_item.end().to_string();
            if let Some(pe) = prev_end.as_ref() {
                if start > *pe {
                    if let Some(gap) = minutes_between(pe, &start) {
                        if gap >= 15 {
                            col = col.push(gap_row(pe, &start));
                        }
                    }
                }
            }
            let marker = if Some(i) == current_idx { Some(fl!("current-marker")) } else if Some(i) == next_idx { Some(fl!("next-marker")) } else { None };
            match row_item {
                AgendaRow::PlanningSession { start, end } => {
                    col = col.push(planning_session_row(start, end, marker));
                }
                AgendaRow::Block(b) => {
                    col = col.push(block_row(b, tasks, marker, confirm_delete_block_id));
                }
            }
            if prev_end.as_ref().map(|pe| end.as_str() > pe.as_str()).unwrap_or(true) {
                prev_end = Some(end);
            }
        }
    }

    // Unscheduled today tasks
    let mut unscheduled: Vec<&Task> = tasks.iter()
        .filter(|t| t.selected_for_date.as_deref() == Some(today))
        .filter(|t| !blocks.iter().any(|b| b.kind == BlockKind::Task && b.task_id.as_deref() == Some(t.id.as_str()) && b.date == today))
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
                row = row.push(widget::button::standard(fl!("schedule-in-agenda")).on_press(Message::StartPlan(task.id.clone())));
            }
            col = col.push(row);
        }
    }

    // Notifications settings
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

    col = col.push(widget::text::caption(format!("{}: {} min", fl!("reminder-label"), settings.reminder_minutes_before)));
    col.into()
}

enum AgendaRow<'a> {
    PlanningSession { start: String, end: String },
    Block(&'a PlannerBlock),
}
impl<'a> AgendaRow<'a> {
    fn start(&self) -> &str { match self { AgendaRow::PlanningSession { start, .. } => start, AgendaRow::Block(b) => &b.start } }
    fn end(&self) -> &str { match self { AgendaRow::PlanningSession { end, .. } => end, AgendaRow::Block(b) => &b.end } }
}

fn block_form_view<'a>(form: &'a BlockFormState) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let mut col = widget::column::with_capacity(6).spacing(space_s).padding(8);
    let title = if form.editing_block_id.is_some() { fl!("edit-block-title") } else { fl!("new-block-title") };
    col = col.push(widget::text::title4(title));

    let mut kind_row = widget::row::with_capacity(8).spacing(space_s).align_y(Alignment::Center);
    kind_row = kind_row.push(widget::text::body(format!("{}:", fl!("block-kind-label"))));
    for kind in BlockKind::all_non_task() {
        let text = match kind {
            BlockKind::Appointment => fl!("kind-appointment"),
            BlockKind::Work => fl!("kind-work"),
            BlockKind::Meal => fl!("kind-meal"),
            BlockKind::Selfcare => fl!("kind-selfcare"),
            BlockKind::Recreation => fl!("kind-recreation"),
            BlockKind::Other => fl!("kind-other"),
            BlockKind::Task => fl!("kind-task"),
        };
        let label = if form.kind == *kind { format!("[{}]", text) } else { text };
        kind_row = kind_row.push(widget::button::standard(label).on_press(Message::BlockFormKindChanged(kind.clone())));
    }
    col = col.push(kind_row);

    col = col.push(widget::text_input(fl!("block-title-placeholder"), &form.title).on_input(Message::BlockFormTitleChanged).width(Length::Fill));
    let mut time_row = widget::row::with_capacity(4).spacing(space_s).align_y(Alignment::Center);
    time_row = time_row.push(widget::text_input(fl!("time-start-placeholder"), &form.start).on_input(Message::BlockFormStartChanged).width(Length::Fixed(100.0)));
    time_row = time_row.push(widget::text_input(fl!("time-end-placeholder"), &form.end).on_input(Message::BlockFormEndChanged).width(Length::Fixed(100.0)));
    let remind_label = if form.remind { fl!("remind-on") } else { fl!("remind-off") };
    time_row = time_row.push(widget::button::standard(remind_label).on_press(Message::BlockFormToggleRemind));
    col = col.push(time_row);
    col = col.push(widget::text_input(fl!("notes-placeholder"), &form.notes).on_input(Message::BlockFormNotesChanged).width(Length::Fill));

    let mut actions = widget::row::with_capacity(2).spacing(space_s);
    actions = actions.push(widget::button::suggested(fl!("save")).on_press(Message::SaveBlockForm));
    actions = actions.push(widget::button::standard(fl!("cancel")).on_press(Message::CancelBlockForm));
    col = col.push(actions);
    widget::container(col).width(Length::Fill).into()
}

fn planning_session_row<'a>(start: &str, end: &str, marker: Option<String>) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let mut row = widget::row::with_capacity(4).spacing(space_s).align_y(Alignment::Center);
    row = row.push(widget::text::body(format!("{start}–{end}")));
    row = row.push(widget::text::body(fl!("planning-session-block")).width(Length::Fill));
    if let Some(m) = marker { row = row.push(widget::text::caption(m)); }
    widget::container(row).padding([8, 0, 8, 0]).width(Length::Fill).into()
}

fn block_row<'a>(block: &'a PlannerBlock, tasks: &'a [Task], marker: Option<String>, confirm_delete_block_id: Option<&'a str>) -> Element<'a, Message> {
    let space_s = cosmic::theme::spacing().space_s;
    let mut row = widget::row::with_capacity(8).spacing(space_s).align_y(Alignment::Center);
    row = row.push(widget::text::body(format!("{}–{}", block.start, block.end)));
    let mut title = block.title.clone();
    if block.kind == BlockKind::Task {
        if let Some(task) = tasks.iter().find(|t| Some(t.id.as_str()) == block.task_id.as_deref()) {
            title = task.title.clone();
            if task.is_done { title = format!("✓ {title}"); }
        }
    } else if block.is_done {
        title = format!("✓ {title}");
    }
    row = row.push(widget::text::body(title).width(Length::Fill));
    row = row.push(widget::text::caption(match block.kind {
        BlockKind::Task => fl!("kind-task"),
        BlockKind::Appointment => fl!("kind-appointment"),
        BlockKind::Work => fl!("kind-work"),
        BlockKind::Meal => fl!("kind-meal"),
        BlockKind::Selfcare => fl!("kind-selfcare"),
        BlockKind::Recreation => fl!("kind-recreation"),
        BlockKind::Other => fl!("kind-other"),
    }));
    if let Some(m) = marker { row = row.push(widget::text::caption(m)); }

    if block.kind == BlockKind::Task {
        if let Some(task_id) = block.task_id.clone() {
            let task_done = tasks.iter().find(|t| t.id == task_id).map(|t| t.is_done).unwrap_or(false);
            if !task_done {
                row = row.push(widget::button::standard(fl!("mark-done")).on_press(Message::ToggleDone(task_id.clone())));
            }
            row = row.push(widget::button::standard(fl!("schedule-in-agenda")).on_press(Message::StartPlan(task_id.clone())));
            if confirm_delete_block_id == Some(block.id.as_str()) {
                row = row.push(widget::text::caption(fl!("confirm-remove-task-block")));
                row = row.push(widget::button::destructive(fl!("remove-block")).on_press(Message::ConfirmDeleteBlock(block.id.clone())));
                row = row.push(widget::button::standard(fl!("cancel")).on_press(Message::CancelDeleteBlock));
            } else {
                row = row.push(widget::button::standard(fl!("remove-block")).on_press(Message::RequestDeleteBlock(block.id.clone())));
            }
        }
    } else {
        row = row.push(widget::button::standard(if block.is_done { fl!("mark-undone") } else { fl!("mark-done") }).on_press(Message::ToggleBlockDone(block.id.clone())));
        row = row.push(widget::button::standard(fl!("edit")).on_press(Message::EditBlock(block.id.clone())));
        if confirm_delete_block_id == Some(block.id.as_str()) {
            row = row.push(widget::text::caption(fl!("confirm-delete-block")));
            row = row.push(widget::button::destructive(fl!("delete")).on_press(Message::ConfirmDeleteBlock(block.id.clone())));
            row = row.push(widget::button::standard(fl!("cancel")).on_press(Message::CancelDeleteBlock));
        } else {
            row = row.push(widget::button::standard(fl!("delete")).on_press(Message::RequestDeleteBlock(block.id.clone())));
        }
    }
    widget::container(row).padding([8, 0, 8, 0]).width(Length::Fill).into()
}

fn gap_row<'a>(start: &str, end: &str) -> Element<'a, Message> {
    widget::container(widget::text::caption(format!("{} {start}–{end}", fl!("free-gap"))))
        .padding([4, 0, 4, 0]).width(Length::Fill).into()
}

fn add_minutes_hhmm(hhmm: &str, minutes: u32) -> Option<String> {
    let (h, m) = hhmm.split_once(':')?;
    let h: u32 = h.parse().ok()?; let m: u32 = m.parse().ok()?;
    if h > 23 || m > 59 { return None; }
    let total = (h * 60 + m + minutes) % (24 * 60);
    Some(format!("{:02}:{:02}", total / 60, total % 60))
}

fn minutes_between(start: &str, end: &str) -> Option<i32> {
    let (sh, sm) = start.split_once(':')?; let (eh, em) = end.split_once(':')?;
    let s: i32 = sh.parse::<i32>().ok()? * 60 + sm.parse::<i32>().ok()?;
    let e: i32 = eh.parse::<i32>().ok()? * 60 + em.parse::<i32>().ok()?;
    Some(e - s)
}
