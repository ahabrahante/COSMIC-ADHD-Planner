// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::Config;
use crate::fl;
use crate::model::storage::{self, DataFile};
use crate::model::task::Task as TodoTask;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::{time, Alignment, Length, Subscription};
use cosmic::prelude::*;
use cosmic::widget::{self, about::About, icon, menu, nav_bar};
use chrono::TimeZone;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration as StdDuration;
use tokio::task::JoinHandle;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const APP_ICON: &[u8] = include_bytes!("../resources/icons/hicolor/scalable/apps/icon.svg");

/// Application model.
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
    delete_confirm_id: Option<String>,
    show_done: bool,
    planning_id: Option<String>,
    planning_start: String,
    planning_end: String,
    planning_timer_seconds_left: u32,
    planning_timer_running: bool,
    planning_timer_done: bool,
    planning_time_draft: String,
    reminder_handles: Vec<JoinHandle<()>>,
    pending_import: Option<DataFile>,
}

const PLANNING_SECONDS: u32 = 600;

fn today_local_iso() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn seconds_until(today: &str, event_hhmm: &str, reminder_minutes: u8) -> Option<u64> {
    // Compute using local datetime.
    let (eh, em) = event_hhmm.split_once(':')?;
    let eh: u32 = eh.parse().ok()?;
    let em: u32 = em.parse().ok()?;
    let date = chrono::NaiveDate::parse_from_str(today, "%Y-%m-%d").ok()?;
    let event_time = date.and_hms_opt(eh, em, 0)?;
    let event_local = chrono::Local.from_local_datetime(&event_time).single()?;
    let remind_at = event_local - chrono::Duration::minutes(reminder_minutes as i64);
    let now = chrono::Local::now();
    let delta = remind_at.timestamp() - now.timestamp();
    if delta <= 0 { return None; }
    Some(delta as u64)
}

fn send_notification(summary: &str, body: &str) {
    let summary = summary.to_string();
    let body = body.to_string();
    // Best effort: desktop notifications may be disabled at system level.
    let _ = std::thread::spawn(move || {
        let _ = notify_rust::Notification::new()
            .summary(&summary)
            .body(&body)
            .appname("ADHD Planner")
            .show();
    });
}

