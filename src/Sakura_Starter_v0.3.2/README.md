# Sakura Starter

**Version 0.3.0** — the official base project (the Blank Project, Blueprint §23)
of the Sakura application family.

Sakura Starter is a **real, runnable application shell, not a demo and not a
directory of placeholder files**. It is a complete dual-frontend Rust
application — a Dioxus Desktop GUI, a Ratatui/Crossterm TUI, one shared Core,
one launcher, a build system and 367 green tests — that a new Sakura product
copies as its starting point. It was extracted from the reference product
Sakura NetScope: every shared capability the family requires ships here in
finished, tested form; every NetScope-specific capability was removed.

> **AI assistants:** every agent-facing document lives in the **`agent/`**
> folder — start with `agent/AGENTS.md`, then `agent/docs/SESSION_STATE.md`.
> The root keeps only this README, the changelog and the build pair.

Two documents govern it, and this repository carries both:

- **The family Blueprint** (`agent/SAKURA_FAMILY_BLUEPRINT_4.6.0.md`) says what
  MUST hold for every Sakura product. §23 is the Starter/Blank Project rule;
  §21 is the multi-frontend architecture.
- **The Agent Pack** (`agent/` — `AGENTS.md`, `DOCUMENT_MAP.md`,
  `theming_system.md`, `shortcut.md`, the GUI/TUI appearance records) is the
  engineering standard and session discipline for every AI assistant and
  developer. `agent/AGENTS.md` governs every session in this tree.

The Blueprint says what must be followed; the Starter shows how the shared
capabilities are actually implemented. When a ready capability exists here,
the rule is to use it or narrowly extend it — never to rebuild, wrap or
duplicate it.

## Identity

| What | Value | Defined at |
|---|---|---|
| Product name | `Sakura Starter` (`crate::APP_NAME`) | `crates/starter-core/src/lib.rs` |
| **AppID** | `starter` — the product name's second word; every system identity below derives from it (`crate::APP_ID` → `APP_SLUG`/`APP_DIR_KEY`) | `crates/starter-core/src/lib.rs` |
| Version | `0.3.0` (one version for every crate, binary, About screen and artifact) | `Cargo.toml` |
| Binaries | `sakura-starter` (launcher), `sakura-starter-gui`, `sakura-starter-tui` | `crates/*/Cargo.toml` |
| Config directory | `~/.config/SakuraSuit/sakura_starter` (`settings.toml`) | `crates/starter-core/src/persistence/mod.rs` |
| Desktop identity | `sakura-starter.desktop`, `StartupWMClass`/`app_id`/`WM_CLASS` = `sakura-starter` | `crates/starter-core/src/platform/desktop_entry.rs` |
| Release/update source | the FAMILY release repository `cherryCTL/SakuraSmollApps`, release list (Blueprint §23.12 — the default of every Sakura product; a different repository only by the owner's assignment, at the requesting user's demand) | `crates/starter-core/src/services/release_check.rs` (`RELEASES_LIST_URL`) |
| Languages | English + Persian catalogue (GUI bilingual; TUI renders English from the same catalogue) | `crates/starter-core/src/i18n.rs` |

## What ships ready

Everything below is finished, working and pinned by tests. A product built on
the Starter inherits all of it as-is:

- **The workspace** — four crates (`starter-core`, `starter-gui`,
  `starter-tui`, `starter-launcher`) built from one revision, one version, one
  Core (Blueprint §21).
- **The GUI shell** (`crates/starter-gui`) — Dioxus Desktop 0.7.10: the
  borderless Sakura window with its own window controls, the floating sidebar
  island with the search launcher, the petals waterfall (flower / bubble /
  blink / rain / snow families) on the sidebar and content surfaces, the
  compiled-in stylesheet (`assets/main.css`), the island design system, and
  the Find overlay (Ctrl+F).
