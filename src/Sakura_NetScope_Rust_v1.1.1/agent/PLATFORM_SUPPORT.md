# Platform support status

Honest status per Blueprint §18.3/§24.5: never claim a platform test that was
not run. Linux is the developed and daily-tested target. Windows is
CROSS-COMPILED and packaged since v0.9.107, and since v0.9.108 the artifact
is ONE bare portable exe — the GUI alone, the WebView2 loader linked
statically inside the file, no folder, no zip, no DLL sidecar
(`./build.sh --windows` → `SakuraNetScope-<version>-windows-x86_64.exe` on
the Desktop and in dist/; the build itself is verified in CI-grade
conditions here, but the exe was **not** executed on a real Windows machine
from this environment). The macOS platform is RETIRED as of v0.9.108 — no
.app bundle is built or offered any more («نسخه ی مک هم نیاز نداره»).

## Current fix verification — 2026-12-05 (v0.9.108)

- `cargo test -p sakura-netscope-core` — ALL GREEN (14 + 91 + 28 + 8,
  including the re-cut `aqua_surfaces_stay_translucent_so_the_waterfall_
shows_through` material contract — the v0.9.107 opaque pin is reverted —
  and the updated v0.9.108 version/changelog pins); `cargo test -p
  sakura-netscope-tui` — ALL GREEN (85 + 68, including the NEW
  two-column and scroll diagnostics batteries). The GUI crate's own
  unit tests were skipped this round (no GUI source file changed; the
  crate compiles and links on both targets below).
- The TUI's install → update → uninstall lifecycle was driven END-TO-END
  in a PTY against isolated HOMEs (`scripts/v0108_lifecycle.py`): 27/27
  checks — the install's copy/entry/wrapper/trashed-source, the startup
  update offer's replacement sweep (old copy trashed, entry rebuilt,
  canonical 0.9.108 copy landed) and the uninstall's cleanup.
- The Windows cross build (`./build.sh --platform windows-exe --no-test
  --yes`) produced `SakuraNetScope-0.9.108-windows-x86_64.exe` — ONE bare
  PE32+ file, GUI only: the import table (verified with llvm-mingw's
  objdump) carries NO WebView2Loader.dll — the loader is linked
  statically through the vendored webview2-com-sys patch plus the
  MSVC-compat shim (the /GS cookie, the _Init_thread family, nothrow
  new/delete); runtime execution on Windows itself is not claimed from
  this environment.
- The TUI's install/uninstall/update lifecycle was driven END-TO-END in a
  PTY against isolated HOMEs (`scripts/v0107_lifecycle.py`): 27/27 checks —
  the install's copy/entry/wrapper/trashed-source, the startup update
  offer's replacement sweep (old copy trashed, entry rebuilt, canonical
  0.9.107 copy landed) and the uninstall's cleanup, all on the REAL shared
  backends with real file operations.
- The material fix's visual verification: the resolver's own output (every
  Aqua surface at alpha 1.000) rendered through the faithful shell preview
  (`scripts/preview/build_v0107_preview.py` + Playwright stills) — the
  weather paints only in the gaps between the panels and inside the
  sidebar island, never through or over a panel.

## Historical verification — 2026-11-13

- `cargo test --workspace` could not start: this editing environment has no
  `cargo`, `rustc` or `rustfmt` executable (`cargo: command not found`). No
  compile, test-suite or runtime success is claimed for this patch revision.
- `Cargo.toml` and `Cargo.lock` parse as TOML, and focused source-level checks
  passed for GUI-only first-run setup, F1 default persistence, TUI About's
  session-only intent, Settings rollback, immediate TUI exit after handoff,
  Kitty close-confirmation override and Light-mode surface painting. These
  checks do not replace Rust compilation or the actual test suite.
- Before release, run `cargo fmt --check`, `cargo test --workspace`,
  `cargo build --workspace` and `python scripts/pty_tui_smoke.py` on the
  project's declared Linux runtime/emulator baseline.

## Frontends (v0.7.0)

