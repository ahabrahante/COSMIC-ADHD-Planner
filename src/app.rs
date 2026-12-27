// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::Config;
use crate::fl;
use crate::model::block::{BlockKind, PlannerBlock};
use crate::model::storage::{self, DataFile};
use crate::model::task::Task as TodoTask;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{time, Alignment, Length, Subscription};
use cosmic::prelude::*;
use cosmic::widget::{self, about::About, icon, menu, nav_bar};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration as StdDuration;
use tokio::task::JoinHandle;
use chrono::TimeZone;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const APP_ICON: &[u8] = include_bytes!("../resources/icons/hicolor/scalable/apps/icon.svg");
const PLANNING_SECONDS: u32 = 600;

fn today_local_iso() -> String { chrono::Local::now().format("%Y-%m-%d").to_string() }
fn now_iso() -> String { chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string() }
fn now_hhmm() -> String { chrono::Local::now().format("%H:%M").to_string() }
fn today_iso() -> String { today_local_iso() }

fn parse_hhmm_to_minutes(hhmm: &str) -> Option<i32> {
    let (h, m) = hhmm.split_once(':')?;
    let h: i32 = h.parse().ok()?; let m: i32 = m.parse().ok()?;
    if !(0..=23).contains(&h) || !(0..=59).contains(&m) { return None; }
    Some(h * 60 + m)
}

fn add_minutes_hhmm(hhmm: &str, minutes: u32) -> Option<String> {
    let (h, m) = hhmm.split_once(':')?;
    let h: u32 = h.parse().ok()?; let m: u32 = m.parse().ok()?;
    if h > 23 || m > 59 { return None; }
    let total = (h * 60 + m + minutes) % (24 * 60);
    Some(format!("{:02}:{:02}", total / 60, total % 60))
}

fn seconds_until(today: &str, event_hhmm: &str, reminder_minutes: u8) -> Option<u64> {
    let (eh, em) = event_hhmm.split_once(':')?;
    let eh: u32 = eh.parse().ok()?; let em: u32 = em.parse().ok()?;
    let date = chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d").ok()?;
    let event_time = date.and_hms_opt(eh, em, 0)?;
    let event_local = chrono::Local.from_local_datetime(&event_time).single()?;
    let remind_at = event_local - chrono::Duration::minutes(reminder_minutes as i64);
    let delta = remind_at.timestamp() - chrono::Local::now().timestamp();
    if delta <= 0 { return None; }
    Some(delta as u64)
}

fn send_notification(summary: &str, body: &str) {
    let summary = summary.to_string();
    let body = body.to_string();
    let _ = std::thread::spawn(move || {
        let _ = notify_rust::Notification::new().summary(&summary).body(&body).appname("ADHD Planner").show();
    });
}

#[derive(Debug, Clone)]
pub struct BlockFormState {
    pub editing_block_id: Option<String>,
    pub kind: BlockKind,
    pub title: String,
    pub start: String,
    pub end: String,
    pub notes: String,
    pub remind: bool,
}

impl BlockFormState {
    pub fn new(kind: BlockKind, start: String) -> Self {
        let end = add_minutes_hhmm(&start, 30).unwrap_or_else(|| "09:30".to_string());
        let remind = kind.default_remind();
        Self { editing_block_id: None, kind, title: String::new(), start, end, notes: String::new(), remind }
    }
    pub fn from_block(block: &PlannerBlock) -> Self {
        Self {
            editing_block_id: Some(block.id.clone()),
            kind: block.kind.clone(),
            title: block.title.clone(),
            start: block.start.clone(),
            end: block.end.clone(),
            notes: block.notes.clone().unwrap_or_default(),
            remind: block.remind,
        }
    }
}

