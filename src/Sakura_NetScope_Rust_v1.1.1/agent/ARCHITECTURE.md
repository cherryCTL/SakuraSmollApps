# Sakura NetScope — Architecture Map

Blueprint: `agent/SAKURA_FAMILY_BLUEPRINT_4.7.0.md` (multi-frontend family
standard). Every agent-facing document lives in `agent/` (Blueprint
§23.11); this map is the code-side companion of `agent/DOCUMENT_MAP.md`.
Sakura NetScope is **one product with one shared Rust Core and two frontends**
(Blueprint §21): a Dioxus Desktop GUI and a Ratatui/Crossterm TUI, started
through one launcher. Domain logic, validation, use cases, persistence and
theme rules are implemented **once** in the Core; the frontends are
presentation and input adapters only. Their product capabilities are 1:1:
the same pages, panels, settings, actions, dialogs, data, validation, Find
index and workflows, with only the presentation and renderer-specific input
mechanics adapted (Blueprint 4.1.0).

```text
sakura-netscope (launcher) ──exec──► sakura-netscope-gui   (Dioxus Desktop 0.7.10)
        │                             sakura-netscope-tui   (Ratatui 0.30.2 + Crossterm 0.29.0)
        └── non-interactive CLI (--once/--diag/--speedtest/…)
                    │
                    ▼
        crates/netscope-core  (no Dioxus, no Ratatui, no Crossterm)
```

## Workspace layout (v0.7.0)