- **The TUI shell** (`crates/starter-tui`) — Ratatui 0.30.2 / Crossterm
  0.29.0: the Hamburger Navigation tabs island that opens every frame and the
  per-screen shortcut foot island that closes it, screens for the showcase,
  settings, about+shortcuts, find, setup, install, uninstall and the modal
  update center, the bootstrap Requirements screen and the Library-errors
  recovery screen, truecolor/256/16/monochrome quantization and
  Unicode/ASCII glyph modes.
- **The bilingual system** (`crates/starter-core/src/i18n.rs`) — the
  276-field English + Persian catalogue. The GUI renders both languages with
  live switching (Ctrl+L) and full RTL; the TUI renders English from the same
  catalogue (`AppState::language()` is always `En`). The retired Persian
  terminal pipeline (`rtl.rs`, `persian_shaper.rs`, `persian_font.rs`) is
  retained in the TUI `src/` as uncompiled historical source.
- **The theme system** (`crates/starter-core/src/theme/`) — the canonical
  24-theme catalogue (eight roles each), the dark/light/system appearance
  resolver, and the material system (`Default` / `Aero` glass / `Aqua`
  enamel, one shared 50% material transparency) consumed by both frontends.
- **Appearance settings** — the Settings page/screen carry the Appearance
  family: theme, mode, material, window-control style, the animation ladder,
  the waterfall family, reduced motion, the per-surface sidebar/content
  waterfall toggles, language, density, font family/size, line height and UI
  scale — plus the shared `default_interface` (multi-frontend) setting, the
  TUI-owned glyph mode and terminal backgrounds, and the update-check
  schedule. Settings scopes follow Blueprint §21.6: one save path, `shared` /
  `gui_only` / `tui_only` ownership, atomic writes, unknown keys survive
  round trips.
- **The Sound system** (`crates/starter-core/src/services/sound.rs`) — the
  event-sound engine speaking through the system's own freedesktop sound
  theme (`canberra-gtk-play`, never bundled audio): the system catalog scan,
  per-event bindings, the «کاستوم» file picker, per-event volumes on top of
  the master slider, the notify-send bridge, and the shared event registry
  (the click family, the update family, notifications). The GUI carries the
  Sound island + the sound customize page in Appearance plus the global
  click shim; the TUI carries the sound rows (master volume dial, the three
  switches, one row per event with the custom-path editor) and the
  Enter-click / toggle sounds.
- **About + the product lifecycle** — the About page/screen with the identity
  block and the action row: Update (see below), Install (the install dialog:
  AppImage copy folder, desktop entry, desktop shortcut, `~/.local/bin`
  wrapper, tidy-up, update interval), Uninstall (per-item selection with a
  backup-to-Desktop switch, backed by the cleaner service), the Shortcuts
  reference, and Switch Interface.
- **The Showcase — the first tab** — one LIVE sample of every shared visual
  element, in BOTH frontends: the island and its title bar, the button, the
  toggle, the slider, the input box, the dropdown, the stepper, the dialog
  (GUI) and the progress bar (TUI). It exists so the builder of a new product
  SEES how each element is constructed (the code comments explain every
  one); a product built on the Starter reads it, then DELETES it and puts
  its own home page in the first tab — the Blueprint's Showcase protocol.
