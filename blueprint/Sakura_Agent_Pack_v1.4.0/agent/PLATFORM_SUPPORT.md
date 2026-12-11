# Platform support status

Honest status per Blueprint §18.3/§24.5: **never claim a platform test that
was not run.** This file records what was actually built, executed and
measured — where, when, and with which toolchain. "Compiles" is not "runs";
"cross-compiled" is not "tested on the machine"; a package format is a
delivery container, not proof that installation happened.

**Summary for Sakura Starter 0.1.0:**

- **Linux** — the required and tested target: Wayland-first GUI with X11
  fallback, TUI over standard terminals and SSH, AppImage packaging.
- **Windows** — the one-file GUI exe cross-build path exists in `build.sh`
  (WebView2 loader linked statically through the vendored
  `webview2-com-sys` patch). Status: the build path is **carried over from
  the reference product, NOT re-verified for the Starter in this
  environment** — no Windows artifact was built, executed or inspected for
  0.1.0 here.
- **macOS** — **retired** (no artifact; `build.sh` refuses the platform).

## Current verification — 2026-12-06 (0.1.0, the extraction)

- `cargo test --workspace --exclude sakura-starter-gui` — **ALL GREEN, 314
  tests**: starter-core 153 lib + 49 `family_contracts` + 13
  `multi_frontend_contracts`; starter-tui 56 lib + 25 `tui_render` + 13
  `interaction_flow`; starter-launcher 5 (in `src/main.rs`). The GUI crate is
  excluded only because this environment lacks its system libraries (below).
- `cargo run -p sakura-starter-tui --example render_snapshot -- 118 40` —
  renders every TUI screen (the shared shell pages, the three lifecycle
  pages and all update phases) as plain text; run twice, output reviewed.
- `cargo check -p sakura-starter-gui` — attempted and **blocked in the
  `gdk-sys` build script's pkg-config probe**: "The system library
  `gdk-3.0` required by crate `gdk-sys` was not found." This sandbox carries
  glib/gobject/gio/pango/cairo/gdk-pixbuf pkg-config entries and the GTK
  runtime (`libgtk-3.so.0`) but **no GTK3 development files and no
  WebKitGTK at all** — the GUI LINK could not be exercised in the extraction
  sandbox (missing system GTK runtime libs). The GUI crate's compile and
  link are **unverified in this environment**; its structure is pinned
  instead by the source-lock battery in
  `crates/starter-core/tests/multi_frontend_contracts.rs`.
- The TUI build emits one cosmetic dead-code warning
  (`destination_screen` in `crates/starter-tui/src/screens/home.rs`); no
  other warnings.
- No AppImage, Windows exe or lifecycle/PTY run is claimed for 0.1.0 from
  this environment.

## Frontends (0.1.0)

- **GUI (`sakura-starter-gui`)** — Dioxus Desktop 0.7.10. The window stack
  (borderless Sakura chrome with custom controls, floating sidebar island,
  petals waterfall), the Appearance Settings page, the Find overlay, the
  update/install dialogs and the first-run RequirementsScreen bootstrap are
  all present in source and pinned by the parity source-locks; the binary
  itself was NOT compiled or run in this environment (missing system GTK/
  WebKitGTK libraries — see above). On a machine with the GTK3 + WebKitGTK
  4.1 dev stack, `cargo run -p sakura-starter-gui` is the verify command.
- **TUI (`sakura-starter-tui`)** — Ratatui 0.30.2 + Crossterm 0.29.0.
  Verified through the `TestBackend` render battery (every screen, every
  update phase, 80×24 and larger), the key-driven interaction battery
  (sandboxed HOME), and the `render_snapshot` example. English-only
  rendering by design (Blueprint §22.12). Live PTY runs on the declared
  terminal baselines were not part of the extraction round.
- **Launcher (`sakura-starter`)** — dispatch, requirement gates, no-TTY
  behaviour and the non-interactive commands are covered by the launcher's
  unit tests and the Core CLI tests; an interactive desktop-entry launch
  was not exercised in this environment.

## Feature matrix

