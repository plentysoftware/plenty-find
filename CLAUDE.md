# CLAUDE.md: Plenty Find (`plentysoftware/plenty-find`)

- **What:** Plenty Find, the family location app (Plenty Apps family), in Rust on Plenty Core from the start. App ID
  `org.plentysoftware.find`, home-screen name Find, 0.1.0. Design handover 2.0.0 in `docs/handovers/`, pictures in
  `docs/designs/`, the outline in `docs/outlines/`.
- **Start from `docs/STATUS.md`.** Follow `/srv/plenty-inbox/3-Plenty-Core/20261215 App rebuild playbook 1.0.0.md`.
- **Crates:** `crates/find` (the engine, no phone; its tests are the only thing ever compiled locally, `-j 4`, after
  `free -g`, in `timeout`), `crates/logic` (the app logic), `crates/app` (Slint screens and `android.rs`, its own
  workspace). `plenty-core` is a submodule on branch `find-core`. Plenty Connect's pieces are on `find-connect`.
- **Never compile the app, the logic or Core locally:** GitHub's Build checks them.
- **Commits** as `Declan Plenty <support@plentysoftware.org>`, files by name, no AI or Claude credit anywhere.
  `[skip ci]` for doc-only commits. Decisions go in STATUS under "Decisions made for Declan".