- **The update system** — local self-update (a found older installed copy is
  offered with the bundled changelog's patch list) plus the LIVE remote
  release check: `RELEASES_LIST_URL` points at the family's ONE shared
  release repository (`cherryCTL/SakuraSmollApps`, Blueprint §23.12 — the
  DEFAULT of every Sakura product; a different repository is an
  owner-granted exception at the requesting user's demand), so the About
  manual check, the scheduled startup check (the install dialog's
  interval) and the "an update is available" popup all really ask GitHub.
  Because that repository is shared, the check walks the release LIST and
  takes only the newest release carrying one of THIS product's own assets
  (the file name carries the AppID): a sibling product's release is
  skipped without error — never installed, and never masking our own
  update sitting deeper in the list; a repository without releases of ours
  answers honestly (`NoReleases`). A finished update or a found release speaks through
  the Sound system, and a desktop entry whose target vanished is SELF-HEALED
  on the next AppImage run (`heal_stale_entry`).
- **Find** (`crates/starter-core/src/search.rs`) — one shared index
  (navigation pages, page sections, every settings field with its anchor) and
  one matching rule, rendered by the GUI overlay and the TUI find screen
  alike.
- **The shortcuts registry** (`crates/starter-core/src/shortcuts.rs`) — one
  registry feeding the GUI's key listener, the Shortcuts reference and the
  TUI's dispatch: Ctrl+F (Find), Ctrl+, (Settings), Ctrl+Q (quit), Ctrl+0
  (About), Ctrl+V (paste), Ctrl+C (copy), Ctrl+1…Ctrl+N (sidebar order),
  Ctrl+Shift+S (Shortcuts), Esc/↑/↓/Enter, Ctrl+←/→ (theme ring),
  Ctrl+↑/↓ (appearance), Ctrl+L (language) and F1 (frontend switch, full
  build only). Bindings are physical-key based, so they are
  keyboard-layout independent.
- **The Setup gate** — the typed requirement manifest
  (`services/requirements.rs`), the GUI-only first-run Requirements screen
  (live language/theme/material, default-interface choice, install dialog),
  the TUI's own not-installed gate and Setup screen, and the launcher's
  frontend availability gates.
- **The frontend switch** — F1 / About / Settings all run the one restart
  handoff (`services/handoff.rs`): gate, flip the saved default, spawn,
  exit. The GUI never touches Ratatui; the TUI never touches WebView.
- **The launcher** (`crates/starter-launcher`) — `sakura-starter`,
  `--gui`, `--tui`, `--requirements`, `--theme SLUG`, `--appearance
  dark|light`, `--list-themes`, `--version`, `--help`; a TUI launch with no
  controlling TTY is a clear error, a desktop-entry launch opens a terminal
  through the Linux adapter with the product's own window identity.
- **The build system** — `build.sh` (the family's single sanctioned Bash
  exception, documented line-by-line by `build.md`): the Linux AppImage and
  the one-file Windows exe, full or single-frontend variants, version- and
  changelog-gated.
- **Tests** — 367 green (see [Testing and parity](#testing-and-parity)).

Nothing beyond this list is claimed. The Starter carries no monitoring,
network-analysis, VPN, SSH, speed-test or any other NetScope capability —
those belong to the reference product, not to the family base.

## Building a New Sakura Application

This is the section a new product's session reads first. **A new Sakura
application is NOT built from scratch.** Per Blueprint §23 and `AGENTS.md` §1,
the only supported creation path (Path A) is: make an independent copy of
this Starter and develop ONLY the product-specific capabilities on top of it.
The Starter's shared capabilities are finished infrastructure — reimplementing
any of them is the canonical mistake.

### The workflow

1. **Copy** the whole tree (all four crates, `assets/`, `build.sh`,
   `CHANGELOG.md` and the whole `agent/` folder) into the new product's own
   repository. One product, one tree — record it in the product's
   `agent/docs/SESSION_STATE.md` and never fork a second copy.
2. **Rename the identity seams** (the exhaustive list below) so the copy is
   the new product: the AppID constants, the crate names, binary names,
   `APP_NAME`, the config directory, the desktop identity, the window
   titles, the brand strings, the icon, the release URL, the build artifact
   names. The **AppID coherence contract test** fails until every identity
   slot agrees with the new name — that is the safety net.
3. **Read the Showcase, then replace it** — the FIRST tab in both frontends
   is the element Showcase (`ShowcasePage` in the GUI, `screens/showcase.rs`
   in the TUI): one live sample of every shared visual element with
   AI-facing comments. Read both, then DELETE them and put the product's own
   home page in the first tab (renaming the `nav_showcase` label to that
   home's own name). This is the Blueprint's Showcase protocol — the
   showcase is a reading reference, never a shipped page.
4. **Add the product's capabilities** — and only those — following
   [Where new capabilities go](#where-new-capabilities-go) and
   `agent/ARCHITECTURE.md`. The product's own pages join the sidebar, the
   Find index and both frontends.
5. **Keep the shared capabilities intact.** The contract batteries
   (`family_contracts`, `multi_frontend_contracts`, `tui_render`,
   `interaction_flow`) stay green; extend them with product-specific
   contracts, never weaken them.

### What must NOT be rebuilt

Every shared capability in "What ships ready" — the shell (GUI and TUI), the
theme/material system, the settings model and persistence, the i18n catalogue
and switching system, the shortcuts registry, Find, the About/lifecycle
flows (update, install, uninstall), the requirement manifest and setup gate,
the frontend switch and handoff, the launcher, the build system and the
tests. Do not create a second `theme`, `settings`, `search`, `shortcuts`,
`i18n` or installer module beside a working one; do not restructure the
workspace to match an illustrative tree; do not upgrade pinned dependencies
as unrelated cleanup (Blueprint §23.3).

### The identity seams and the AppID law

Every Sakura product is named `Sakura <Product>`; the **AppID** is the second
word, lowercased (`starter`, `netscope`, …), and EVERY system-facing identity
slot derives from it — `sakura-<appid>` (the desktop entry name, the icon
name, `StartupWMClass`/`app_id`/`WM_CLASS`, the binary names, the PATH
command, the AppImage's internal desktop file) and `sakura_<appid>` (the
config/data/cache folder under `~/.config/SakuraSuit/`). That derivation is
what lets any number of Sakura apps be installed side by side on one machine
without one ever colliding with another's launcher, icon, window identity or
settings. The contract battery pins the derivation; a renaming product
changes the three constants in `crates/starter-core/src/lib.rs`
(`APP_NAME`, `APP_ID`, `APP_SLUG`/`APP_DIR_KEY`) and the test fails until
every slot follows.

A product renames exactly these places — grep the tree for `sakura-starter`,
`Sakura Starter` and `sakura_starter` to find every remaining occurrence:

| Seam | Where |
|---|---|
| The AppID constants (`APP_NAME`, `APP_ID`, `APP_SLUG`, `APP_DIR_KEY`) | `crates/starter-core/src/lib.rs` |
| Workspace member list | `Cargo.toml` (`crates/starter-*` paths) |
| Crate directory names + package names | `crates/starter-{core,gui,tui,launcher}/Cargo.toml` |
| Binary names | the `[[bin]]` sections + `crates/starter-core/src/cli.rs` (`Frontend::binary_name`) |
| Config/data/cache directory names (and the log file name) | `crates/starter-core/src/persistence/mod.rs` (`SakuraSuit/sakura_starter`, `starter.log`) |
| Desktop identity (`sakura-starter.desktop`, icon name, `APP_WINDOW_IDENTITY`/`StartupWMClass`) | `crates/starter-core/src/platform/desktop_entry.rs` |
| Window/app titles | `crates/starter-gui/src/main.rs` (reads `i18n::window_title`) and `crates/starter-gui/Dioxus.toml` (`name`, `title`, bundle identifier) |
| Brand strings — `brand_name`, `window_title`, `product_name` in BOTH language blocks | `crates/starter-core/src/i18n.rs` (note the Persian `product_name` still carries the reference product's brand, «ساکورا نت‌اسکوپ» — dormant while the TUI renders English, but a renaming product must set its own) |
| The icon | `assets/icon.png` (one icon everywhere: window, About, desktop entry, AppImage) |
| The release source + User-Agent — the FAMILY release repository `cherryCTL/SakuraSmollApps` release list, the default of every Sakura product (Blueprint §23.12); a different repository only when the owner assigns one at the requesting user's demand | `RELEASES_LIST_URL` and `USER_AGENT` in `crates/starter-core/src/services/release_check.rs` |
| Artifact names (`SakuraStarter-<version>-…`) and the PATH wrapper name | `build.sh`; `crates/starter-core/src/platform/desktop_entry.rs` (`~/.local/bin/sakura-starter`) |
| Product-name mentions in copy | `CHANGELOG.md`, the About identity rows, the CLI help (`crates/starter-core/src/cli.rs`) |

## Where new capabilities go

`agent/ARCHITECTURE.md` carries the full map and the parity matrix. The
short version — a new capability is implemented once and projected twice:

1. **Core** — domain types in `crates/starter-core/src/model/`, the logic in a
   new `crates/starter-core/src/services/` module (async, bounded, honest
   error states).
2. **Registry entries** — new pages join `AppPage` (`src/pages.rs`) and
   `sidebar_pages()`/`OFFSIDEBAR_PAGES` (`src/shortcuts.rs`); new actions
   join the one registry; new settings join the one Settings model with an
   explicit scope.
3. **GUI** — the page component in `crates/starter-gui/src/ui/pages.rs` plus
   the page-map entry in `src/app/mod.rs`.
4. **TUI** — the screen module in `crates/starter-tui/src/screens/` plus the
   `Screen` enum entry.
5. **i18n** — every new label in BOTH the EN and FA blocks of
   `crates/starter-core/src/i18n.rs`.
6. **Find** — new `SearchKind` variants and entries in
   `crates/starter-core/src/search.rs`.
7. **Parity** — the capability must exist completely in both frontends
   (Blueprint §21.6); a reduced TUI summary of the GUI page is not parity.
8. **Tests** — Core contracts, a GUI source lock (in
   `multi_frontend_contracts.rs`), a TUI render test, and the
   `render_snapshot` example.

## Developing

```bash
cargo run -p sakura-starter-gui        # the GUI (needs the GTK3 + WebKitGTK dev stack)
cargo run -p sakura-starter-tui        # the TUI (in any terminal; also over SSH)
cargo run -p sakura-starter-launcher   # dispatch: saved default interface
```

Frontend-variant builds (the `SAKURA_VARIANT` cfg contract, consumed by
`build.sh` and every crate's build script):

```bash
SAKURA_VARIANT=gui cargo build -p sakura-starter-launcher   # GUI-only identity
SAKURA_VARIANT=tui cargo build -p sakura-starter-launcher   # TUI-only identity
# unset (or `both`) keeps the historical full build — plain cargo commands do this
```

In a single-frontend build the cross-frontend affordances (the About switch
button, the F1 chord, the setup page's interface choice) compile out; the
saved `default_interface` can never point at a binary that did not ship.

## Testing and parity

```bash
cargo test --workspace --exclude sakura-starter-gui
```

The GUI crate needs the system GTK/WebKitGTK development libraries to
compile; where they are absent, exclude it as above. Verified counts
(2026-12-11, all green — the GUI unit count is carried from the 0.2.0
verification; this environment lacks the GTK development stack, and the
0.3.0 change touches no GUI source):

| Suite | File | Tests |
|---|---|---|
| Core unit tests | `crates/starter-core/src/**` (in-file) | 166 |
| Core family contracts | `crates/starter-core/tests/family_contracts.rs` | 50 |
| Multi-frontend contracts (incl. the GUI source locks) | `crates/starter-core/tests/multi_frontend_contracts.rs` | 16 |
| GUI unit tests | `crates/starter-gui/src/**` (in-file) | 36 |
| TUI unit tests | `crates/starter-tui/src/**` (in-file) | 56 |
| TUI render battery (Ratatui `TestBackend`) | `crates/starter-tui/tests/tui_render.rs` | 25 |
| TUI interaction flows (key-driven, sandboxed HOME) | `crates/starter-tui/tests/interaction_flow.rs` | 13 |
| Launcher unit tests | `crates/starter-launcher/src/main.rs` (in-file) | 5 |

The GUI's structure is pinned by the `multi_frontend_contracts` battery,
which reads and asserts the GUI sources (page map, action row order, the one
settings store, the one registry) without needing to compile the GUI crate.
The TUI render battery renders every screen and every update phase at
representative sizes; the interaction battery drives real key sequences
through the event loop against a sandboxed HOME.

For visual review of the whole terminal frontend:

```bash
cargo run -p sakura-starter-tui --example render_snapshot -- 118 40
```

prints every TUI screen — the shared shell pages, the three lifecycle pages
and all update phases — as plain-text frames.

## Building

```bash
./build.sh                # interactive menu on a terminal; classic tests → release → AppImage otherwise
./build.sh --windows      # the ONE-FILE Windows exe (GUI alone, WebView2 linked statically)
./build.sh --gui          # GUI-only AppImage variant      (also: --tui, --both)
```

`build.sh` reads the one version from `Cargo.toml`, refuses to release
without the matching bilingual `CHANGELOG.md` section, builds the complete
product and lands the artifacts on the Desktop and in `./dist/`. Its modes,
inventory (`SakuraDevInv`), tool shed and self-pruning behaviour are
documented line-by-line in **`build.md`** — read that file, not this one,
before touching the build.

Platform honesty is recorded in `PLATFORM_SUPPORT.md`: Linux is the required
and tested target; the Windows one-file exe path is carried over from the
reference product and NOT re-verified for the Starter in this environment;
macOS is retired (no artifact).

## The `agent/` folder — the ONE home of every AI document

Every agent-facing document of this project lives in `agent/` — the family
rule (Blueprint §23.8): no AI-authored `.md` rides loose at the project
root, and nothing is duplicated. The root carries only the human-facing
files (`README.md`, `CHANGELOG.md`) and the build pair (`build.sh` +
`build.md`); the root `AGENTS.md` is a four-line pointer into the folder.

`agent/` carries the family Agent Pack — the engineering standard this
project is measured against — plus this tree's own filled instances:
`agent/AGENTS.md` is the operating rules for every session (this tree's map
filled in), `agent/ARCHITECTURE.md` the crate map + parity matrix,
`agent/PLATFORM_SUPPORT.md` the honest platform status, and
`agent/docs/SESSION_STATE.md` the ONE-tree session ledger (read it first,
append to it last). `agent/DOCUMENT_MAP.md` is the reading order; the
Blueprint, `theming_system.md`, `shortcut.md` and the two appearance records
complete the set.

## Layout

```text
sakura-starter/
├── Cargo.toml              # the workspace: one version, the reviewed pins
├── Cargo.lock
├── build.sh                # the release build (the one Bash exception)
├── build.md                # its line-by-line documentation
├── CHANGELOG.md            # the bilingual release notes the updater embeds
├── README.md               # the human-facing overview (this file)
├── AGENTS.md               # the four-line pointer into agent/ (nothing else)
├── agent/                  # the ONE home of every AI-facing document
│   ├── AGENTS.md           # the session rules (this tree's map, filled)
│   ├── ARCHITECTURE.md     # the crate map + the parity matrix (filled)
│   ├── PLATFORM_SUPPORT.md # the honest platform status (filled)
│   ├── DOCUMENT_MAP.md     # the pack's reading order and precedence
│   ├── SAKURA_FAMILY_BLUEPRINT_4.6.0.md   # the family law (the ONE active blueprint — no historical copies)
│   ├── theming_system.md   # the one theme authority
│   ├── shortcut.md         # the shortcut authority
│   ├── gui/ tui/           # the renderer appearance records
│   └── docs/
│       ├── SESSION_STATE.md        # the session ledger — read first, append last
│       └── AGENT_PACK_CHANGELOG.md # the pack's own versioned history
├── assets/
│   ├── icon.png            # the ONE app icon everywhere
│   ├── main.css            # the compiled-in GUI stylesheet
│   ├── custom_fonts/       # Vazirmatn (OFL-licensed) for Persian rendering
│   └── terminal/           # historical Persian terminal configs
├── vendor/                 # the webview2-com-sys static-link patch, appimage libs,
│                           #   the msvcrt compat shim (build-time only)
└── crates/
    ├── starter-core/       # the shared Core (no frontend dependencies)
    ├── starter-gui/        # the Dioxus Desktop frontend
    ├── starter-tui/        # the Ratatui/Crossterm frontend
    └── starter-launcher/   # the dispatch binary
```

## Honesty

This README claims only what the tree carries and the tests pin. It claims no
capability of the reference product that was not extracted, no platform test
that was not run (`PLATFORM_SUPPORT.md` records the exact status), and no
update behaviour the pinned contracts do not enforce: the remote check runs
against the family release repository and answers honestly at every step.
