# Sakura NetScope

A multi-frontend Linux network workbench from the Sakura family: one shared
Rust Core with a Dioxus Desktop GUI and a Ratatui/Crossterm TUI, started
through one launcher and shipped as one portable AppImage.

**Current version: 1.1.0** (one authoritative SemVer across the source,
the About screen, the changelog and every artifact).

## What it does

- **Dashboard** — provider/site/mirror monitoring with ping/HTTPS/DNS
  probes, scan groups and intervals, presets and per-page shortcut
  islands.
- **Environment** — public IP, VPN/tunnel detection, DNS and the proxy
  prefix system (saved prefixes as chips; one click opens the edit
  dialog with "Make default" and "Delete").
- **Speed test, Traffic watch (with per-process usage), SSH control,
  system mirror testing, diagnostics** — each one page in the GUI, one
  screen in the TUI, the same data and actions in both.
- **Configs** — the subscription/config capability: local scanning,
  remote fetch, NPVT container import/inspect/unlock, dedup and the
  Trash.
- **Appearance** — the family's 24-theme catalogue, Dark/Light/System,
  the three materials (Default / Aqua / Aero), the living backdrop
  (petals, rain, snow, lightning and the cat colony), window controls,
  motion, and the Sound island (system sound theme, per-event custom
  sounds and volumes).
- **Find (Ctrl+F)**, Persian/English bilingual GUI with full RTL,
  English TUI, layout-independent keys, and a shared shortcut registry
  identical in both frontends.

## Install and run

The AppImage is per-user: run it, press `Install` on the About page and
choose the home folder, the launcher entry and the desktop shortcut.
Everything lives under your own home (`~/.local/share/applications`,
`~/.local/bin`, `~/Desktop`), so no privileges are ever needed.
Uninstall reverses exactly the same set, with an optional "backup this
version" that moves the app file to the Desktop instead of deleting it.

## Updates

The update check asks GitHub's release list of the family's shared release
repository **`cherryCTL/SakuraSmollApps`**
(`https://github.com/cherryCTL/SakuraSmollApps`) — the one repository
where every Sakura product is released. The check only ever takes a
release that carries a `SakuraNetScope-…` asset, so another product's
release is never offered or installed here. A repository without a
NetScope release answers honestly ("no release published yet").

## Frontends

- `sakura-netscope` — the launcher (`--gui` / `--tui`, saved default,
  first-run setup, non-interactive CLI commands).
- `sakura-netscope-gui` — the graphical frontend (Dioxus Desktop,
  WebKitGTK).
- `sakura-netscope-tui` — the terminal frontend (Ratatui, English copy,
  layout-independent keyboard dispatch, its own Setup / Install /
  Uninstall / Update pages).

Both frontends are 1:1 in capability: the same pages, settings, actions
and data, through the same Core. `F1` switches between them safely.

## Building

One command — `./build.sh` — runs the tests, builds all three binaries and
packages the AppImage. The platform targets (`--windows` for the one-file
portable exe, `--native` / `--appimage` for Linux), the frontend variant
(`--both` / `--gui` / `--tui`) and every other flag are documented in
**`build.md`**, the script's official documentation.

## Project layout

- `crates/` — `netscope-core` (shared logic), `netscope-gui`,
  `netscope-tui`, `netscope-launcher`.
- `agent/` — every AI-facing document: the family Blueprint
  (`SAKURA_FAMILY_BLUEPRINT_4.7.0.md`), the rules (`agent/AGENTS.md`),
  the architecture map, the platform record, the session ledger and the
  Agent Pack documents. An AI assistant working on this tree reads
  `agent/AGENTS.md` first.
- `CHANGELOG.md` — the bilingual release notes the update popup embeds.
- `build.sh` + `build.md` — the release build and its documentation.

The family standard is the Sakura Multi-Frontend Family Blueprint; this
product follows it, and the Sakura Starter (`sakura-starter`) is the
family's base project for new products.