- **GUI (`sakura-netscope-gui`)** — Dioxus Desktop 0.7.10, unchanged
  window stack from 0.6.0; current v0.9.6 uses Appearance/Monitoring/VPN
  Settings categories (no duplicate General editor), a five-action About row
  with `Switch to TUI`, shared chord dispatch (Ctrl+Q/Ctrl+0/F1), and the GUI
  first-run Requirements/Setup window. Earlier baseline checks were recorded
  before the 2026-11-13 handoff/first-run fixes; this patch revision is marked
  unverified below.
- **TUI (`sakura-netscope-tui`)** — Ratatui 0.30.2 + Crossterm 0.29.0.
  Current v0.9.6 has a four-action About row, General as the second Settings
  group, shared-chord dispatch, and terminal-native renderer tests for both
  appearances. The 2026-11-13 fixes add a Light-surface regression test and
  handoff/Settings contract coverage; this patch revision is marked
  unverified below. PTY smoke tests (start/quit, clean exit with terminal
  restoration, Settings navigation, theme stepping) still need to be run on
  the declared emulator baseline (kitty/GNOME Terminal/foot/SSH).
- **Launcher (`sakura-netscope`)** — current source routes automatic
  first-run Install/Setup to GUI only; explicit `--requirements` and
  mandatory-runtime recovery retain their renderer-aware recovery path. The
  2026-11-13 launcher patch is not compiled in this environment.
- **Requirements bootstrap (Blueprint 4.2.1 §21.9)** — automatic
  first-run setup is GUI-only. The TUI bootstrap screen remains an explicit
  `--requirements`/mandatory-runtime recovery route in an interactive
  terminal; it needs no GUI runtime. The GUI bootstrap window needs the
  WebKitGTK stack like the GUI itself; the no-renderer fallback prints a
  plain-text diagnostic with no escape sequences. Detection probes are
  cheap executable/library lookups — nothing installs packages or runs sudo.

The TUI works over any truecolor/256/16-colour or `NO_COLOR` terminal; its
minimum useful dashboard size is 40×10 cells (Speed Test 64×22, Traffic
58×14, SSH 48×14) with actionable messages below those.

## The English-only terminal (v0.9.83)

The TUI speaks ENGLISH ONLY — the shared `language` preference belongs to
the GUI's bilingual (EN/FA) interface and the terminal ignores it. The
v0.9.13–v0.9.21 Persian terminal pipeline (the app-side shaper, the RTL
mirror, the embedded kitty font pack and the `assets/terminal/` config
snippets) was retired with v0.9.83; the workspace still bundles Vazirmatn
in `assets/custom_fonts/` for the GUI's Persian interface.

## Feature matrix

| Area | Linux | Windows | macOS |
|---|---|---|---|
| Window chrome | Sakura controls (default) / native / both-off; Wayland-first with X11 fallback | Sakura controls (default), borderless + Tao resize handles | native title bar only — Tao lacks safe borderless resize initiation (documented toolkit limitation; the setting stays visible and reports why) |
| Dashboard provider probes | ping/HTTPS/DNS | same, Windows ping flags (`-n -w ms`) | same; macOS BSD ping `-W` is milliseconds (fixed in 0.5.4 — previously every probe timed out) |
| Speed test + endpoint health | full | full (pure HTTP) | full |
| Traffic Watch | full (`ss`/`ip`, iproute2) | not available — explanatory empty state (no `ss` on Windows) | not available — same reason |
| Linux mirrors page | full | hidden from the sidebar by design | hidden from the sidebar by design |
| SSH control | full; interactive connect and SSH service start/stop/boot actions use Rust child modes with inherited terminal streams; key/audit/security-baseline flows still use the legacy terminal task wrapper | OpenSSH client is supported; terminal-backed actions currently need a compatible terminal launcher and may report an unavailable-terminal error | SSH commands use Unix process paths; interactive terminal launch requires an installed supported terminal emulator (the system Terminal.app adapter is not implemented/verified) |
| Network environment panel | full (`ip` routes, tunnel detection via /proc) | partial: public IP + DNS via native engines; route/tunnel rows degrade gracefully | partial: same degradation |
| Install/Uninstall desktop integration | full (explicit checkbox dialog) | reports "needs the AppImage edition" — nothing is written | same |
| i18n (EN/FA, RTL, embedded Vazirmatn) | full | full | full |
| Persistence | XDG `SakuraSuit/sakura_netscope` | `%APPDATA%\SakuraSuit\sakura_netscope` | `~/Library/Application Support/SakuraSuit/sakura_netscope` |