pub struct AppModel {
    core: cosmic::Core,
    context_page: ContextPage,
    about: About,
    nav: nav_bar::Model,
    key_binds: HashMap<menu::KeyBind, MenuAction>,
    _config: Config,
    data: DataFile,
    draft_title: String,
    status: String,
    editing_id: Option<String>,
    editing_title: String,
    editing_notes: String,
    delete_confirm_id: Option<String>,
    show_done: bool,
    // schedule task dialog (from Today/Planner)
    planning_task_id: Option<String>,
    planning_start: String,
    planning_end: String,
    // estimate edit in Today
    editing_estimate_id: Option<String>,
    editing_estimate: String,
    // block form (agenda non-task)
    block_form: Option<BlockFormState>,
    confirm_delete_block_id: Option<String>,
    // timer
    planning_timer_seconds_left: u32,
    planning_timer_running: bool,
    planning_timer_done: bool,
    planning_time_draft: String,
    reminder_handles: Vec<JoinHandle<()>>,
    pending_import: Option<DataFile>,
}

#[derive(Debug, Clone)]
pub enum Message {
    LaunchUrl(String),
    ToggleContextPage(ContextPage),
    UpdateConfig(Config),
    DraftChanged(String),
    AddTask,
    ToggleDone(String),
    SelectForToday(String),
    RemoveFromToday(String),
    StartEdit(String),
    EditChanged(String),
    EditNotesChanged(String),
    SaveEdit,
    CancelEdit,
    RequestDelete(String),
    ConfirmDelete(String),
    CancelDelete,
    ToggleShowDone,
    // schedule task into agenda
    StartPlan(String),
    PlanStartChanged(String),
    PlanEndChanged(String),
    SavePlan,
    CancelPlan,
    ClearPlan(String),
    // estimate
    StartEditEstimate(String),
    EditEstimateChanged(String),
    SaveEstimate,
    CancelEditEstimate,
    // agenda blocks
    NewBlock(BlockKind),
    EditBlock(String),
    BlockFormKindChanged(BlockKind),
    BlockFormTitleChanged(String),
    BlockFormStartChanged(String),
    BlockFormEndChanged(String),
    BlockFormNotesChanged(String),
    BlockFormToggleRemind,
    SaveBlockForm,
    CancelBlockForm,
    RequestDeleteBlock(String),
    ConfirmDeleteBlock(String),
    CancelDeleteBlock,
    ToggleBlockDone(String),
    // timer
    PlanningTimerStart,
    PlanningTimerPause,
    PlanningTimerResume,
    PlanningTimerReset,
    PlanningTimerFinish,
    PlanningTimerTick,
    PlanningTimeDraftChanged(String),
    SavePlanningTime,
    ToggleNotificationsEnabled,
    SetReminderMinutes(u8),
    ExportRequested,
    ExportFinished(Result<PathBuf, String>),
    ImportRequested,
    ImportFileSelected(Result<PathBuf, String>),
    ImportCancelled,
    ImportConfirmed,
}

impl menu::Action for MenuAction {
    type Message = Message;
    fn message(&self) -> Self::Message { match self { MenuAction::About => Message::ToggleContextPage(ContextPage::About) } }
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = crate::model::storage::APP_ID;

    fn core(&self) -> &cosmic::Core { &self.core }
    fn core_mut(&mut self) -> &mut cosmic::Core { &mut self.core }

    fn init(core: cosmic::Core, _flags: Self::Flags) -> (Self, cosmic::Task<cosmic::Action<Self::Message>>) {
        let mut nav = nav_bar::Model::default();
        nav.insert().text(fl!("nav-integral")).data::<Page>(Page::Integral).icon(icon::from_name("view-list-symbolic")).activate();
        nav.insert().text(fl!("nav-today")).data::<Page>(Page::Today).icon(icon::from_name("daytime-sunrise-symbolic"));
        nav.insert().text(fl!("nav-planner")).data::<Page>(Page::Planner).icon(icon::from_name("x-office-calendar-symbolic"));

        let about = About::default().name(fl!("app-title")).icon(widget::icon::from_svg_bytes(APP_ICON))
            .version(env!("CARGO_PKG_VERSION")).links([(fl!("repository"), REPOSITORY)]).license(env!("CARGO_PKG_LICENSE"));

        let mut app = AppModel {
            core, context_page: ContextPage::default(), about, nav, key_binds: HashMap::new(),
            _config: cosmic_config::Config::new(Self::APP_ID, Config::VERSION)
                .map(|context| match Config::get_entry(&context) { Ok(config) => config, Err((_errors, config)) => config })
                .unwrap_or_default(),
            data: storage::load(),
            draft_title: String::new(), status: String::new(),
            editing_id: None, editing_title: String::new(), editing_notes: String::new(),
            delete_confirm_id: None, show_done: false,
            planning_task_id: None, planning_start: String::new(), planning_end: String::new(),
            editing_estimate_id: None, editing_estimate: String::new(),
            block_form: None, confirm_delete_block_id: None,
            planning_timer_seconds_left: PLANNING_SECONDS, planning_timer_running: false, planning_timer_done: false,
            planning_time_draft: String::new(), reminder_handles: Vec::new(), pending_import: None,
        };
        app.planning_time_draft = app.data.settings.planning_time.clone();
        app.reschedule_reminders();
        let command = app.update_title();
        (app, command)
    }