| Area | Linux | Windows | macOS |
|---|---|---|---|
| GUI shell (both frontends' shared capabilities) | full (source-verified; binary needs the GTK/WebKitGTK runtime) | build path only — see above | not available (retired) |
| TUI shell | full (TestBackend + interaction tests; SSH requires no display server) | not shipped in the Windows artifact (the exe is GUI-only by design) | not available (retired) |
| Theme / material / appearance system | full — pinned by `family_contracts` | same Core source; unverified on Windows | not available (retired) |
| Install / Uninstall / desktop integration | full source implementation (`platform/desktop_entry.rs`, `services/cleaner.rs`); lifecycle runs not repeated for 0.1.0 in this environment | not applicable (no installer in the one-file exe path) | not available (retired) |
| Update center (local offer + remote check) | full logic; the remote check runs live against the family release repository (`cherryCTL/SakuraSmollApps`, Blueprint §23.12 — the shipped default) — a repository without releases of ours answers `NoReleases` honestly; the release-list walk skips sibling products' releases and the asset picker takes only this product's assets (pinned by `family_contracts`) | same Core source; unverified on Windows | not available (retired) |
| First-run Requirements / Setup gate | full (GUI bootstrap + TUI gate/screens) | unverified (GUI binary not built here) | not available (retired) |

Every cell that is not "full" says why and what the user sees instead — an
explanatory state, never a silent hole (Blueprint §21.6).

## Runtime requirements

- **Linux:** the GUI needs the host's WebKitGTK 4.1 and GTK 3 runtime
  libraries (the typed requirement manifest `services/requirements.rs`
  probes `libwebkit2gtk-4.1.so.0` and `libgtk-3.so.0` and names the missing
  one; a missing GUI runtime disables the GUI launch only — the TUI keeps
  working). The clipboard bridge wants `wl-clipboard` or `xclip`
  ("BETTER TO INSTALL"). The TUI needs an interactive terminal (SSH is
  fine). The AppImage bundles its runtime-only libraries and matched loader
  (see `build.md`).
- **Windows:** the one-file exe targets WebView2 — preinstalled on Windows
  10/11, otherwise the Evergreen runtime. No DLL sidecar: the WebView2
  loader links statically through `vendor/webview2-com-sys`. Unverified for
  the Starter (see above).
- **macOS:** none — the platform is retired; nothing is bundled, built or
  claimed.

## Packaging

- `build.sh` (the family's single sanctioned Bash exception, Blueprint
  §10.4.1, documented line-by-line by `build.md`) produces:
  - `--platform appimage` (the default): the combined Linux AppImage —
    launcher + GUI + TUI + assets from one revision; single-frontend
    variants with `--gui` / `--tui`;
  - `--platform windows-exe` (alias `--windows`): the one-file portable
    `SakuraStarter-<version>-windows-x86_64.exe` (GUI alone) — the build
    path carried over from the reference product, NOT re-verified for the
    Starter in this environment.
- All artifacts read the one authoritative version from `Cargo.toml`, and
  the script gates on the matching bilingual `CHANGELOG.md` section.
- macOS: no script, no artifact, no claim — the platform is refused by the
  build.

## Verified here

- Environment: the extraction sandbox at
  `/home/z/my-project/download/sakura-starter`; cargo/rustc per
  `Cargo.toml` (`rust-version = 1.86`, edition 2024); pkg-config 1.8.1.
- Executed: the full test run above, the `render_snapshot` example, the
  GUI `cargo check` attempt, and source-level verification of every claim
  in `README.md` / `ARCHITECTURE.md` / `AGENTS.md`.
- Remains unverified, with the exact command that would verify it:
  - GUI compile/link + runtime: `cargo run -p sakura-starter-gui` on a host
    with the GTK3 + WebKitGTK 4.1 dev stack;
  - the full `cargo test --workspace` (including any GUI-crate tests):
    same host;
  - the Linux AppImage: `./build.sh` (or `./build.sh --no-test --yes`) on a
    Linux host with the dev stack;
  - the Windows one-file exe:
    `./build.sh --platform windows-exe --no-test --yes`, then execution on
    a real Windows machine — neither was done for 0.1.0.

## The honesty rules

- Never describe an unbuilt or untested future target as supported.
- A successful compile proves nothing about runtime; claim only what ran.
- When a fix is verified only at source level (no toolchain in the
  environment), say so here and mark the build unverified.
- Future ports (Windows/macOS) begin only after an explicit owner request
  (Blueprint §0.6) — until then they are design notes, not commitments.
