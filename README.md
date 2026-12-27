# ADHD Planner (MVP v2)

Local, private ADHD daily planner for the COSMIC desktop. Built with Rust + libcosmic.

## What it does (v2)
- Integral list: capture tasks (title), optional notes, edit/delete/mark done, send to Today.
- Today list: tasks selected for today (no time required), notes + estimated duration, status `Not scheduled` / `Scheduled HH:MM–HH:MM`, schedule into agenda.
- Planner (daily agenda): vertical time-ordered blocks + visible free gaps (>=15 min), planning session block (10 min), current/next marker, overlap warning (non-blocking).
- Agenda blocks: task blocks (from Today) and non-task blocks (appointment/work/meal/self-care/recreation/other). Removing a task block keeps the task in Today.
- Planning session: daily planning time + 10-minute timer (600 s) with start/pause/resume/reset/finish.
- Local desktop notifications: 10 or 15 minutes before blocks with `remind` enabled and before planning session (while app is running).
- Export/import local JSON (`version: 2`). Import accepts v1 and migrates to v2 (asks confirmation before replacing local data).
- Local JSON storage in `~/.local/share/dev.ahabrahante.AdhdPlanner/data.json`.

## Privacy / scope
- No account, no server, no cloud, no analytics, no tracking, no internet required.
- Reminders run in-app only while the app is open (no daemon/systemd/autostart).
- No weekly/monthly view, no recurring events, no calendar sync, no drag-and-drop required, no mobile/web.

## Build / Run
Requires Rust toolchain.

```sh
cd adhd-planner
cargo check
cargo run
```

## Manual check (~8 min)
1. Add a task in Integral, add notes, send to Today.
2. In Today set estimate and “Schedule in agenda”.
3. In Planner add an appointment/meal block, confirm free gaps and now/next markers.
4. Start/pause/reset timer; change planning time and notification settings.
5. Export JSON, change data, import JSON and confirm restore (v1 import migrates to v2).

## Data & privacy
- Data stays on this device in `~/.local/share/dev.ahabrahante.AdhdPlanner/data.json`.
- No network access is used by app logic.

## License
GPL-3.0-or-later. See `LICENSE`.