/// Messages emitted by the application and its widgets.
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
    SaveEdit,
    CancelEdit,
    RequestDelete(String),
    ConfirmDelete(String),
    CancelDelete,
    ToggleShowDone,
    StartPlan(String),
    PlanStartChanged(String),
    PlanEndChanged(String),
    SavePlan,
    CancelPlan,
    ClearPlan(String),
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

    fn message(&self) -> Self::Message {
        match self {
            MenuAction::About => Message::ToggleContextPage(ContextPage::About),
        }
    }
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = crate::model::storage::APP_ID;

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(
        core: cosmic::Core,
        _flags: Self::Flags,
    ) -> (Self, cosmic::Task<cosmic::Action<Self::Message>>) {
        let mut nav = nav_bar::Model::default();

        nav.insert()
            .text(fl!("nav-integral"))
            .data::<Page>(Page::Integral)
            .icon(icon::from_name("view-list-symbolic"))
            .activate();

        nav.insert()
            .text(fl!("nav-today"))
            .data::<Page>(Page::Today)
            .icon(icon::from_name("daytime-sunrise-symbolic"));

        nav.insert()
            .text(fl!("nav-planner"))
            .data::<Page>(Page::Planner)
            .icon(icon::from_name("x-office-calendar-symbolic"));

        let about = About::default()
            .name(fl!("app-title"))
            .icon(widget::icon::from_svg_bytes(APP_ICON))
            .version(env!("CARGO_PKG_VERSION"))
            .links([(fl!("repository"), REPOSITORY)])
            .license(env!("CARGO_PKG_LICENSE"));

        let mut app = AppModel {
            core,
            context_page: ContextPage::default(),
            about,
            nav,
            key_binds: HashMap::new(),
            _config: cosmic_config::Config::new(Self::APP_ID, Config::VERSION)
                .map(|context| match Config::get_entry(&context) {
                    Ok(config) => config,
                    Err((_errors, config)) => config,
                })
                .unwrap_or_default(),
            data: storage::load(),
            draft_title: String::new(),
            status: String::new(),
            editing_id: None,
            editing_title: String::new(),
            delete_confirm_id: None,
            show_done: false,
            planning_id: None,
            planning_start: String::new(),
            planning_end: String::new(),
            planning_timer_seconds_left: PLANNING_SECONDS,
            planning_timer_running: false,
            planning_timer_done: false,
            planning_time_draft: String::new(),
            reminder_handles: Vec::new(),
            pending_import: None,
        };

        app.planning_time_draft = app.data.settings.planning_time.clone();
        app.planning_time_draft = app.data.settings.planning_time.clone();
        app.reschedule_reminders();
        let command = app.update_title();
        (app, command)
    }

    fn header_start(&self) -> Vec<Element<'_, Self::Message>> {
        let menu_bar = menu::bar(vec![menu::Tree::with_children(
            menu::root(fl!("view")).apply(Element::from),
            menu::items(
                &self.key_binds,
                vec![menu::Item::Button(fl!("about"), None, MenuAction::About)],
            ),
        )]);
        vec![menu_bar.into()]
    }

    fn nav_model(&self) -> Option<&nav_bar::Model> {
        Some(&self.nav)
    }

    fn context_drawer(&self) -> cosmic::app::ContextDrawer<'_, Self::Message> {
        match self.context_page {
            ContextPage::About => cosmic::app::context_drawer::about(
                &self.about,
                |url| Message::LaunchUrl(url.to_string()),
                Message::ToggleContextPage(ContextPage::About),
            ),
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let page = self.nav.active_data::<Page>().copied().unwrap_or(Page::Integral);
        let content: Element<_> = match page {
            Page::Integral => crate::pages::integral::view(
                &self.data.tasks,
                &self.draft_title,
                self.editing_id.as_deref(),
                &self.editing_title,
                self.delete_confirm_id.as_deref(),
                self.show_done,
            ),
            Page::Today => crate::pages::today::view(
                &self.data.tasks,
                today_iso().as_str(),
                self.planning_id.as_deref(),
                &self.planning_start,
                &self.planning_end,
            ),
            Page::Planner => crate::pages::planner::view(
                &self.data.tasks,
                &self.data.settings,
                today_iso().as_str(),
                self.planning_timer_seconds_left,
                self.planning_timer_running,
                self.planning_timer_done,
                &self.status,
                &self.planning_time_draft,
            ),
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
        if !self.status.is_empty() {
            col = col.push(widget::text::caption(self.status.as_str()));
        }

        widget::container(col)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(16)
            .apply(widget::container)
            .width(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .into()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        let mut subs = vec![self
            .core()
            .watch_config::<Config>(Self::APP_ID)
            .map(|update| Message::UpdateConfig(update.config))];
        if self.planning_timer_running {
            subs.push(time::every(StdDuration::from_secs(1)).map(|_| Message::PlanningTimerTick));
        }
        Subscription::batch(subs)
    }

    fn update(&mut self, message: Self::Message) -> cosmic::Task<cosmic::Action<Self::Message>> {
        match message {
            Message::DraftChanged(value) => {
                self.draft_title = value;
            }
            Message::AddTask => {
                let title = self.draft_title.trim().to_string();
                if !title.is_empty() {
                    self.data.tasks.push(TodoTask::new(title, now_iso()));
                    self.draft_title.clear();
                    self.persist();
                }
            }
            Message::ToggleDone(id) => {
                if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) {
                    task.is_done = !task.is_done;
                    task.completed_at = if task.is_done { Some(now_iso()) } else { None };
                    self.persist();
                }
            }
            Message::SelectForToday(id) => {
                let today = today_iso();
                if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) {
                    task.selected_for_date = Some(today);
                    self.persist();
                }
            }
            Message::RemoveFromToday(id) => {
                if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) {
                    task.selected_for_date = None;
                    task.planned_start = None;
                    task.planned_end = None;
                    self.persist();
                }
            }
            Message::StartEdit(id) => {
                if let Some(task) = self.data.tasks.iter().find(|t| t.id == id) {
                    self.editing_title = task.title.clone();
                    self.editing_id = Some(id);
                    self.delete_confirm_id = None;
                }
            }
            Message::EditChanged(value) => {
                self.editing_title = value;
            }
            Message::SaveEdit => {
                if let Some(editing_id) = self.editing_id.clone() {
                    let title = self.editing_title.trim().to_string();
                    if !title.is_empty() {
                        if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == editing_id) {
                            task.title = title;
                            self.persist();
                        }
                        self.editing_id = None;
                        self.editing_title.clear();
                    }
                }
            }
            Message::CancelEdit => {
                self.editing_id = None;
                self.editing_title.clear();
            }
            Message::RequestDelete(id) => {
                self.delete_confirm_id = Some(id);
                self.editing_id = None;
                self.editing_title.clear();
            }
            Message::ConfirmDelete(id) => {
                self.data.tasks.retain(|t| t.id != id);
                if self.delete_confirm_id.as_deref() == Some(id.as_str()) {
                    self.delete_confirm_id = None;
                }
                if self.editing_id.as_deref() == Some(id.as_str()) {
                    self.editing_id = None;
                    self.editing_title.clear();
                }
                self.persist();
            }
            Message::CancelDelete => {
                self.delete_confirm_id = None;
            }
            Message::ToggleShowDone => {
                self.show_done = !self.show_done;
            }
            Message::StartPlan(id) => {
                if let Some(task) = self.data.tasks.iter().find(|t| t.id == id) {
                    self.planning_id = Some(id);
                    self.planning_start = task.planned_start.clone().unwrap_or_default();
                    self.planning_end = task.planned_end.clone().unwrap_or_default();
                    self.delete_confirm_id = None;
                    self.editing_id = None;
                    self.editing_title.clear();
                    self.status.clear();
                }
            }
            Message::PlanStartChanged(value) => {
                self.planning_start = value;
            }
            Message::PlanEndChanged(value) => {
                self.planning_end = value;
            }
            Message::SavePlan => {
                if let Some(planning_id) = self.planning_id.clone() {
                    let start = self.planning_start.trim().to_string();
                    let end = self.planning_end.trim().to_string();
                    if !crate::model::settings::is_hhmm(&start) || !crate::model::settings::is_hhmm(&end) {
                        self.status = fl!("invalid-time");
                    } else if end <= start {
                        self.status = fl!("end-before-start");
                    } else {
                        let has_overlap = self.data.tasks.iter().any(|t| {
                            t.id != planning_id
                                && t.selected_for_date.as_deref() == Some(today_iso().as_str())
                                && !t.is_done
                                && t.planned_start.as_deref().zip(t.planned_end.as_deref()).is_some_and(|(s,e)| start < e.to_string() && end > s.to_string())
                        });
                        if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == planning_id) {
                            task.selected_for_date = Some(today_iso());
                            task.planned_start = Some(start);
                            task.planned_end = Some(end);
                            self.persist();
                        }
                        self.planning_id = None;
                        self.planning_start.clear();
                        self.planning_end.clear();
                        self.status = if has_overlap { fl!("overlap-warning") } else { String::new() };
                    }
                }
            }
            Message::CancelPlan => {
                self.planning_id = None;
                self.planning_start.clear();
                self.planning_end.clear();
            }
            Message::ClearPlan(id) => {
                if let Some(task) = self.data.tasks.iter_mut().find(|t| t.id == id) {
                    task.planned_start = None;
                    task.planned_end = None;
                    self.persist();
                }
                if self.planning_id.as_deref() == Some(id.as_str()) {
                    self.planning_id = None;
                    self.planning_start.clear();
                    self.planning_end.clear();
                }
            }
            Message::PlanningTimerStart => {
                self.planning_timer_seconds_left = PLANNING_SECONDS;
                self.planning_timer_running = true;
                self.planning_timer_done = false;
                self.status.clear();
            }
            Message::PlanningTimerPause => {
                self.planning_timer_running = false;
            }
            Message::PlanningTimerResume => {
                if self.planning_timer_seconds_left > 0 {
                    self.planning_timer_running = true;
                    self.planning_timer_done = false;
                }
            }
            Message::PlanningTimerReset => {
                self.planning_timer_seconds_left = PLANNING_SECONDS;
                self.planning_timer_running = false;
                self.planning_timer_done = false;
            }
            Message::PlanningTimerFinish => {
                self.planning_timer_running = false;
                self.planning_timer_done = true;
                self.planning_timer_seconds_left = 0;
                self.status = fl!("planning-timer-finished");
            }
            Message::PlanningTimerTick => {
                if self.planning_timer_running && self.planning_timer_seconds_left > 0 {
                    self.planning_timer_seconds_left -= 1;
                    if self.planning_timer_seconds_left == 0 {
                        self.planning_timer_running = false;
                        self.planning_timer_done = true;
                        self.status = fl!("planning-timer-finished");
                    }
                }
            }
            Message::PlanningTimeDraftChanged(value) => {
                self.planning_time_draft = value;
            }
            Message::SavePlanningTime => {
                let value = self.planning_time_draft.trim().to_string();
                if crate::model::settings::is_hhmm(&value) {
                    self.data.settings.planning_time = value.clone();
                    self.planning_time_draft = value;
                    self.persist();
                    self.reschedule_reminders();
                    self.status = fl!("planning-time-saved");
                } else {
                    self.status = fl!("invalid-time");
                }
            }
            Message::ToggleNotificationsEnabled => {
                self.data.settings.notifications_enabled = !self.data.settings.notifications_enabled;
                self.persist();
                self.reschedule_reminders();
            }
            Message::SetReminderMinutes(minutes) => {
                self.data.settings.reminder_minutes_before = if minutes == 15 { 15 } else { 10 };
                self.persist();
                self.reschedule_reminders();
            }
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
                    }
                    .await;
                    cosmic::Action::App(Message::ExportFinished(result))
                });
            }
            Message::ExportFinished(result) => {
                match result {
                    Ok(path) => {
                        self.status = format!("{} {}", fl!("export-success"), path.display());
                    }
                    Err(err) if err == "cancelled" => {
                        self.status = fl!("export-cancelled");
                    }
                    Err(err) => {
                        eprintln!("adhd-planner: export error: {err}");
                        self.status = fl!("export-error");
                    }
                }
            }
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
                    }
                    .await;
                    cosmic::Action::App(Message::ImportFileSelected(result))
                });
            }
            Message::ImportFileSelected(result) => {
                match result {
                    Ok(path) => match storage::import_from(&path) {
                        Ok(data) => {
                            self.pending_import = Some(data);
                            self.status = fl!("import-confirm-needed");
                        }
                        Err(err) => {
                            eprintln!("adhd-planner: import error: {err}");
                            self.status = fl!("import-error");
                        }
                    },
                    Err(err) if err == "cancelled" => {
                        self.status = fl!("import-cancelled");
                    }
                    Err(err) => {
                        eprintln!("adhd-planner: import select error: {err}");
                        self.status = fl!("import-error");
                    }
                }
            }
            Message::ImportCancelled => {
                self.pending_import = None;
                self.status = fl!("import-cancelled");
            }
            Message::ImportConfirmed => {
                if let Some(data) = self.pending_import.take() {
                    self.data = data;
                    self.persist();
                    self.planning_time_draft = self.data.settings.planning_time.clone();
                    self.status = fl!("import-success");
                }
            }
            Message::ToggleContextPage(context_page) => {
                if self.context_page == context_page {
                    self.toggle_show_context();
                } else {
                    self.context_page = context_page;
                    self.set_show_context(true);
                }
            }
            Message::UpdateConfig(config) => {
                self._config = config;
            }
            Message::LaunchUrl(url) => match open::that_detached(&url) {
                Ok(()) => {}
                Err(err) => {
                    eprintln!("failed to open {url:?}: {err}");
                }
            },
        }
        cosmic::Task::none()
    }

    fn on_nav_select(&mut self, id: nav_bar::Id) -> cosmic::Task<cosmic::Action<Self::Message>> {
        self.nav.activate(id);
        self.update_title()
    }
}