## Runtime requirements

- Linux: WebKitGTK (AppImage bundles nothing extra; system WebKitGTK ≥ the
  distro baseline).
- Windows: WebView2 (preinstalled on Windows 10/11; otherwise the Evergreen
  runtime).
- macOS: WKWebView (part of the OS, 10.15+ per the bundle plist).

## Packaging (`build.sh`)

- `native` — host build (Linux, macOS, Windows Git Bash/MSYS2).
- `appimage` — portable Linux AppImage.
- `windows-zip` — portable zip; cross-compiles from Linux with
  `x86_64-w64-mingw32-gcc` + the `x86_64-pc-windows-gnu` Rust target, or
  builds natively on Windows.
- `macos-app` — `.app` bundle, built on a Mac host.

All artifacts share one SemVer from `Cargo.toml`; the contract test pins the
install-manifest version against `CARGO_PKG_VERSION`.

## Running from source

The workspace is virtual with three co-equal binaries (launcher, GUI, TUI),
so a bare `cargo run` cannot pick one — Cargo has no `default-run` key for
virtual manifests (verified against 1.99), and narrowing `default-members`
to one crate would silently stop root-level `cargo build`/`cargo test` from
covering the whole workspace. Name the binary explicitly:

```text
cargo run --bin sakura-netscope        # launcher: saved default frontend
cargo run --bin sakura-netscope-gui    # the GUI directly
cargo run --bin sakura-netscope-tui    # the TUI directly (needs a real TTY)
```

`./build.sh` remains the blessed path for shippable artifacts: it tests,
builds all three binaries and packages them under one SemVer.

## Verified here

- 0.7.1 (this environment, cargo/rustc 1.99.1): full `cargo test
  --all-targets` runs for `sakura-netscope-core` (124 unit + 46 contract
  tests), `sakura-netscope-tui` (37 unit + 27 renderer tests) and
  `sakura-netscope-launcher` (4 unit tests), repeated under a simulated
  desktop environment (`TERM`/`COLORTERM`/`LANG`/`DISPLAY`/
  `WAYLAND_DISPLAY` set) to confirm no test depends on the host's installed
  runtimes — the 0.7.1 handoff fix was exactly such a dependence. The GUI
  crate still cannot link in this sandbox (no WebKitGTK system packages, no
  root to install them); it stays compile-gated to WebKitGTK hosts.
- Linux: source review of the 0.5.7 Rust child-mode SSH service-action path,
  the 0.5.5 interactive SSH child mode and centred Dropdown changes,
  TOML manifest/lockfile parsing, CSS/source contract checks and archive
  integrity checks. The earlier 0.5.4 animations also had behavioural
  verification (numeric layout checks in a WebView harness). This sandbox has
  no `cargo`, `rustc` or `rustfmt`, so the 0.5.7 Rust code has **not** been
  compiled or executed here; the 0.5.7 patch also fixes the two-argument
  `str::find` call in `family_contracts.rs` that the owner's 0.5.6 `cargo test` log
  identified; the interactive SSH/Termux session must still be
  verified on the owner's Linux machine.
- Windows/macOS: source-level audit of every `cfg` gate, command flag and
  graceful-degradation path (see the matrix); the macOS ping bug found in
  that audit is fixed and contract-tested. Actual execution on real
  Windows/macOS machines is still pending — run `build.sh --release
  --platform windows-zip` / `--platform macos-app` and launch once on each
  target to complete the blueprint §10.3 gate.
