# ADHD Planner (MVP)

Local, private ADHD daily planner for the COSMIC desktop. Built with Rust + libcosmic.

## What it does (MVP)
- Integral task list: capture, edit, delete, and mark tasks done.
- Today list: pick tasks for today, set start/end time, remove from today (without deleting).
- Planner: daily schedule ordered by start time, overlap warning (non-blocking).
- Planning session: daily planning time + 10-minute timer (600 s) with start/pause/resume/reset/finish.
- Local desktop notifications: 10 or 15 minutes before planned tasks and before the planning session (while app is running).
- Export/import local JSON data (import asks for confirmation before replacing).
- Local JSON storage in `~/.local/share/dev.ahabrahante.AdhdPlanner/data.json`.

## Privacy / scope
- No account, no server, no cloud, no analytics, no tracking, no internet required.
- Reminders run in-app only while the app is open (no daemon/systemd/autostart).
- No projects/tags/priorities/kanban/gamification/AI/calendar sync/mobile/web.

## Build / Run
Requires Rust toolchain.

```sh
cd adhd-planner
cargo check
cargo run
```

## Manual MVP flow check (~5 min)
1. Add 2 tasks in Integral; edit one; delete one (confirm).
2. Send one task to Today, set start/end time, confirm it appears in Planner.
3. Start planning timer, pause/resume/reset.
4. Export JSON, change data, import JSON and confirm restore.
5. Close/reopen app and confirm data persists.

## Data & privacy
- Data stays on this device in `~/.local/share/dev.ahabrahante.AdhdPlanner/data.json`.
- No network access is used by app logic.

## License
GPL-3.0-or-later. See `LICENSE`.
