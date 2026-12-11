# Sakura Starter — Architecture Map

Blueprint: `agent/SAKURA_FAMILY_BLUEPRINT_4.7.0.md` (the active family standard —
see `agent/DOCUMENT_MAP.md` for the reading order). When a project extends the
Sakura Starter, `AGENTS.md` §1 governs first: a ready Starter capability is
used or narrowly extended, never rebuilt.

Sakura Starter is **one product with one shared Rust Core and two frontends**
(Blueprint §21): a Dioxus Desktop GUI and a Ratatui/Crossterm TUI, started
through one launcher. Domain logic, validation, use cases and persistence are
implemented **once** in the Core; the frontends are presentation and input
adapters only — disposable by design. If a frontend toolkit dies, a
replacement frontend is written against the same Core API and the domain
logic never learns which renderer is talking to it.

```text
sakura-starter (launcher) ──exec──► sakura-starter-gui   (Dioxus Desktop 0.7.10)
        │                           sakura-starter-tui   (Ratatui 0.30.2 + Crossterm 0.29.0)
        └── non-interactive CLI (--list-themes / --version / --help;
            --requirements re-opens the first-run screen)
                    │
                    ▼
        crates/starter-core   (no Dioxus, no Ratatui, no Crossterm)
```

## Workspace layout

