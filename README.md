# ADHD Planner (MVP)

Local, private ADHD daily planner for the COSMIC desktop. Built with Rust + libcosmic.

## What it does (MVP scope)
- Integral task list: capture tasks with a title only.
- Today list: pick tasks for today (Hito 3 expands behavior).
- Planner: daily plan view (Hito 3 expands behavior).
- Local JSON storage in `~/.local/share/dev.ahabrahante.AdhdPlanner/data.json`.
- No account, no server, no cloud, no analytics, no tracking, no internet required.

## What it does NOT do (yet / out of MVP)
- No sync, no accounts, no cloud backup.
- No projects/tags/priorities/kanban/gamification/AI.
- No mobile/web.
- Notifications and 10-minute planning timer are planned for later milestones.

## Build / Run
Requires Rust toolchain.

```sh
cd adhd-planner
cargo check
cargo run
```

(If `just` is installed, the template `justfile` also works.)

## Data & privacy
- Data stays on this device in `~/.local/share/dev.ahabrahante.AdhdPlanner/data.json`.
- No network access is used by the app logic.

## License
GPL-3.0-or-later. See `LICENSE`.