    fn header_start(&self) -> Vec<Element<'_, Self::Message>> {
        let menu_bar = menu::bar(vec![menu::Tree::with_children(
            menu::root(fl!("view")).apply(Element::from),
            menu::items(&self.key_binds, vec![menu::Item::Button(fl!("about"), None, MenuAction::About)]),
        )]);
        vec![menu_bar.into()]
    }

    fn nav_model(&self) -> Option<&nav_bar::Model> { Some(&self.nav) }

    fn context_drawer(&self) -> cosmic::app::ContextDrawer<'_, Self::Message> {
        match self.context_page {
            ContextPage::About => cosmic::app::context_drawer::about(&self.about, |url| Message::LaunchUrl(url.to_string()), Message::ToggleContextPage(ContextPage::About)),
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let page = self.nav.active_data::<Page>().copied().unwrap_or(Page::Integral);
        let content: Element<_> = match page {
            Page::Integral => crate::pages::integral::view(&self.data.tasks, &self.draft_title, self.editing_id.as_deref(), &self.editing_title, &self.editing_notes, self.delete_confirm_id.as_deref(), self.show_done),
            Page::Today => crate::pages::today::view(&self.data.tasks, &self.data.blocks, today_iso().as_str(), self.planning_task_id.as_deref(), &self.planning_start, &self.planning_end, self.editing_estimate_id.as_deref(), &self.editing_estimate),
            Page::Planner => crate::pages::planner::view(&self.data.tasks, &self.data.blocks, &self.data.settings, today_iso().as_str(), self.planning_timer_seconds_left, self.planning_timer_running, self.planning_timer_done, &self.status, &self.planning_time_draft, self.block_form.as_ref(), self.confirm_delete_block_id.as_deref()),
        };
        let mut col = widget::column::with_capacity(4).spacing(cosmic::theme::spacing().space_s);
        col = col.push(content);
        if self.pending_import.is_some() {
            let mut row = widget::row::with_capacity(3).spacing(cosmic::theme::spacing().space_s).align_y(Alignment::Center);
            row = row.push(widget::text::body(fl!("import-confirm-needed")));
            row = row.push(widget::button::destructive(fl!("import-confirm")).on_press(Message::ImportConfirmed));
            row = row.push(widget::button::standard(fl!("cancel")).on_press(Message::ImportCancelled));
            col = col.push(row);
        }
        if !self.status.is_empty() && !matches!(page, Page::Planner) {
            col = col.push(widget::text::caption(self.status.as_str()));
        }
        widget::container(col).width(Length::Fill).height(Length::Fill).padding(16)
            .apply(widget::container).width(Length::Fill).align_x(Horizontal::Center).align_y(Vertical::Center).into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let mut subs = vec![self.core().watch_config::<Config>(Self::APP_ID).map(|update| Message::UpdateConfig(update.config))];
        if self.planning_timer_running {
            subs.push(time::every(StdDuration::from_secs(1)).map(|_| Message::PlanningTimerTick));
        }
        Subscription::batch(subs)
    }
    fn update(&mut self, message: Self::Message) -> cosmic::Task<cosmic::Action<Self::Message>> {
        match message {
            Message::DraftChanged(v) => self.draft_title = v,
            Message::AddTask => {
                let title = self.draft_title.trim().to_string();
                if !title.is_empty() { self.data.tasks.push(TodoTask::new(title, now_iso())); self.draft_title.clear(); self.persist(); }
            }
            Message::ToggleDone(id) => {
                if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) {
                    task.is_done = !task.is_done;
                    task.completed_at = if task.is_done { Some(now_iso()) } else { None };
                    let done = task.is_done;
                    let tid = task.id.clone();
                    // sync task blocks
                    for b in self.data.blocks.iter_mut().filter(|b| b.kind == BlockKind::Task && b.task_id.as_deref() == Some(tid.as_str())) {
                        b.is_done = done;
                    }
                }
                self.persist();
            }
            Message::SelectForToday(id) => {
                if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) { task.selected_for_date = Some(today_iso()); self.persist(); }
            }
            Message::RemoveFromToday(id) => {
                let today = today_iso();
                if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) { task.selected_for_date = None; }
                // remove task block for today (task leaves Today)
                self.data.blocks.retain(|b| !(b.kind == BlockKind::Task && b.task_id.as_deref() == Some(id.as_str()) && b.date == today));
                if self.planning_task_id.as_deref() == Some(id.as_str()) { self.planning_task_id = None; }
                self.persist();
            }
            Message::StartEdit(id) => {
                if let Some(task) = self.data.tasks.iter().find(|t| t.id == id) {
                    self.editing_title = task.title.clone();
                    self.editing_notes = task.notes.clone().unwrap_or_default();
                    self.editing_id = Some(id);
                    self.delete_confirm_id = None;
                }
            }
            Message::EditChanged(v) => self.editing_title = v,
            Message::EditNotesChanged(v) => self.editing_notes = v,
            Message::SaveEdit => {
                if let Some(editing_id) = self.editing_id.clone() {
                    let title = self.editing_title.trim().to_string();
                    if !title.is_empty() {
                        let notes = self.editing_notes.trim().to_string();
                        let notes_opt = if notes.is_empty() { None } else { Some(notes.clone()) };
                        if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == editing_id) {
                            task.title = title.clone();
                            task.notes = notes_opt.clone();
                        }
                        // sync task blocks
                        for b in self.data.blocks.iter_mut().filter(|b| b.kind == BlockKind::Task && b.task_id.as_deref() == Some(editing_id.as_str())) {
                            b.title = title.clone();
                            b.notes = notes_opt.clone();
                        }
                        self.editing_id = None; self.editing_title.clear(); self.editing_notes.clear();
                        self.persist();
                    }
                }
            }
            Message::CancelEdit => { self.editing_id = None; self.editing_title.clear(); self.editing_notes.clear(); }
            Message::RequestDelete(id) => { self.delete_confirm_id = Some(id); self.editing_id = None; self.editing_title.clear(); self.editing_notes.clear(); }
            Message::ConfirmDelete(id) => {
                self.data.tasks.retain(|t| t.id != id);
                self.data.blocks.retain(|b| !(b.kind == BlockKind::Task && b.task_id.as_deref() == Some(id.as_str())));
                if self.delete_confirm_id.as_deref() == Some(id.as_str()) { self.delete_confirm_id = None; }
                if self.editing_id.as_deref() == Some(id.as_str()) { self.editing_id = None; self.editing_title.clear(); self.editing_notes.clear(); }
                self.persist();
            }
            Message::CancelDelete => { self.delete_confirm_id = None; }
            Message::ToggleShowDone => { self.show_done = !self.show_done; }

            // Schedule task into agenda
            Message::StartPlan(id) => {
                let today = today_iso();
                if let Some(task) = self.data.tasks.iter().find(|t| t.id == id) {
                    if let Some(existing) = self.data.blocks.iter().find(|b| b.kind == BlockKind::Task && b.task_id.as_deref() == Some(id.as_str()) && b.date == today) {
                        self.planning_start = existing.start.clone();
                        self.planning_end = existing.end.clone();
                    } else {
                        let duration = task.estimated_minutes.unwrap_or(30);
                        let start = self.suggest_start(&today);
                        let end = add_minutes_hhmm(&start, duration).unwrap_or_else(|| add_minutes_hhmm(&start, 30).unwrap_or(start.clone()));
                        self.planning_start = start;
                        self.planning_end = end;
                    }
                    self.planning_task_id = Some(id);
                    self.status.clear();
                }
            }
            Message::PlanStartChanged(v) => self.planning_start = v,
            Message::PlanEndChanged(v) => self.planning_end = v,
            Message::SavePlan => {
                if let Some(task_id) = self.planning_task_id.clone() {
                    let start = self.planning_start.trim().to_string();
                    let end = self.planning_end.trim().to_string();
                    let (Some(sm), Some(em)) = (parse_hhmm_to_minutes(&start), parse_hhmm_to_minutes(&end)) else {
                        self.status = fl!("invalid-time");
                        return cosmic::Task::none();
                    };
                    if em <= sm { self.status = fl!("end-before-start"); return cosmic::Task::none(); }
                    let today = today_iso();
                    let overlap = self.data.blocks.iter().any(|b| b.date == today && !(b.kind == BlockKind::Task && b.task_id.as_deref() == Some(task_id.as_str())) && {
                        let (bs, be) = (parse_hhmm_to_minutes(&b.start).unwrap_or(0), parse_hhmm_to_minutes(&b.end).unwrap_or(0));
                        sm < be && em > bs
                    });
                    if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == task_id) {
                        task.selected_for_date = Some(today.clone());
                        let title = task.title.clone();
                        let notes = task.notes.clone();
                        let is_done = task.is_done;
                        if let Some(block) = self.data.blocks.iter_mut().find(|b| b.kind == BlockKind::Task && b.task_id.as_deref() == Some(task_id.as_str()) && b.date == today) {
                            block.start = start; block.end = end; block.title = title; block.notes = notes; block.is_done = is_done;
                        } else {
                            let mut block = PlannerBlock::new(today.clone(), start, end, title, BlockKind::Task, Some(task_id.clone()), notes, now_iso());
                            block.is_done = is_done;
                            block.remind = true;
                            self.data.blocks.push(block);
                        }
                        self.persist();
                    }
                    self.planning_task_id = None; self.planning_start.clear(); self.planning_end.clear();
                    self.status = if overlap { fl!("overlap-warning") } else { String::new() };
                }
            }
            Message::CancelPlan => { self.planning_task_id = None; self.planning_start.clear(); self.planning_end.clear(); }
            Message::ClearPlan(task_id) => {
                let today = today_iso();
                self.data.blocks.retain(|b| !(b.kind == BlockKind::Task && b.task_id.as_deref() == Some(task_id.as_str()) && b.date == today));
                if self.planning_task_id.as_deref() == Some(task_id.as_str()) { self.planning_task_id = None; }
                self.persist();
            }

            // Estimate
            Message::StartEditEstimate(id) => {
                if let Some(task) = self.data.tasks.iter().find(|t| t.id == id) {
                    self.editing_estimate = task.estimated_minutes.map(|m| m.to_string()).unwrap_or_default();
                    self.editing_estimate_id = Some(id);
                }
            }
            Message::EditEstimateChanged(v) => self.editing_estimate = v,
            Message::SaveEstimate => {
                if let Some(id) = self.editing_estimate_id.clone() {
                    let val = self.editing_estimate.trim();
                    let mins = if val.is_empty() { None } else { val.parse::<u32>().ok().filter(|m| *m > 0 && *m <= 24*60) };
                    if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) { task.estimated_minutes = mins; }
                    self.editing_estimate_id = None; self.editing_estimate.clear();
                    self.persist();
                }
            }
            Message::CancelEditEstimate => { self.editing_estimate_id = None; self.editing_estimate.clear(); }

            // Block form (non-task agenda)
            Message::NewBlock(kind) => { self.block_form = Some(BlockFormState::new(kind, now_hhmm())); self.confirm_delete_block_id = None; }
            Message::EditBlock(id) => {
                if let Some(block) = self.data.blocks.iter().find(|b| b.id == id) { self.block_form = Some(BlockFormState::from_block(block)); }
            }
            Message::BlockFormKindChanged(kind) => { if let Some(f) = self.block_form.as_mut() { f.remind = kind.default_remind(); f.kind = kind; } }
            Message::BlockFormTitleChanged(v) => { if let Some(f) = self.block_form.as_mut() { f.title = v; } }
            Message::BlockFormStartChanged(v) => { if let Some(f) = self.block_form.as_mut() { f.start = v; } }
            Message::BlockFormEndChanged(v) => { if let Some(f) = self.block_form.as_mut() { f.end = v; } }
            Message::BlockFormNotesChanged(v) => { if let Some(f) = self.block_form.as_mut() { f.notes = v; } }
            Message::BlockFormToggleRemind => { if let Some(f) = self.block_form.as_mut() { f.remind = !f.remind; } }
            Message::SaveBlockForm => {
                if let Some(form) = self.block_form.clone() {
                    let title = form.title.trim().to_string();
                    let start = form.start.trim().to_string();
                    let end = form.end.trim().to_string();
                    if title.is_empty() { self.status = fl!("title-required"); return cosmic::Task::none(); }
                    let (Some(sm), Some(em)) = (parse_hhmm_to_minutes(&start), parse_hhmm_to_minutes(&end)) else { self.status = fl!("invalid-time"); return cosmic::Task::none(); };
                    if em <= sm { self.status = fl!("end-before-start"); return cosmic::Task::none(); }
                    let today = today_iso();
                    let notes = { let n = form.notes.trim().to_string(); if n.is_empty() { None } else { Some(n) } };
                    let overlap = self.data.blocks.iter().any(|b| b.date == today && Some(b.id.as_str()) != form.editing_block_id.as_deref() && {
                        let (bs, be) = (parse_hhmm_to_minutes(&b.start).unwrap_or(0), parse_hhmm_to_minutes(&b.end).unwrap_or(0));
                        sm < be && em > bs
                    });
                    if let Some(edit_id) = form.editing_block_id {
                        if let Some(block) = self.data.blocks.iter_mut().find(|b| b.id == edit_id) {
                            block.kind = form.kind; block.title = title; block.start = start; block.end = end; block.notes = notes; block.remind = form.remind;
                        }
                    } else {
                        let mut block = PlannerBlock::new(today, start, end, title, form.kind, None, notes, now_iso());
                        block.remind = form.remind;
                        self.data.blocks.push(block);
                    }
                    self.block_form = None;
                    self.persist();
                    self.status = if overlap { fl!("overlap-warning") } else { String::new() };
                }
            }
            Message::CancelBlockForm => { self.block_form = None; }
            Message::RequestDeleteBlock(id) => { self.confirm_delete_block_id = Some(id); }
            Message::ConfirmDeleteBlock(id) => {
                self.data.blocks.retain(|b| b.id != id);
                self.confirm_delete_block_id = None;
                self.persist();
            }
            Message::CancelDeleteBlock => { self.confirm_delete_block_id = None; }
            Message::ToggleBlockDone(id) => {
                if let Some(block) = self.data.blocks.iter_mut().find(|b| b.id == id) {
                    block.is_done = !block.is_done;
                }
                self.persist();
            }

            // Timer
            Message::PlanningTimerStart => { self.planning_timer_seconds_left = PLANNING_SECONDS; self.planning_timer_running = true; self.planning_timer_done = false; self.status.clear(); }
            Message::PlanningTimerPause => { self.planning_timer_running = false; }
            Message::PlanningTimerResume => { if self.planning_timer_seconds_left > 0 { self.planning_timer_running = true; self.planning_timer_done = false; } }
            Message::PlanningTimerReset => { self.planning_timer_seconds_left = PLANNING_SECONDS; self.planning_timer_running = false; self.planning_timer_done = false; }
            Message::PlanningTimerFinish => { self.planning_timer_running = false; self.planning_timer_done = true; self.planning_timer_seconds_left = 0; self.status = fl!("planning-timer-finished"); }
            Message::PlanningTimerTick => {
                if self.planning_timer_running && self.planning_timer_seconds_left > 0 {
                    self.planning_timer_seconds_left -= 1;
                    if self.planning_timer_seconds_left == 0 { self.planning_timer_running = false; self.planning_timer_done = true; self.status = fl!("planning-timer-finished"); }
                }
            }
            Message::PlanningTimeDraftChanged(v) => self.planning_time_draft = v,
            Message::SavePlanningTime => {
                let value = self.planning_time_draft.trim().to_string();
                if crate::model::settings::is_hhmm(&value) {
                    self.data.settings.planning_time = value.clone(); self.planning_time_draft = value; self.persist(); self.status = fl!("planning-time-saved");
                } else { self.status = fl!("invalid-time"); }
            }
            Message::ToggleNotificationsEnabled => { self.data.settings.notifications_enabled = !self.data.settings.notifications_enabled; self.persist(); }
            Message::SetReminderMinutes(minutes) => { self.data.settings.reminder_minutes_before = if minutes == 15 { 15 } else { 10 }; self.persist(); }

            // Export / Import
            Message::ExportRequested => {
                let data = self.data.clone();
                return cosmic::task::future(async move {
                    let result = async {
                        let dialog = cosmic::dialog::file_chooser::save::Dialog::new()
                            .title(fl!("export-dialog-title"))
                            .file_name("adhd-planner-export.json".to_string())
                            .filter(cosmic::dialog::file_chooser::FileFilter::new("JSON").glob("*.json"));
                        match dialog.save_file().await {
                            Ok(response) => {
                                let Some(url) = response.url() else { return Err("cancelled".to_string()); };
                                let path = url.to_file_path().map_err(|_| "invalid-path".to_string())?;
                                storage::export_to(&path, &data)?;
                                Ok(path)
                            }
                            Err(cosmic::dialog::file_chooser::Error::Cancelled) => Err("cancelled".to_string()),
                            Err(e) => Err(format!("{e}")),
                        }
                    }.await;
                    cosmic::Action::App(Message::ExportFinished(result))
                });
            }
            Message::ExportFinished(result) => match result {
                Ok(path) => self.status = format!("{} {}", fl!("export-success"), path.display()),
                Err(err) if err == "cancelled" => self.status = fl!("export-cancelled"),
                Err(err) => { eprintln!("adhd-planner: export error: {err}"); self.status = fl!("export-error"); }
            },
            Message::ImportRequested => {
                return cosmic::task::future(async move {
                    let result = async {
                        let dialog = cosmic::dialog::file_chooser::open::Dialog::new()
                            .title(fl!("import-dialog-title"))
                            .filter(cosmic::dialog::file_chooser::FileFilter::new("JSON").glob("*.json"));
                        match dialog.open_file().await {
                            Ok(response) => {
                                let path = response.url().to_file_path().map_err(|_| "invalid-path".to_string())?;
                                Ok(path)
                            }
                            Err(cosmic::dialog::file_chooser::Error::Cancelled) => Err("cancelled".to_string()),
                            Err(e) => Err(format!("{e}")),
                        }
                    }.await;
                    cosmic::Action::App(Message::ImportFileSelected(result))
                });
            }
            Message::ImportFileSelected(result) => match result {
                Ok(path) => match storage::import_from(&path) {
                    Ok(data) => { self.pending_import = Some(data); self.status = fl!("import-confirm-needed"); }
                    Err(err) => { eprintln!("adhd-planner: import error: {err}"); self.status = fl!("import-error"); }
                },
                Err(err) if err == "cancelled" => self.status = fl!("import-cancelled"),
                Err(err) => { eprintln!("adhd-planner: import select error: {err}"); self.status = fl!("import-error"); }
            },
            Message::ImportCancelled => { self.pending_import = None; self.status = fl!("import-cancelled"); }
            Message::ImportConfirmed => {
                if let Some(data) = self.pending_import.take() {
                    self.data = data; self.persist(); self.planning_time_draft = self.data.settings.planning_time.clone(); self.status = fl!("import-success");
                }
            }

            Message::ToggleContextPage(context_page) => {
                if self.context_page == context_page { self.toggle_show_context(); } else { self.context_page = context_page; self.set_show_context(true); }
            }
            Message::UpdateConfig(config) => { self._config = config; }
            Message::LaunchUrl(url) => { let _ = open::that_detached(&url); }
        }
        cosmic::Task::none()
    }

    fn on_nav_select(&mut self, id: nav_bar::Id) -> cosmic::Task<cosmic::Action<Self::Message>> {
        self.nav.activate(id); self.update_title()
    }
}