| Crate / path | Owns | Rules of engagement |
|---|---|---|
| `crates/starter-core` | the shared Core: `model/` (`Settings` — every field scope-declared — + validation), `services/` (one module per capability: `cleaner`, `handoff`, `libprobe`, `release_check`, `release_notes`, `requirements`, `sound`, `updater`), `persistence/` (SakuraSuit paths keyed by the AppID `sakura_starter`, atomic writes, unknown-key survival), `theme/` (the 24-theme catalogue + resolver + material system — the machinery centrally specified in `agent/theming_system.md`), `i18n.rs` (the 276-field EN/FA catalogue), `platform/` (Linux adapters: desktop entry + install + the launcher self-heal, terminal launch, clipboard, fonts, rtld, window identity); `lib.rs` carries the AppID constants (`APP_NAME`/`APP_ID`/`APP_SLUG`/`APP_DIR_KEY` — Blueprint §23.10, pinned by the coherence contract test), `shortcuts.rs` (the shared action registry), `pages.rs` (the `AppPage` registry + the page parking clock), `search.rs` (the Find index), `cli.rs` (the non-interactive vocabulary + `BuildVariant`) | MUST NOT depend on Dioxus, Ratatui, Crossterm, DOM/WebView APIs or terminal escape sequences; one implementation of every family rule |
| `crates/starter-gui` | the GUI frontend: `src/app/mod.rs` (the shell: signals, page map, update center, install/uninstall runs, the switch handoff), `src/app/requirements.rs` (the first-run Requirements bootstrap), `src/ui/` (`shell.rs` the sidebar island + window controls + content midground, `pages.rs` the pages, `components.rs` the dialogs, `petals.rs` the waterfall, `search.rs` the Find overlay), `gui_assets.rs` (the compiled-in `assets/main.css` + fonts) | thin adapter; never imports TUI code; never grows business logic; re-exports the Core modules at `crate::` paths |
| `crates/starter-tui` | the TUI frontend: `app.rs` (`AppState`, `CoreMsg`, the event loop, the `Schedule` parking clock), `screens/` (showcase, settings, about+shortcuts, find, setup, install, uninstall, the update center), `bootstrap.rs` + `liberrors.rs` (the pre-app screens), `term.rs` (lifecycle guard + key decoding), `theme.rs` (token → colour-capability quantization), `glyphs.rs`, `line.rs` (the frame grammar), `art.rs` | thin adapter; never initialises Dioxus/WebView; rendering is deterministic and never performs blocking work (§22.2); `rtl.rs` / `persian_shaper.rs` / `persian_font.rs` stay uncompiled historical source |
| `crates/starter-launcher` | `sakura-starter` binary: `--gui`/`--tui`/saved-default dispatch, the GUI-only first-run gate, frontend requirement gates, no-TTY handling, the terminal-launch path for desktop entries, the `--lib-errors` recovery handoff | no domain logic; it `exec`s the selected frontend (§21.7) |
| `assets/` | `icon.png` (the ONE icon everywhere), `main.css`, `custom_fonts/` (Vazirmatn, OFL), `terminal/` configs | single source of truth read by both build scripts |
| `build.sh` + `build.md` | one-command release from one revision (the family's single sanctioned Bash exception, Blueprint §10.4.1); version- and changelog-gated | the same version across all artifacts; `build.md` documents it line-by-line |
| `vendor/` | `webview2-com-sys` (the static WebView2-loader patch for the one-file Windows exe), `appimage-libs`, `msvcrt-compat` | build-time only; no product behaviour |
| tests | see [GUI/TUI parity testing](#guitui-parity-testing) | every behaviour fix adds its contract in the owning crate |

## Frontend parity matrix (Blueprint §21.6)

One row per shared capability. Every row exists in BOTH frontends; a feature
that exists in only one frontend is incomplete.

| Capability | Owner (Core) | GUI | TUI |
|---|---|---|---|
| Settings — the Appearance family (theme, mode, material, control style, animation ladder, waterfall family + per-surface toggles, reduced motion, language, density, font family/size, line height, UI scale) | `model::Settings` + `persistence` | Settings page (`ui/pages.rs` `SettingsPage`/`AppearanceSettings`) | Settings screen (`screens/settings.rs`, tabbed; the same rows plus the terminal's own) |
| About + the lifecycle action row (Update, Install, Uninstall, Shortcuts, Switch) | `platform::desktop_entry`, `services::{cleaner,updater,release_check,handoff}` | About page (`ui/pages.rs` `AboutPage`) | About screen (`screens/about.rs`) |
| Update center (local offer + remote check, every phase) | `services::release_check` + `services::updater` + `services::release_notes` | `UpdateDialog` (`ui/components.rs`) driven by `UpdateDialogPhase` (`app/mod.rs`) | the modal update page (`screens/update.rs` — `UpdateCenter` + `UpdatePopupPhase`) |
| Install | `platform::desktop_entry::install_desktop_integration` | Install dialog (`ui/components.rs` `InstallDialog`) | Install screen (`screens/install.rs` — the same checkbox family) |
| Uninstall (per-item selection, backup switch) | `services::cleaner` | Uninstall page (`ui/pages.rs` `UninstallPage`) | Uninstall screen (`screens/uninstall.rs`) |
| Find (one index, one matching rule, kind filters) | `search.rs` | Find overlay (`ui/search.rs`, Ctrl+F) | Find screen (`screens/find.rs`, Ctrl+F) |
| Sound (the event registry, the freedesktop catalog, per-event bindings/volumes, the notify bridge) | `services::sound` + the `Settings` sound fields | the Sound island + `SoundCustomizePage` (`ui/pages.rs`, in Appearance) + the pointerdown click shim (`app/mod.rs`) | the Settings screen's Sound rows (master volume, three switches, one row per event with the custom-path editor) + the Enter-click/toggle sounds (`app.rs`, `screens/settings.rs`) |
| Shortcuts reference | `shortcuts.rs` (the one registry) | Shortcuts page (`ui/pages.rs` `ShortcutsPage`, Ctrl+Shift+S) | Shortcuts sub-tab of the About screen |
| Theme / appearance / language chords (Ctrl+←/→, Ctrl+↑/↓, Ctrl+L) | `shortcuts.rs` + `theme/` | WebView key-listener dispatch (`app/mod.rs`) | shared-chord dispatch through `term.rs` `TuiKey` → `theme.rs` adapter |
| Frontend switch (F1, About, Settings — the restart handoff) | `services::handoff` | About switch button + F1 (`app/mod.rs`) | `CoreMsg::SwitchFrontend` (F1, About, the Settings default-interface row) |
| Default interface (the `shared` `default_interface` setting) | `model::Settings` + `persistence` | first-run Requirements screen choice; F1/About write it | Settings screen row (choosing switches immediately) |
| Setup gate (first-run / not-installed) | `services::requirements` (the typed manifest + setup record) | GUI-only automatic first-run Requirements screen (`app/requirements.rs`); explicit `--requirements` reuses it | TUI-side not-installed gate (`tui_setup_answered`) + Setup screen (`screens/setup.rs`); explicit `--requirements` opens `bootstrap.rs` |
| The Showcase — the FIRST tab's live element reference (Blueprint §23.9; a product reads it, deletes it and puts its own home here) | `pages.rs` `AppPage::Home` | `ShowcasePage` (`ui/pages.rs`) — one sample island per element | Showcase screen (`screens/showcase.rs`) — the nested island + six sample rows |
| Page navigation (Ctrl+1…N in sidebar order) | `shortcuts.rs` `sidebar_pages()` (`Home, Settings, About`) | sidebar island (`ui/shell.rs`) | the tabs navigation island (`screens/mod.rs`, generated from the same registry) |
| Non-interactive commands (`--list-themes`, `--version`, `--help`) | `cli.rs` | launcher CLI (pipe-safe, no UI) | launcher CLI |

## Data flow

- **TUI event loop** (`crates/starter-tui/src/app.rs`): crossterm
  `EventStream` + a 250 ms tick + one bounded `mpsc` channel of `CoreMsg` —
  `tokio::select!` never blocks on network, process or filesystem work
  (§22.2). Keyboard-only operation (mouse events are not captured); a repeat
  gate filters key auto-repeat, and plain keys defer to a focused editable
  field. Background answers (update check, download progress, install and
  uninstall runs, the frontend switch) arrive as typed `CoreMsg` variants and
  fold into `AppState`; the render path is pure.
- **GUI event loop** (`crates/starter-gui/src/app/mod.rs`): Dioxus signals
  hold the shell state; the shared settings signal is the single source of
  appearance truth; long work (release check, asset download, install,
  uninstall, the switch handoff) is spawned off the render path and writes
  back into signals — the update center is one phase machine
  (`UpdateDialogPhase`: Hidden → Checking → Available/Offer → Busy/
  Downloading → Installing → Done/Failed).
- **Persistence:** one shared save path for both frontends
  (`persistence::AppPaths` → `~/.config/SakuraSuit/sakura_starter/
  settings.toml`); every write is atomic (temp file + rename, owner-only
  mode); unknown future keys survive round trips. Every setting declares its
  scope (Blueprint §21.6): the appearance family, `default_interface` and the
  update-check schedule are `shared` (a value saved in one frontend is
  exactly what the other reads); `tui_glyph_mode`, the two
  `tui_terminal_background_*` values and `tui_setup_answered` are `tui_only`
  (one canonical editor, owned by the TUI). The shipped model declares no
  `gui_only` field — the window-chrome specifics live in the shared schema
  with the GUI as their canonical editor.
- **The page parking clock:** `pages.rs` owns the 30-second grace
  (`PAGE_PARK_GRACE_SECS` + `page_alive_within`). The TUI's `Schedule` marks
  the active page every tick and product screens gate their automatic
  cadences on `page_alive` — the Starter itself runs no background cadence, so
  the clock is pure infrastructure for products. User-started work is never
  parked.

## Where a new feature belongs

1. domain types and settings fields in `crates/starter-core/src/model/`
   (each new setting declares its scope — `shared` needs both projections);
2. the worker logic in a new `crates/starter-core/src/services/<name>.rs`
   (async, bounded, honest error states — never inside a frontend);
3. the registry entries: an `AppPage` variant in `pages.rs`, the page's place
   in `sidebar_pages()`/`OFFSIDEBAR_PAGES` (`shortcuts.rs`), any new action in
   the one `ShortcutAction`/binding registry, and the `Screen` variant in
   `crates/starter-tui/src/screens/mod.rs`;
4. the GUI projection: the page component in `ui/pages.rs` + the page-map
   entry in `app/mod.rs`;
5. the TUI projection: the screen module in `screens/` + its foot-island
   hints;
6. every new label in BOTH the EN and FA blocks of `i18n.rs` (four
   touchpoints per field: struct field, EN value, FA value, any compose
   helper);
7. Find entries: a new `SearchKind` variant + entries in `search.rs` if the
   capability is discoverable;
8. tests and maps: a Core contract, a GUI source lock in
   `multi_frontend_contracts.rs`, a TUI render test in `tui_render.rs`, an
   interaction flow if the feature is key-driven, a `render_snapshot` view —
   then update this file's parity matrix and the README's capability list.

Never implement a page first and invent Core logic afterward — domain
contracts and failure behaviour are designed before presentation (§23.6).

## GUI/TUI parity testing

The parity batteries (all green, 333 tests total excluding the GUI crate's
in-file suite — see `agent/docs/SESSION_STATE.md` for the latest run):

- `crates/starter-core/tests/family_contracts.rs` (50) — the shared shell's
  contracts: the theme catalogue and resolver, the material system, settings
  validation and scopes, the shortcut registry's uniqueness/physical-code
  resolution, the Find index coverage, the release-source law (the family
  release repository default + the own-assets-only picker, Blueprint
  §23.12), the requirement manifest, the persistence round trips, the
  version/changelog pins.
- `crates/starter-core/tests/multi_frontend_contracts.rs` (16) — the parity
  locks: the About action row order is identical in both frontends, both
  dispatch the one registry, both save through the one settings store, both
  switch through the one handoff service, both update flows route through the
  shared services, both Find indexes come from the one builder, the TUI stays
  the English-only terminal, the launcher names the shipped binaries. These
  read the GUI sources directly, so the GUI's structure is pinned even where
  the GUI crate itself cannot compile (no system GTK stack).
- `crates/starter-tui/tests/tui_render.rs` (25) — every screen and every
  update phase rendered on Ratatui's `TestBackend` at representative sizes:
  the two-island frame contract, the registry-driven navigation row, the
  light-appearance painting constraints, monochrome/ASCII modes, modal
  behaviour.
- `crates/starter-tui/tests/interaction_flow.rs` (13) — real key sequences
  through the event loop against a sandboxed HOME: install confirm/cancel,
  uninstall selection + backup switch, home destinations, `q` vs typing,
  Ctrl+Q, F1 handoff, Ctrl+F overlay, theme chords persisting, the setup
  gate.
- `crates/starter-tui/examples/render_snapshot.rs` —
  `cargo run -p sakura-starter-tui --example render_snapshot -- 118 40`
  prints every screen as plain text for visual review.

## Platform capability register (Blueprint §11.3)

| Capability | Linux implementation/status | Portability boundary / future work |
|---|---|---|
| Desktop integration (entry, icon, shortcut, install/uninstall) | `implemented` — `platform/desktop_entry.rs` + `services/cleaner.rs`; user-owned paths only, nothing written automatically at startup | Windows/macOS installers are future ports (owner approval) |
| Window identity (`app_id`/`WM_CLASS`/`StartupWMClass`) | `implemented` — GUI sets the GTK prgname (`glib::set_prgname`); TUI desktop launches pass `--class`/`--app-id` | per-platform identity adapters on a port |
| Display backend | `implemented` — Wayland-first with X11 fallback (`platform::configure_display_backend`; explicit user `GDK_BACKEND` respected) | n/a (GUI-only concern) |
| Desktop light/dark + reduced-motion preference | `implemented` — gsettings / kreadconfig / kdeglobals probes; defaults Dark / no-preference when unreadable | a Windows/macOS adapter per port |
| System language detection | `implemented` — locale environment (`fa` prefixes → Persian) | n/a |
| Clipboard | `implemented` — wl-copy / xclip / xsel adapter; honest failure notes | platform clipboard adapters on a port |
| Terminal launch (desktop entry → terminal window with the product identity) | `implemented` — `launch_program_in_terminal`, validated argument vectors, never a shell string | a Windows/macOS terminal adapter per port |
| Shared-library fallback chain + probe | `implemented` — `platform/rtld.rs` + `services/libprobe.rs` (bundled loader → system → named-miss `--lib-errors` handoff into the TUI recovery screen) | AppImage-specific behaviour |
| File picker | `implemented` — `rfd` 0.17.2 (xdg-portal) for the install dialog's custom folder | WebView-level on other platforms |
| One-file Windows exe (WebView2 static link) | `not-tested` — the build path exists in `build.sh` + `vendor/webview2-com-sys`, carried over from the reference product and NOT re-verified for the Starter in this environment | re-verify on a Windows host before any claim |

Never infer support from portable Rust source alone.

## Platform notes

- The theme catalogue, resolver and material system are owned by the Core;
  both frontends consume the same resolved tokens (`agent/theming_system.md`
  is the single reference). Shortcuts are owned by the shared registry — the
  central reference is `agent/shortcut.md`; no binding may be invented
  outside the registry.
- Linux is the required target (Blueprint §0.6): Wayland-first GUI with X11
  fallback; TUI over standard terminals and SSH (no display server needed).
- The TUI executable never touches Dioxus; the GUI executable never touches
  Ratatui/raw mode (§21.8).
- Windows is a build path only (see the register and `PLATFORM_SUPPORT.md` —
  nothing is claimed beyond it); macOS is retired. Future ports require
  explicit owner approval; the portability boundaries (Core purity, platform
  adapters) are preserved either way.
- The workspace pins its exact frontend toolkits (`dioxus =0.7.10`,
  `ratatui =0.30.2`, `crossterm =0.29.0`) — upgrades are deliberate,
  workspace-wide decisions, never incidental cleanup.