| Crate / path | Owns | Rules of engagement |
|---|---|---|
| `crates/netscope-core` | **the shared Core**: `model/` (Settings+validate, Provider, ScanSnapshot, Traffic), `services/` (scanner, environment, speedtest, traffic, ssh, system_mirrors, diagnostics, cleaner, **requirements** (§21.9 typed manifest, frontend gates, setup record, distro hints), **handoff** (§21.10 `SwitchFrontend` record/context/ack), **configs** (the Configs capability: recursive local scanning, unified content pipeline, dedup, Trash, bounded fetching, preferences/source management), **npvt_cipher/npvt_tables** (legacy NPVT1 container cipher ported from the MIT-licensed reference), **npvt** (NPVT1/NPVTSUB1/NPVO1/NPVS container family: content detection, chunk decryption, strict NPVO1 import, locked NPVS inspection), **npv_profile** (NPV/V2Ray/Xray/sing-box profile flattening + verified share-link builders), **mihomo** (restricted Mihomo/Clash YAML subset + basic node→link adapter), **npvs_unlock** (locked-NPVS payload unlocking), **procmeta** (process metadata for traffic attribution), **usage** (per-socket/per-process data-usage ledger, session accumulation), **sound** (v0.9.77+: the system sound-theme catalog scan + per-event file-based playback + per-event volume/mute, custom audio files), **release_notes** (the embedded bilingual changelog the update popup cuts), **release_check** (§23.12: the family repository release-LIST walk — only releases carrying one of OUR AppID assets count; `updater` (install plans, atomic replace, version-aware plans + the AppImage backup gate)), `persistence/` (SakuraSuit paths via `APP_DIR_KEY`, atomic writes, migrations), `theme/` (24-theme catalogue + resolver + materials), `i18n.rs` (EN/FA catalogue), `shortcuts.rs` (shared action registry + `chord_action_for` physical-code resolver), `pages.rs` (AppPage registry), `search.rs` (shared Find index + matching rule), `cli.rs` (non-interactive commands + `--requirements`), `childmode.rs` (`--ssh-terminal` / `--ssh-server-action` child modes), `platform/` (Linux adapters: desktop entry, terminal launcher, clipboard copy/paste, capabilities, shared icon bytes), `lib.rs` (**the AppID law §23.10**: `APP_ID`/`APP_SLUG`/`APP_DIR_KEY` — every system identity slot derives from these single-sourced constants) | MUST NOT depend on Dioxus, Ratatui, Crossterm, DOM/WebView APIs or terminal escape sequences; one implementation of every product rule |
| `crates/netscope-gui` | the GUI frontend: `app/mod.rs` (shell, scheduler, page composition, **Requirements bootstrap root**, `Switch to TUI` handoff, the update center's check/download/install flow), `ui/` (shell, pages incl. the `Appearance`, `Monitoring` and `VPN` settings categories + the sound-customize page, components, FindingMenu, **`petals.rs`** — the living backdrop: petals + the v0.9.97–108 weather system (rain, snow, settled snowbank, lightning) under the three materials **Default / Aqua / Aero** with the theme-derived weather ink, and the v0.9.98 cat colony), `gui_assets.rs` (the ONE brand icon, bundled-font CSS, window icon), `build.rs` (brand-icon + `@font-face` embedding) | Dioxus Desktop `=0.7.10`; re-exports the Core modules at `crate::` paths so historical `crate::model`/… references keep resolving against the single Core; never imports TUI code |
| `crates/netscope-tui` | the TUI frontend (English copy rendered from the shared bilingual catalogue — the Persian terminal pipeline was retired at v0.9.83): `term.rs` (lifecycle guard, event reader, repeat gate, key decoding onto the shared physical-code vocabulary), `keyboard.rs` (v0.9.91: layout-independent key dispatch — any national layout's keys map onto the same physical vocabulary), `theme.rs` (`TuiThemeAdapter` + colour-capability quantization), `glyphs.rs` (Unicode/ASCII sets), `line.rs` (the RA-007 frame grammar: `box_top`/`box_mid`/`box_row`/`box_bottom`, `kv`, bars, separators), `art.rs` (product tree + privacy grove), `metrics.rs` (`prov_metrics`/`cat_summary`/`internet_state` ports), `dashboard.rs` (main box, GLOBAL/INSIDE panels, mirror boxes, the two-row Sakura NetScope shortcut footer, `compose_frame`), `bootstrap.rs` (explicit `--requirements` and mandatory-runtime recovery screen; automatic first-run setup is GUI-only), `screens/` (details, diagnostics, settings, glossary, about+shortcuts, find, traffic, speedtest, ssh, mirrors, configs, presets (v0.9.84), **the lifecycle pages** — `setup`/`install`/`uninstall`/`update` (v0.9.86–95, each with Cancel & Confirm), `app.rs` (event loop + scheduler + message router + **navigation return stack** + shared-chord dispatch + handoff consumption) | Ratatui `=0.30.2` + Crossterm `=0.29.0` only; never initialises Dioxus/WebView; rendering is deterministic and never performs blocking work (§22.2) |
| `crates/netscope-launcher` | `sakura-netscope` binary: `--gui`/`--tui`/saved-default dispatch, **GUI-only automatic first-run Requirements/Setup and explicit `--requirements`**, frontend requirement gates, non-interactive command routing, no-TTY TUI error / desktop terminal-emulator launch | no domain logic; never embeds both UI runtimes — it `exec`s the selected frontend binary (§21.7) |
| `assets/` (workspace root) | `icon.png` (v0.9.12: the ONE app icon everywhere — window, About brand block, desktop entry, desktop shortcut and AppImage; embedded by the Core build for both frontends, data-URI'd by the GUI build), `main.css` + `custom_fonts/` (GUI), `providers.conf.example` | single source of truth read by both build scripts |
| `tests/` | `netscope-core/tests/` — `family_contracts.rs` (shared contracts), `gui_contracts.rs` (the version-by-version source-structure locks + the law batteries), `multi_frontend_contracts.rs`, `remote_sources.rs` (mock-server pipeline tests); `netscope-tui/tests/tui_render.rs` (TestBackend renders at representative sizes/states) | every behaviour fix adds its contract in the owning crate |
| `build.sh` | one-command release: native / appimage / windows-zip / macos-app; builds launcher + GUI + TUI from one revision | same SemVer across all artifacts |

## Frontend parity matrix (Blueprint §21.6)

| Capability | Owner | GUI | TUI |
|---|---|---|---|
| Provider/site/mirror monitoring | core `services::scanner` | Dashboard page | Dashboard panels + mirror boxes |
| Environment (IPs, VPN, DNS, proxy) | core `services::environment` | Dashboard page | Main box CONNECTION/ROUTING rows |
| Scan groups, intervals, proxy, theme, language | core `model::Settings` | Settings page | Settings screen |
| Speed test + endpoint health | core `services::speedtest` | Speed-test page | Speed-test screen (live progress, cancel) |
| Traffic watch | core `services::traffic` | Traffic page | Traffic screen (filters, pause, info island) |
| SSH connect / service control / history | core `services::ssh` | SSH page | SSH screen (actions, history table, prompt) |
| System mirror testing | core `services::system_mirrors` | Mirrors page | System Mirrors screen |
| Diagnostics | core `services::diagnostics` | Diagnostics page | Diagnostics screen |
| Theme catalogue / resolver | core `theme` | CSS tokens | `TuiThemeAdapter` (truecolor/256/16/mono) |
| Find index + matching | core `search.rs` | FindingMenu overlay (Ctrl+F) | Find view (Ctrl+F) |
| Shortcuts registry | core `shortcuts.rs` | Shortcuts page + WebView bindings | Shortcuts list + shared-chord dispatch through `TuiKey::shared_action` |
| Cross-frontend chords (Ctrl+F/Q/0/,, Ctrl+1…9, Ctrl+C/V, Ctrl+L, Ctrl+←/→/↑/↓, F1 switch-interface, `q` alias) | core `shortcuts.rs` (`chord_action_for`) | WebView listener dispatch | registry-resolved dispatch (F1 via `TuiKey::shared_action`'s no-modifier lookup); `q` quick-quit alias suppressed in text input |
| Esc = back one level / close top layer | per-frontend navigation | Search overlay close → page back | navigation return stack pop (§9.4) |
| Learn/Glossary content | core `i18n.rs` | Glossary page | Glossary screen |
| About / Install / Uninstall / Shortcuts / Learn / **Switch Interface** | core `platform` + `services::cleaner` + `services::handoff` | About page — five actions in the mandated order, `Switch to TUI` hands off safely (session-only) | About screen — four actions (`Install`, `Uninstall`, `Glossary`, `Switch to GUI`); Shortcuts remains on Ctrl+Shift+S/Find; switching is session-only |
| **F1 frontend switch** (v0.8.0) | core `shortcuts.rs` (`SwitchInterface`) + `services::handoff` | F1 dispatches the shared `switch_to_tui` handoff with `persist_default=true` | F1 dispatches `CoreMsg::SwitchFrontend { persist_default: true }`; commits GUI as the saved default and rolls back on failed handoff |
| `Default Interface` setting | core `model::Settings` + persistence | Not exposed as a GUI Settings category; GUI first-run setup and F1 change the saved default | GENERAL group (second) — choosing GUI switches immediately; same setting id, options, save path |
| **Window identity** (v0.8.0) | core `platform::APP_WINDOW_IDENTITY` | GTK prgname → Wayland app_id / X11 WM_CLASS | terminal class flags (`--class`/`--app-id`) on every spawned terminal window |
| GUI-window settings (scale, density, fonts, controls, motion) | core Settings | Settings (Appearance) | Not duplicated in TUI; GUI remains the editor (§22.9) |
| First-run Requirements screen (§21.9) | core `services::requirements` | GUI bootstrap window (`--requirements`) for automatic first-run setup; explicit recovery remains available | No automatic first-run setup; explicit `--requirements` or blocked-runtime recovery can open the TUI bootstrap screen |
| Frontend availability gates | core `services::requirements::frontend_gate` | Run GUI disabled with the missing requirement named | Run TUI disabled with the missing requirement named |
| Safe frontend handoff (§21.10) | core `services::handoff` | `Switch to TUI`: verify → record → terminal launch → wait ack → close | `Switch to GUI`: verify → record → GUI spawn → wait ack → restore terminal → exit |
| `--once`, `--diag`, `--speedtest`, `--write-config`, `--list-themes`, `--requirements` | core `cli.rs` | launcher CLI (pipe-safe, no UI) | launcher CLI |
| Clipboard copy/paste | core `platform` (wl-copy/xclip/xsel) | native WebView paste in fields; Ctrl+C copies the selected row | Ctrl+C copies the selected row/value; Ctrl+V pastes into the focused field |
| ASCII/Unicode glyph mode | shared Settings field `tui_glyph_mode` (TUI-owned) | not exposed | Settings screen + `--ascii` |
| Configs capability (sources, fetch, dedup, Trash) | core `services::configs` | Configs page | Configs screen |
| NPVT containers / profiles / Mihomo | core `services::npvt*` + `npv_profile` + `mihomo` | Configs page (import/inspect/unlock) | Configs screen |
| Proxy prefixes (v0.9.81) | core Settings | VPN settings (chips, edit dialog, default) | — (GUI remains the editor) |
| Sound events (v0.9.77–79) | core `services::sound` | Settings → the sound customize page (per-event file, volume, mute) | — (GUI remains the editor) |
| Presets | core Settings + `pages.rs` | Settings presets | Presets screen (v0.9.84) |
| **Update center** (v0.9.70) | core `services::release_check` + `release_notes` + `updater` | About page — the three-face button, popup, patch list, download+install | Update page (v0.9.87) — the top map, check, patch list, install |
| **Install / Uninstall lifecycle** | core `platform` + `services::cleaner` + `updater` | About page — Install/Uninstall dialogs (v0.9.71 backup-this-version at 0.9.80/108) | `install`/`uninstall` pages (v0.9.93–95, Cancel & Confirm on each) |
| First-run Setup | core `services::requirements` | GUI bootstrap (automatic) | `setup` page as the first-run gate (v0.9.95) |
| Usage ledger (per-process data usage) | core `services::usage` + `procmeta` | Traffic page — the usage chip on the process row | Traffic screen |
| Living backdrop (petals, weather, cats) | GUI `ui/petals.rs` (renderer-owned) | The three materials (Default/Aqua/Aero), rain/snow/lightning, the cat colony | — (GUI-only backdrop, by design) |
| Layout-independent keys (v0.9.91) | core `shortcuts.rs` + TUI `keyboard.rs` | WebView bindings | every national layout maps onto the shared physical vocabulary |

## Data flow (TUI)

- **Event loop:** crossterm `EventStream` + 250 ms tick + one bounded
  `mpsc` channel of `CoreMsg` — `tokio::select!` never blocks on network,
  process or filesystem work (§22.2).
- **Monitor loop:** scheduler tick → `services::scan_providers` task →
  `CoreMsg::ScanDone` → fold into `ScanSnapshot` (results, status history,
  successful RTTs, window cap) → dashboard redraw. Pause gates the tick.
- **Environment:** every `ip_refresh_interval_secs` →
  `collect_environment` → `CoreMsg::EnvDone`.
- **Traffic:** only while the Traffic screen is open (1 s, pausable).
- **Speed test / mirror scan:** on demand with progress messages and a
  cancellation token (§22.11: truthful progress only).
- **SSH:** overview/sessions/keys refresh on entry; connect / service
  actions spawn the same Rust child modes the GUI uses
  (`--ssh-terminal`, `--ssh-server-action`).
- **Theme switching:** `,` `.` `/` gestures (and the Settings screen) call
  the same shared save path as the GUI; the saved slug+appearance is one
  file for both frontends.

## Where a new feature belongs

1. domain types in `crates/netscope-core/src/model/`;
2. worker logic in `crates/netscope-core/src/services/<feature>.rs`
   (async, bounded);
3. typed commands/queries/events through one renderer-neutral API;
4. the GUI projection in `crates/netscope-gui/src/ui/pages.rs` (or a new
   page + `AppPage` arm in core `pages.rs`);
5. the TUI projection in `crates/netscope-tui/src/screens/<feature>.rs`
   (+ a `Screen` arm when it adds a key);
6. every label in `crates/netscope-core/src/i18n.rs` (both languages);
7. contracts: core tests + a GUI source lock + a TUI `TestBackend` render;
8. update this map and the parity matrix.

## The two identity laws (v1.1.0)

- **The AppID law (§23.10).** `crates/netscope-core/src/lib.rs` owns
  `APP_ID` ("netscope"), `APP_SLUG` ("sakura-netscope") and
  `APP_DIR_KEY` ("sakura_netscope") — every system-facing identity slot
  (desktop entry, icon name, window class, `~/.local/bin` command,
  config/data/cache folders, artifact names) derives from them, pinned by
  the in-file coherence test and the v1.1.0 contract battery.
- **The release-source law (§23.12).**
  `crates/netscope-core/src/services/release_check.rs` owns
  `RELEASES_LIST_URL` — the family's ONE shared release repository
  `cherryCTL/SakuraSmollApps` is the DEFAULT update source of every Sakura
  product; a different repository exists only by the owner's assignment
  when the requesting user asks. The check walks the release LIST and only
  a release carrying one of OUR AppID assets is ours — a sibling product's
  release is skipped, never installed, never an error.

## Platform notes

- Linux is the required target (Blueprint §0.6): Wayland-first GUI with X11
  fallback; TUI over the declared terminal baseline and SSH.
- The TUI executable never touches Dioxus; the GUI executable never touches
  Ratatui/raw mode (§21.8). `cargo tree -d` must keep showing exactly one
  crossterm line (0.29.0).
- Windows ships since v0.9.107/108: `./build.sh --windows` cross-compiles
  the portable zip on Linux (llvm-mingw) and the GUI builds as ONE bare
  portable exe with the WebView2 loader linked inside (no DLL, no folder).
  The macOS build was retired at v0.9.108.
- Termux remote servers normally listen on TCP 8022; the NetScope proxy port
  2080 is not an SSH default.

## Product identity assets

- `assets/icon.png` is the ONE app icon (v0.9.12): the window/taskbar icon,
  the in-app About brand block, the desktop-entry and desktop-shortcut
  artwork and the AppImage icon all render this same image. It is embedded by
  the **Core** build script and shared with both frontends
  (`platform::app_icon_bytes`); the GUI build script also embeds it as the
  in-app data URI (`gui_assets::brand_icon_data_uri`). The icon never swaps
  with the light/dark mode — the v0.9.3–0.9.11 appearance-aware
  `assets/icons/light.png` / `dark.png` pair was retired.
- `assets/custom_fonts/` holds the licensed bundled UI fonts (Vazirmatn
  Regular/Bold, OFL). The Core build sets the `embedded_custom_fonts`
  availability flag for the shared settings schema; the GUI build embeds the
  actual `@font-face` CSS.
- New-install controls default to On + Flower on platforms with the
  custom-chrome adapter; macOS retains native decorations until its adapter
  supports safe borderless resize.