impl AppModel {
    pub fn update_title(&mut self) -> cosmic::Task<cosmic::Action<Message>> {
        let mut window_title = fl!("app-title");
        if let Some(page) = self.nav.text(self.nav.active()) { window_title.push_str(" — "); window_title.push_str(page); }
        if let Some(id) = self.core.main_window_id() { self.set_window_title(window_title, id) } else { cosmic::Task::none() }
    }

    fn persist(&mut self) {
        match storage::save(&self.data) {
            Ok(()) => { /* keep status as-is for warnings */ }
            Err(err) => { eprintln!("adhd-planner: save error: {err}"); self.status = fl!("save-error"); }
        }
        self.reschedule_reminders();
    }

    fn clear_reminder_handles(&mut self) { for h in self.reminder_handles.drain(..) { h.abort(); } }

    fn reschedule_reminders(&mut self) {
        self.clear_reminder_handles();
        if !self.data.settings.notifications_enabled { return; }
        let today = today_iso();
        let reminder_minutes = self.data.settings.reminder_minutes_before;

        // Planning session reminder
        if let Some(secs) = seconds_until(&today, &self.data.settings.planning_time, reminder_minutes) {
            let summary = fl!("reminder-planning-title");
            let body = format!("{} ({} min)", fl!("planning-session-block"), reminder_minutes);
            let handle = tokio::spawn(async move { tokio::time::sleep(StdDuration::from_secs(secs)).await; send_notification(&summary, &body); });
            self.reminder_handles.push(handle);
        }

        // Block reminders (only today, remind=true, not done; task blocks also require task not done)
        for block in self.data.blocks.iter() {
            if block.date != today || !block.remind || block.is_done { continue; }
            if block.kind == BlockKind::Task {
                let task_done = block.task_id.as_ref().and_then(|tid| self.data.tasks.iter().find(|t| &t.id == tid)).map(|t| t.is_done).unwrap_or(false);
                if task_done { continue; }
            }
            let Some(secs) = seconds_until(&today, &block.start, reminder_minutes) else { continue; };
            let summary = fl!("reminder-task-title");
            let title = if block.kind == BlockKind::Task {
                block.task_id.as_ref().and_then(|tid| self.data.tasks.iter().find(|t| &t.id == tid)).map(|t| t.title.clone()).unwrap_or_else(|| block.title.clone())
            } else { block.title.clone() };
            let body = format!("{} min: {}", reminder_minutes, title);
            let handle = tokio::spawn(async move { tokio::time::sleep(StdDuration::from_secs(secs)).await; send_notification(&summary, &body); });
            self.reminder_handles.push(handle);
        }
    }

    fn suggest_start(&self, today: &str) -> String {
        let mut latest: Option<i32> = None;
        let mut consider = |s: &str, e: &str| {
            if let (Some(_), Some(em)) = (parse_hhmm_to_minutes(s), parse_hhmm_to_minutes(e)) {
                if latest.map(|l| em > l).unwrap_or(true) { latest = Some(em); }
            }
        };
        // planning session
        if let Some(end) = add_minutes_hhmm(&self.data.settings.planning_time, 10) { consider(&self.data.settings.planning_time, &end); }
        for b in self.data.blocks.iter().filter(|b| b.date == today) { consider(&b.start, &b.end); }
        if let Some(m) = latest {
            let h = (m / 60).min(23); let min = m % 60;
            return format!("{:02}:{:02}", h, min);
        }
        // fallback to now rounded to next 5 min or planning time
        let now = now_hhmm();
        if parse_hhmm_to_minutes(&now).is_some() { return now; }
        self.data.settings.planning_time.clone()
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Page { Integral, Today, Planner }

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum ContextPage { #[default] About }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction { About }