impl AppModel {
    pub fn update_title(&mut self) -> cosmic::Task<cosmic::Action<Message>> {
        let mut window_title = fl!("app-title");
        if let Some(page) = self.nav.text(self.nav.active()) {
            window_title.push_str(" — ");
            window_title.push_str(page);
        }
        if let Some(id) = self.core.main_window_id() {
            self.set_window_title(window_title, id)
        } else {
            cosmic::Task::none()
        }
    }

    fn persist(&mut self) {
        match storage::save(&self.data) {
            Ok(()) => self.status.clear(),
            Err(err) => {
                eprintln!("adhd-planner: save error: {err}");
                self.status = fl!("save-error");
            }
        }
        self.reschedule_reminders();
    }

    fn clear_reminder_handles(&mut self) {
        for handle in self.reminder_handles.drain(..) {
            handle.abort();
        }
    }

    fn reschedule_reminders(&mut self) {
        self.clear_reminder_handles();
        if !self.data.settings.notifications_enabled {
            return;
        }

        let today = today_iso();
        let reminder_minutes = self.data.settings.reminder_minutes_before;

        // Planning session reminder
        if let Some(secs) = seconds_until(&today, &self.data.settings.planning_time, reminder_minutes) {
            let summary = fl!("reminder-planning-title");
            let body = format!("{} ({} min)", fl!("planning-session-block"), reminder_minutes);
            let handle = tokio::spawn(async move {
                tokio::time::sleep(StdDuration::from_secs(secs)).await;
                send_notification(&summary, &body);
            });
            self.reminder_handles.push(handle);
        }

        // Task reminders
        for task in self.data.tasks.iter() {
            if task.is_done { continue; }
            if task.selected_for_date.as_deref() != Some(today.as_str()) { continue; }
            let Some(start) = task.planned_start.as_deref() else { continue; };
            let Some(secs) = seconds_until(&today, start, reminder_minutes) else { continue; };
            let summary = fl!("reminder-task-title");
            let body = format!("{} min: {}", reminder_minutes, task.title);
            let handle = tokio::spawn(async move {
                tokio::time::sleep(StdDuration::from_secs(secs)).await;
                send_notification(&summary, &body);
            });
            self.reminder_handles.push(handle);
        }
    }
}

fn now_iso() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

fn today_iso() -> String {
    today_local_iso()
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Page {
    Integral,
    Today,
    Planner,
}

#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub enum ContextPage {
    #[default]
    About,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    About,
}
