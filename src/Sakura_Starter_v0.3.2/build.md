# Sakura Starter — `build.md`

The complete, official documentation of **`build.sh`** — the ONE release
build script of this project (Blueprint §10.4.1: the family's single
sanctioned Bash exception). This file documents the script as it exists at
**Sakura Starter 0.1.0** (`build.sh`, 1838 lines); line ranges below refer
to that revision. **Pairing rule:** every change to `build.sh` updates this
file in the same delivery, and this file never documents a command the
script does not run. If the two ever disagree, the script wins — and this
file is stale, which is a bug.

The script's own header (lines 1–204) is its first-class documentation and
`./build.sh --help` prints it; this file is the complete explanation the
header summarizes. Two version vocabularies coexist and must not be
confused: the `v0.9.x` labels inside the script's comments are the build
script's own revision history (inherited from the family's script line),
while the PRODUCT version is the single workspace version in `Cargo.toml`
(currently `0.3.2`) — the version the changelog gate enforces and every
artifact filename carries.

The workspace the script builds: four crates, one shared SemVer —
`crates/starter-core` (package `sakura-starter-core`), `crates/starter-gui`
(`sakura-starter-gui`), `crates/starter-tui` (`sakura-starter-tui`),
`crates/starter-launcher` (`sakura-starter-launcher`, binary
`sakura-starter`). The launcher dispatches `--gui`/`--tui` (Blueprint
§21.8); the AppImage carries the launcher plus both frontends by default.

---

## 0. The command surface

```bash
./build.sh                            # bare run: the INTERACTIVE MENU on a
                                      # terminal; without a terminal it stays
                                      # the classic tests -> release ->
                                      # AppImage. Any flag skips the menu.
./build.sh --platform appimage        # the DEFAULT platform: the Linux
                                      # AppImage, built natively on Linux
./build.sh --platform windows-exe     # the ONE-FILE portable Windows exe
                                      # (cross-compiled on Linux, native on
                                      # a Windows host)
./build.sh --windows                  # alias for --platform windows-exe
./build.sh --no-test                  # skip the test run
./build.sh --debug                    # debug-profile build (rarely useful)
./build.sh --release                  # release profile (the default)
./build.sh --yes                      # accept every default, no prompts
                                      # (also: -y)
./build.sh --prune-inventory          # wipe the compile cache and exit
./build.sh --bundle                   # AppImage travel mode: carry the leaf
                                      # libraries + the runtime loader (the
                                      # default)
./build.sh --native                   # AppImage travel mode: this machine
                                      # only, nothing bundled
./build.sh --both                     # frontend variant: launcher + GUI +
                                      # TUI (the default)
./build.sh --gui                      # frontend variant: GUI only
./build.sh --tui                      # frontend variant: TUI only
./build.sh --help                     # print the script's header block
```

Environment overrides (no flag exists for these):

| Variable | Effect |
|---|---|
| `SAKURA_DEV_INV` | where the dev inventory lives (default: `/home/SakuraDevInv`, fallback `$HOME/SakuraDevInv`) |
| `SAKURA_DESKTOP_DIR` | where artifacts land (default `~/Desktop`, fallback `$HOME`) |
| `APPIMAGE_ARCH` | force the AppImage architecture label (`x86_64`/`aarch64`; anything else folds to `x86_64`) |
| `SAKURA_DEV_INV_MAX_GB` | the inventory budget threshold (default 12) |
| `SAKURA_VENDOR_LIBS` | set to `1` to harvest bundled libraries back into `vendor/appimage-libs/` |

The three axes a run chooses: **platform** (`appimage` | `windows-exe`),
**travel mode** (`bundle` | `native` — AppImage only), **frontend variant**
(`both` | `gui` | `tui` — the Windows artifact is always GUI-only). The
retired macOS platform is refused everywhere (`--macos` and
`--platform macos-app` both exit 1 with an honest message); the
`windows-zip` spelling folds onto `windows-exe` for muscle memory.

What a successful run produces:

- `SakuraStarter-<version>-<arch>[-native][-gui|-tui].AppImage` on the
  Desktop and in `./dist/` (AppImage platform; the complete bundle-mode
  build keeps the plain name `SakuraStarter-<version>-<arch>.AppImage`);
- `SakuraStarter-<version>-windows-x86_64.exe` on the Desktop and in
  `./dist/` (windows-exe platform) — one bare GUI-only exe, no zip, no
  folder, no DLL sidecar;
- a sha256 line for every delivered artifact;
- the inventory budget report.

---

# Part 1 — The script, command by command

Every command group below states: what it does, why it exists, its inputs
and outputs, what it depends on, what happens when it fails, and whether
re-running it is safe.

## 1.1 The header contract block — lines 1–204

A large comment block — pure documentation, zero execution. It records the
script's own contract and history: the platform picker (v0.9.108: the
Windows artifact became ONE bare GUI-only `.exe`, the macOS platform
retired), the SakuraDevInv inventory layout (crates / target / tools; the
self-pruning story), every flag with its meaning, the tool shed and
runtime-shed stories, the Windows cross-compile notes (llvm-mingw, the
statically linked WebView2 loader), the frontend variants and build modes,
the interactive-menu policy, the self-check policy, and the asset checks.
**Why:** `--help` prints exactly this block (see 1.5), so the header IS
the user manual; it must grow with the script or `--help` silently lies.
**Re-runs:** documentation only.

## 1.2 Strict mode and project-root resolution — lines 205–215

```bash
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]:-$0}")" && pwd)"
SCRIPT_PATH=…(made absolute)…
cd "$ROOT"
```

- `set -euo pipefail` — any failing command, any unset variable, any
  mid-pipe failure aborts the build immediately. This is the script's
  spine; every later "if"-vs-"&&" subtlety exists because of it.
- `ROOT` — the script's own directory, resolved absolute. Everything
  relative (`assets/`, `Cargo.toml`, `CHANGELOG.md`, `dist/`, `vendor/`)
  resolves against the project root no matter where the script is invoked
  from.
- `SCRIPT_PATH` is kept separately because `$0` stops resolving after the
  `cd` below when the script was invoked through a relative path — and
  `--help` (1.5) must still find the file to print.
- `cd "$ROOT"` — pins the working directory to the project root.
- **Fails:** only if the directory vanished. **Re-runs:** safe.

## 1.3 Configuration defaults — lines 217–235

Seven plain variables: `PROFILE="release"`, `ASSUME_YES="no"`,
`RUN_TESTS="yes"`, `PRUNE_INVENTORY="no"`, `PLATFORM_CHOICE="appimage"`
(the platform picker; macOS retired), `BUILD_MODE="bundle"`,
`FRONTEND_VARIANT="both"`. Every flag in 1.5 overrides exactly one of
these; the interactive menu may rewrite them; nothing else touches them.
**Re-runs:** safe — the defaults are re-established on every run.

## 1.4 Output and question helpers — lines 237–268

- `say` — one line to stdout (progress reports).
- `err` — one line to stderr (failures and warnings).
- `ask <prompt> <default>` — a yes/no-style question; prints the chosen
  answer. Under `--yes` (or a closed stdin) it prints the default without
  reading; otherwise reads one line, empty answer = default.
- `ask_choice <prompt> <default> <valid…>` — the numbered-menu question:
  re-asks on junk input, Enter or closed stdin takes the default, and it
  NEVER consults `ASSUME_YES` — the menu only ever appears when no flag
  was passed in the first place.
- **Fails:** never (reads are guarded). **Re-runs:** safe.

## 1.5 Flag parsing — lines 270–312

`ORIG_ARGC="$#"` remembers how many flags came in (zero flags + a real
terminal = the interactive menu). The `while`/`case` loop consumes:

| Flag | Effect |
|---|---|
| `--release` / `--debug` | set `PROFILE` |
| `--yes` / `-y` | accept every default, no prompts |
| `--no-test` | skip the test run |
| `--prune-inventory` | wipe the compile cache and exit (1.18) |
| `--platform <v>` / `--platform=<v>` | set the platform (value required — a missing value is an error) |
| `--windows` | alias for `--platform windows-exe` |
| `--macos` | refused: the macOS platform is retired |
| `--bundle` / `--native` | set the travel mode |
| `--both` / `--gui` / `--tui` | set the frontend variant |
| `--help` / `-h` | print the header block (lines 2 through the `set -euo pipefail` line, the `set` line itself dropped, comment markers stripped) and exit 0 |
| anything else | `Unknown option` → exit 1 |

- **Why:** any flag at all bypasses the interactive menu — scripts, CI and
  muscle memory keep the classic behaviour; a bare `./build.sh` on a
  terminal asks.
- **Fails:** unknown flag or `--platform` without a value → immediate
  exit 1. **Re-runs:** safe (parsing has no side effects).

## 1.6 Platform value validation — lines 314–324

A second `case` over `PLATFORM_CHOICE` — kept OUTSIDE the flag arms so
both `--platform` spellings share one validator. `appimage` and
`windows-exe` pass; the retired `windows-zip` spelling folds onto
`windows-exe` for muscle memory; `macos-app` is refused with its own
message; anything else is an error. **Fails:** exit 1 on an unknown
platform. **Re-runs:** safe.

## 1.7 The banner — lines 326–329

Prints the box title ("Sakura Starter — the one build script") and the
chosen platform. Pure output.

## 1.8 The interactive menu (bare runs) — lines 331–459

Entered only when `ORIG_ARGC == 0` AND stdin is a terminal AND not
`--yes`. Questions, in order:

1. **Platform** (asked first): 1) Linux AppImage (default),
   2) Windows exe.
2. **Travel mode** (AppImage only; Native is the menu default so the
   daily ritual is Enter-Enter-Enter; the flag-driven path keeps the
   historical bundle default): 1) Native (this machine), 2) Portable
   bundle (any x86_64 Linux), 3) clean the build cache (same as
   `--prune-inventory`), q) quit — quit exits 0 having built and touched
   nothing.
3. **Build profile**: release (default) / debug.
4. **Frontend variant** (AppImage only): both (default) / gui / tui.
5. **Test suite**: yes (default) / no.

A Windows run is never asked the AppImage's questions — its artifact is
the GUI alone, one bare exe, by design. Choosing the cache-clean entry
skips the follow-up questions (there is nothing to configure). The menu
closes with a one-line plan summary that speaks the platform ("WINDOWS
exe (one bare .exe, GUI only)", "NATIVE/PORTABLE AppImage … GUI + TUI |
GUI only | TUI only"). **Fails:** never (junk answers re-ask).
**Re-runs:** safe — the menu is pure configuration.

## 1.9 Plan banners — lines 461–483

Prints the travel-mode truth (bundle vs native) for AppImage runs, and the
frontend-variant truth for every run. A `windows-exe` platform FORCES
`FRONTEND_VARIANT="gui"` here — whatever variant flag came in, the Windows
build compiles exactly the graphical interface; the launcher and the TUI
binary are not compiled. **Re-runs:** safe.

## 1.10 Toolchain preflight — lines 485–487

`command -v cargo` and `command -v rustc` must both succeed, else the
build exits 1 with the rustup hint. **Why first:** nothing else can run
without them. **Re-runs:** safe.

## 1.11 Host-OS gate — lines 489–508

`OS="$(uname -s)"`. The AppImage platform requires a Linux host; the
Windows exe builds natively on Windows/MSYS/Cygwin hosts and
cross-compiles on Linux; any other host is an error. Prints
`Host platform: <OS> · target platform: <platform>`. **Fails:** exit 1 on
the wrong host for the chosen platform. **Re-runs:** safe.

## 1.12 Linux desktop-library probe — lines 510–579

Runs only when `pkg-config` exists AND the variant is not `tui` AND the
platform is `appimage` (a TUI-only build compiles nothing graphical; a
Windows cross build never compiles against the host's GTK/WebKit —
headless machines stay valid windows-exe builders, and the script says so
explicitly on that path).

- `pkg-config --exists gtk+-3.0 webkit2gtk-4.1` — the GUI stack the
  Dioxus WebView build needs.
- **libxdo is validated by its real files, not pkg-config**: Debian's
  `libxdo-dev` ships no `.pc`. The probe searches `/usr/lib`, `/lib`, the
  multiarch dir `/usr/lib/$(uname -m)-linux-gnu`, `/usr/lib64`, plus
  `LIBRARY_PATH`/`LD_LIBRARY_PATH` for `libxdo.so*`, and `/usr/include`
  plus `CPATH` for `xdo.h` (the multiarch dir keeps Debian-family machines
  with the package duly installed from being refused).
- Missing modules → a per-distro install command (Arch/EndeavourOS/Manjaro,
  Debian/Ubuntu/Mint/Pop, Fedora, generic — read from `/etc/os-release`)
  and exit 1.
- No `pkg-config` at all → a warning and the check is skipped (a TUI-only
  or windows-exe run gets its own explicit "preflight is skipped" note).

**Fails:** exit 1 listing exactly what is missing and how to install it.
**Re-runs:** safe.

## 1.13 The glibc read and the loader notes — lines 581–629

`HOST_GLIBC` is parsed from a CAPTURED `ldd --version` string — never a
pipe into `head`. **Why:** under `set -euo pipefail`, `ldd | head` was a
SIGPIPE lottery (roughly 1 run in 5, `ldd` dies with 141, the assignment
fails, the script dies silently right after "Host platform") — the fix
that established the rule; the same discipline applies to the Cargo.toml
and rustc version reads and the changelog gate.

The note that follows is mode-honest: a BUNDLE build prints that this
machine's glibc rides along in `usr/lib/rtld` so the AppImage runs on
older-glibc hosts (Mint 21/22, Ubuntu 22.04/24.04, Debian 12), with
webkit2gtk and host tools staying system-provided; a NATIVE build prints
that the system's own loader launches the payload; a Windows run says
nothing (no bundled-loader dimension). **Re-runs:** safe.

## 1.14 Smart asset checks — lines 631–688

- **Icon** — `assets/icon.png` present → confirmed (embedded by
  `build.rs`; the AppImage carries it). Missing → the build ASKS whether
  to continue with the system default icon (default answer `n` = abort
  with the fix hint; the abort exits 0); under `--yes` it continues.
- `mkdir -p assets` ensures the location exists; a stale `assets/icons/`
  pair folder (the retired light/dark icon pair, pre-v0.9.12) is removed
  to keep the tree tidy.
- **Fonts** — every `*.ttf|*.otf|*.woff|*.woff2` in `assets/custom_fonts/`
  is listed as the bundled family "Sakura Custom Font" (Persian UI text
  renders with these on systems without Persian fonts; Vazirmatn is the
  expected content). None found → the build asks (default `y` = continue
  without bundled fonts; the abort path exits 0).
- The artifact line speaks the chosen platform ("the ONE-FILE Windows exe
  (GUI only …)" vs "AppImage").

**Fails:** only by explicit user choice (the abort paths). **Re-runs:**
safe.

## 1.15 The SakuraDevInv inventory — lines 690–712

One folder OUTSIDE the project carries everything a build downloads or
produces: `SAKURA_DEV_INV` overrides everything; otherwise
`/home/SakuraDevInv` when creatable and writable; otherwise
`$HOME/SakuraDevInv` with an explanatory note. Then:

```bash
export CARGO_HOME="$DEV_INV/cargo"          # crates download here, never into the project
export CARGO_TARGET_DIR="$DEV_INV/target"   # compilation artifacts land here
```

**Why:** the project folder stays clean — replacing a source zip never
erases a build cache, and every Sakura build on the machine reuses the one
inventory (crates, target, tools). **Fails:** exit 1 when the inventory
cannot be created. **Re-runs:** safe — the same inventory is reused by
every build.

## 1.16 Lockfile ensure and the version read — lines 714–725

- No `Cargo.lock` → `cargo generate-lockfile` resolves dependencies once.
- `VERSION` is read from `Cargo.toml` with a pipe-free `sed` (first
  `version = "…"` line — the workspace version). Empty → exit 1.

**Why pipe-free:** the SIGPIPE lesson of 1.13, applied to the next file
that could grow a second match. **Re-runs:** safe.

## 1.17 The CHANGELOG GATE — lines 727–740

`CHANGELOG_HEAD` is the version of the FIRST `## ` heading of
`CHANGELOG.md` (the second whitespace-separated field), read with a single
pipe-free `awk`. If it does not equal `VERSION`, the build FAILS with the
pointer to AGENTS.md's changelog rule.

**Why this exists:** the update popup's "what's new" list is cut from
`CHANGELOG.md` at build time (`release_notes.rs` in `starter-core` embeds
the file into the binary) — a release whose changelog does not open with
its own version's bilingual section ships a popup showing the PREVIOUS
version's notes. The gate turns that AGENTS.md rule into a mechanical
precondition: **no changelog section, no build.** At the time of writing
the workspace version is `0.1.0` and `CHANGELOG.md` opens with
`## 0.1.0 (پایهٔ ساکورا | Sakura Starter)` — field two is `0.1.0`, and the
gate passes. **Fails:** exit 1 on mismatch. **Re-runs:** safe (pure read).

## 1.18 The generation gate prep and `--prune-inventory` — lines 742–767

- `RUSTC_ID` (captured `rustc --version`, falling back to
  `unknown-rustc`), `LOCK_SHA` (sha256 of `Cargo.lock`) and `VERSION`
  compose `GEN_KEY`; the marker files live inside the inventory's target
  dir (`.sakura-generation`, `.sakura-lock-snapshot`).
- `--prune-inventory` → `rm -rf` the whole target dir and the markers,
  report, `exit 0`. The crate cache and the tool shed stay — nothing
  re-downloads; the next build recompiles once.
- Position in the run: the prune exit happens AFTER the toolchain/host
  preflights, the asset checks and the changelog gate — a cache wipe is a
  build-shaped run that stops at the wipe, so a tree whose changelog is
  behind its version cannot even prune without fixing that first.

**Why:** cargo never garbage-collects its target dir — a version bump or
lockfile drift orphans the previous artifact generation, and ten delivered
releases of the ancestor product piled about 50 GB into the inventory.
**Re-runs:** safe.

## 1.19 Architecture — lines 769–770

`ARCH` comes from `APPIMAGE_ARCH` or `uname -m`; only `x86_64`/`aarch64`
are kept, anything else folds to `x86_64`.

## 1.20 Tool shed, first half — appimagetool (AppImage builds only) — lines 772–854

Everything from here to line 968 runs only for
`PLATFORM_CHOICE == appimage` (the Windows cross toolchain has its own
ensure, next to the compile step, so a windows-exe build on a network-less
machine with a warm cache downloads nothing at all).

- `TOOLS_DIR="$DEV_INV/tools"`; the old v0.9.14 location
  (`SakuraDevInv/appimagetool/`) is ADOPTED into the shed, never
  re-fetched.
- `tool_is_valid` — a usable cached appimagetool is executable, non-empty,
  over 100 KB, and starts with the ELF magic `7f 45 4c 46`.
- Cached and valid → reused with a message (zero network).
- Not cached → ONE bounded download (`curl -fL`, https only, 15 s connect,
  120 s max, 2 retries) into a `.part` file → `chmod +x` → verify ELF (a
  hijacked 200-answer is NOT a tool) → atomic `mv` into the shed.
- Download unusable → fall back to a system `appimagetool` on PATH; none →
  exit 1 with the fix hint.

**Why EARLY:** the field report proved the old placement wrong — the
download used to run at the very END of the build, so a first run that
failed before packaging never cached the tool and the next network-less
run had nothing. Ensuring it FIRST means one networked run caches it for
every run after. **Fails:** exit 1 only when nothing can secure the tool.
**Re-runs:** safe — cached forever after the first success.

## 1.21 Tool shed, second half — the AppImage type-2 runtime — lines 856–966

`appimagetool` was only half the story: at the very end it also fetches
the type-2 AppImage RUNTIME from GitHub — the field report's builds all
died on that line AFTER tests and compile had passed. The runtime now
rides the SAME shed contract:

- `runtime_is_valid` — the same size/ELF contract.
- `looks_type2` — ELF magic plus the `0x41 0x49 0x02 0x00` marker at
  offset 8 (a runtime DONOR candidate).
- `runtime_extract_from` — a type-2 AppImage is runtime bytes + squashfs,
  so everything before the `hsqs` squashfs magic IS a working runtime;
  the extraction copies those bytes and verifies them.
- Sources, in order: (1) a valid cached runtime (zero network);
  (2) ONE bounded download from the type2-runtime continuous release
  (15 s connect, 90 s max, 2 retries); (3) OFFLINE RECOVERY — any type-2
  AppImage on this machine donates its runtime (the shed's own
  appimagetool, `SAKURA_DESKTOP_DIR` (default `~/Desktop`),
  `~/Applications`, `~/AppImages`, `~/Downloads`, the project folder —
  newest donor first by mtime).
- None of the three → exit 1 with the manual download URL and the exact
  shed path to place it.

The packaging step later passes `--runtime-file` so appimagetool NEVER
touches the network. **Re-runs:** safe — cached forever.

## 1.22 The generation gate's pruning logic — lines 970–1028

`lock_pkg_lines` — an `awk` that extracts "name version" pairs from every
`[[package]]` section of a Cargo.lock, sorted unique. Then:

- Marker matches `GEN_KEY` → incremental build, nothing stale to prune.
- No comparable generation on record (first bounded build), a missing
  lock snapshot, or the rustc id changed → one full `cargo clean`
  (reclaims every piled generation at once; runs exactly once per
  toolchain).
- Workspace version changed → `cargo clean --workspace` (our crates'
  generations; the dependency cache stays).
- `Cargo.lock` drifted → SURGICAL clean: `cargo clean -p` for each
  package whose version changed or entered (falling back to a direct
  `rm -rf` of its build dirs), plus direct `rm -rf` of the build dirs of
  packages that left the lockfile. The workspace's own crates are
  excluded from both lists by the `^(sakura-)?starter-` name filter —
  they are already covered by the `--workspace` clean. Untouched
  dependencies keep their compile cache, so same-version rebuilds stay
  incremental.
- The fresh generation marker and a copy of the current `Cargo.lock` are
  then recorded.

**Re-runs:** safe and intentionally incremental.

## 1.23 Free-disk preflight — lines 1030–1038

`df -Pm` on the inventory; under 5000 MB free → a loud warning (a full
test+release build transiently needs several GB; running out mid-compile
is the classic `ld: bus error`). Warning only — the user decides.
**Re-runs:** safe.

## 1.24 Tests — lines 1040–1059

`RUN_TESTS=yes` → `cargo test --locked --all-targets`, with the package
set following the variant: `both` → `--workspace`; `gui` →
`-p sakura-starter-core -p sakura-starter-gui`; `tui` →
`-p sakura-starter-core -p sakura-starter-tui`. **Why:** the contract
batteries pin the COMPLETE product, so tests always run in the full
variant regardless of the packaging choice — but a TUI-only build on a
headless machine may not even be able to compile the GUI crate's tests,
and a GUI-only build has no reason to demand the TUI's. **Fails:** any
test failure aborts the build (the release does not ship over a red
battery). **Re-runs:** safe.

## 1.25 The Windows cross-toolchain ensure — lines 1061–1170

Definitions: the `x86_64-pc-windows-gnu` triple, the pinned llvm-mingw
`20261104` release (`llvm-mingw-20261104-ucrt-ubuntu-22.04-x86_64.tar.xz`
from the mstorsjo/llvm-mingw releases), the shed's tools dir.
`ensure_windows_cross_toolchain` resolves, in order:

1. **The Rust target** — `rustup target add` (a no-op when installed; no
   rustup → assume the toolchain carries it and let the compile fail with
   its own clear message).
2. **The C toolchain** — a SYSTEM `x86_64-w64-mingw32-gcc` wins (exported
   as the cargo linker; nothing downloads). Otherwise llvm-mingw is
   fetched ONCE into the shed: bounded `.part` download (15 s connect,
   600 s max, 2 retries) → extract → prune the architectures this project
   never builds (aarch64/armv7/i686, about 700 MB) → verify the compiler
   actually runs.
3. **The gcc-compat pair** — rustc's windows-gnu link line asks for
   `-lgcc`/`-lgcc_eh`, which real mingw ships but a clang toolchain does
   not: `libgcc.a` ← compiler-rt's builtins
   (`libclang_rt.builtins-x86_64.a`), `libgcc_eh.a` ← mingw-w64's
   libunwind (Rust's own unwinder rides in the sysroot rlibs; the pair
   only satisfies the `-l` resolution, and the bundle's `llvm-ar` must be
   present). A previously built pair in the shed is reused as-is.

Finally the environment: the mingw `bin` rides FIRST on `PATH` (so cc-rs,
rustc's dlltool and the linker all resolve), the linker is the mingw gcc
driver, and `RUSTFLAGS` gains `-L native=` the compat dir. **Fails:**
exit 1 at each step with the alternative install command (Debian/Ubuntu,
Arch and Fedora mingw-w64 packages are all named). **Re-runs:** safe —
every piece is cached in the shed.

## 1.26 The WebView2 static shim — lines 1172–1202

`ensure_webview2_static_shim` (Windows builds only):

- Copies the vendored `webview2-com-sys` `WebView2LoaderStatic.lib` into
  the shed (`$DEV_INV/tools/webview2-static`) as
  `libWebView2LoaderStatic.a` — lld resolves `NAME.lib` directly, but a
  SYSTEM mingw's GNU ld only tries the `lib*.a`/`*.a` spellings, so the
  twin exists for exactly that. The vendored crate itself is selected by
  `Cargo.toml`'s `[patch.crates-io]` entry.
- Compiles `vendor/msvcrt-compat/msvcrt_compat.c` with whichever mingw C
  compiler is in play (the shed's clang or the system gcc) →
  `msvcrt_compat.o` — the handful of MSVC CRT helpers mingw does not ship
  (the `/GS` cookie, the `_Init_thread` thread-safe-static family, the
  nothrow new/delete pair).

**Why:** the single-file Windows exe — the WebView2 loader links
STATICALLY, so no DLL sidecar rides beside the artifact. **Fails:** exit 1
if the shim does not compile. **Re-runs:** safe (one copy, one object,
reused).

## 1.27 The compile — lines 1204–1273

- `BUILD_ARGS` per profile; `BINS`/`BUILD_BINS` per variant — `both`: the
  launcher (`sakura-starter`) + GUI (`sakura-starter-gui`) + TUI
  (`sakura-starter-tui`) (the complete app; §21.8 `--gui`/`--tui`
  dispatch); `gui`: launcher + GUI; `tui`: launcher + TUI;
  **windows-exe: the GUI alone, always**.
- A Windows build on a Linux host cross-compiles: the toolchain ensure +
  the WebView2 shim run first, `--target x86_64-pc-windows-gnu` rides the
  cargo invocation, `EXE_SUFFIX=".exe"`, and `RUSTFLAGS` gains the
  webview2-static `-L` plus the `msvcrt_compat.o` link-arg (appended
  after whatever the toolchain ensure already exported). On a Windows
  host (MSYS/Cygwin/Windows) it compiles natively with `EXE_SUFFIX=".exe"`
  and no cross machinery at all.
- `SAKURA_VARIANT="$FRONTEND_VARIANT"` rides the invocation as an
  environment variable — every crate's `build.rs` emits the matching
  compile-time cfg (the About switch button and the F1 chord compile OUT
  of single-frontend builds; an unset value keeps the historical full
  build).
- `cargo build --locked …` — `--locked` refuses a lockfile drift.
- `BINDIR` resolves `release`/`debug`, one target-triple dir deeper for
  cross builds. Every expected binary is then verified to EXIST, and its
  path + size is printed.

**Fails:** a compile error, or a missing expected binary → exit 1.
**Re-runs:** incremental (the generation gate keeps it honest).

## 1.28 The Windows exe delivery — lines 1275–1339

Windows builds deliver ONE bare exe and jump straight to the budget
report:

- The desktop dir (`SAKURA_DESKTOP_DIR`, default `~/Desktop`, fallback
  `$HOME`).
- **The single-file PROOF** — a byte-scan of the exe for the
  NUL-terminated ASCII string `WebView2Loader.dll` (the form an import
  table entry takes; tried with `rg -a`, then `grep -aP`, then a small
  inline `python3` — it cannot false-positive on the embedded changelog
  text because those strings are never NUL-terminated). Found → the
  static link did NOT take: the build DEGRADES LOUDLY (warning) and copies
  the vendored `WebView2Loader.dll` beside the exe so the app still runs.
  Not found → the static link is confirmed, no sidecar.
- The exe is copied to the Desktop and `./dist/` as
  `SakuraStarter-<version>-windows-x86_64.exe` (the architecture is part
  of the name by contract — the cross target is x86_64), and its sha256
  is printed.

**Re-runs:** safe (plain copies).

## 1.29 AppImage staging — lines 1342–1377

- The desktop dir with the `$HOME` fallback.
- `STAGE="$DEV_INV/appimage-staging"` — a FIXED folder inside the
  inventory, `rm -rf`'d before the build and trap-cleaned on EXIT **and**
  on INT/TERM with exit 130 (Ctrl-C cleans too — the old `mktemp -d`
  staging leaked one full ~100 MB AppDir per build into `/tmp`, forever).
- `APPDIR="$STAGE/SakuraStarter.AppDir"`; `usr/bin` is created and every
  built binary is copied in (a single-frontend variant copies just its
  own pair — the unbuilt binary cannot ride along).

## 1.30 The leaf-library bundling (BUNDLE mode) — lines 1379–1487

- `BUNDLE_LIB_PATTERNS=("libxdo.so.*" "libssl.so.*" "libcrypto.so.*"
  "libz.so.*")` — the small, always-safe leaf libraries. The heavyweights
  (gtk, webkit2gtk) stay system-provided by design. Extend the allowlist
  only when a field report names a new dying library.
- `bundle_needed_libs` — `ldd` over a binary/library; the `awk` keeps the
  loader-resolved paths that match the allowlist; `copy_bundle_lib` copies
  once (dedup by basename) and reports.
- NATIVE mode skips everything ("the system provides every library").
- `vendor/appimage-libs/*.so*` — the PROJECT-CARRIED set — is copied in
  VERBATIM first (a library harvested once travels with the project, so
  later builds embed it even on a machine whose package layout changed).
- Then every AppDir binary is walked, and ONE recursion deep into the
  bundled libraries themselves (libcrypto wants libz on many stacks), so
  the bundle is self-contained at the leaf level.

**Why (field reports from the family line):** AppImages died on machines
without `libxdo.so.4` (enters through muda, the tray backend), and on
Mint-era stacks without `libssl.so.4`/`libcrypto.so.4` (enter through
tungstenite's native-tls; sonames differ per stack). **Re-runs:** safe —
staging is wiped fresh every run.

## 1.31 The bundled runtime loader (rtld) harvest — lines 1489–1574

BUNDLE mode only (native wants the host's loader — that is the point of
native):

- `readelf -l` reads each binary's program interpreter
  (`Requesting program interpreter: …`) — captured, pipe-tolerant, `if`
  (not `&&`) so a bin without an interpreter cannot end the loop non-zero
  under `set -e`. No `readelf` → warning + the host-loader fallback. An
  unreadable interpreter → the bundled loader is skipped with a warning.
- The interpreter and its MATCHED glibc family (`libc.so.6`, `libm.so.6`,
  `libgcc_s.so.1`, `libpthread.so.0`, `libdl.so.2`, `librt.so.1`,
  `libresolv.so.2`, `libutil.so.1`, `libanl.so.1`) are harvested from the
  SAME machine that compiled the payload (loader and libc must stay a
  matched pair) into `usr/lib/rtld/`.
- Best-effort dlopen companions from the loader's own directory
  (`libgcc_s.so.1`, `libnss_files.so.2`, `libnss_dns.so.2` — merged into
  libc on modern glibc; copying is skipped silently when absent).
- `APPINTERP_BASENAME` is defined once, for the AppRun heredoc and the
  self-check.

**Why (the GLIBC_2.43 report):** `libm.so.6: version GLIBC_2.43 not
found` is the one failure no `LD_LIBRARY_PATH` can fix — the HOST's
loader rejects the binary. The AppRun will exec the payload THROUGH the
bundled loader with `--library-path`, so the payload never touches the
host's `ld.so`/libc. **Re-runs:** safe (staging is fresh).

## 1.32 The vendor harvest — lines 1576–1589

With `SAKURA_VENDOR_LIBS=1` (and bundle mode), every library file just
bundled into `usr/lib` is copied back into `vendor/appimage-libs/` — the
project folder carries the exact sonames the binaries link
(version-locked by construction), and future builds embed them without
depending on this machine's package layout. The `usr/lib/rtld` glibc set
is never harvested (the walk is files-only, and a glibc on
`LD_LIBRARY_PATH` would poison host children).

## 1.33 Icon, desktop entry and AppRun — lines 1591–1681

- **Icon** — `assets/icon.png` → `AppDir/sakura-starter.png`; the
  `.ico`/`icon` legacy fallbacks; else the embedded base64 fallback
  flower (the ONE-icon policy: `assets/icon.png` is the product artwork
  everywhere).
- **Desktop entry** (`sakura-starter.desktop`) — `Name=Sakura Starter`,
  `GenericName=Application Base`, `Comment=The Sakura family's shared
  application base`, `Exec=sakura-starter`, `Icon=sakura-starter`,
  `Categories=Development;Utility;`,
  `StartupWMClass=sakura-starter`. The TUI variant writes
  `Terminal=true` and a "(terminal interface)" comment (a terminal
  product launches inside a terminal emulator); the complete and GUI-only
  builds write the ordinary window entry (`Terminal=false`).
  v0.2.0 note (the AppID law, Blueprint §23.10): every literal
  `sakura-starter` the script writes is the AppID derivation — the
  Core's `APP_SLUG` (`sakura-<APP_ID>`, the product name's second
  word). A renaming product re-cuts these names together with the Core
  constants; the AppID coherence contract test fails until every slot
  agrees, and this script's names must follow it (the section's comment
  block says the same).
- **AppRun, native** — the plain classic exec (a fully quoted heredoc):
  the system's own loader launches the launcher binary; the runtime
  library fallback chain (bundled → system → the TUI's Library errors
  screen, `services/libprobe.rs` in the core crate) still guards the
  launch. (The explanatory comment baked into this generated AppRun
  still carries the pre-rename spelling `netscope-core` where it points
  at that file — a cosmetic leftover; the crate is `starter-core`, and
  the earlier in-script comment at line 1387 has it right.)
- **AppRun, bundle** — a heredoc deliberately UNQUOTED so the loader
  basename embeds at BUILD time (defaulting to `ld-linux-x86-64.so.2`
  when no interpreter was harvested); every other `$` is backslash-
  escaped (the guarded regression: an unescaped `$0` baked the build
  machine's CWD into the AppRun and the AppImage died on every other
  machine). At runtime: if the bundled rtld exists, export `SAKURA_RTLD`,
  `SAKURA_RTLD_LIBRARY_PATH` (rtld dir, then usr/lib),
  `SAKURA_RTLD_TARGET` (because `/proc/self/exe` names the LOADER under
  this exec style, and the product needs its own path) and `exec` the
  loader with `--library-path` — NOT `LD_LIBRARY_PATH`, which would leak
  our libc into HOST children (ssh, gio, terminals). Fallback (no
  bundled loader, e.g. a dev tree): the classic leaf-library
  `LD_LIBRARY_PATH` path.

**Re-runs:** safe (staging is fresh).

## 1.34 The portability self-check — lines 1683–1768

BUNDLE mode + a bundled loader present: every AppDir binary is traced
through the BUNDLED loader exactly the way AppRun will run it
(`--library-path … --list`). The check catches BOTH loader failure
shapes:

- the LOADER-ABORT line — `…: <lib>: cannot open shared object file`
  (a direct dependency that resolves nowhere; the earlier grep was blind
  to exactly this, so a machine whose libxdo lived in a non-default
  prefix silently shipped an AppImage that died at launch); and
- the trace-mode `=> not found` lines.

Family logic for both: a **bundled-family** member (the glibc core
`RTLD_LIBPATTERNS` plus the `BUNDLE_LIB_PATTERNS` set — together the
`FATAL_PATTERNS`) that misses is FATAL — the payload is not
self-contained and the build aborts; a **system-provided** family member
(webkit, gtk) only warns — the target host owns those, and odd dev
machines may legitimately lack them. A `GLIBC`-version miss is fatal (the
harvest is incomplete). `fusermount`/`fusermount3` absent on the build
host → `APPIMAGE_EXTRACT_AND_RUN=1` is exported, so the appimagetool
AppImage itself runs by extracting on FUSE-less build machines.
**Fails:** exit 1 when any bundled-family dependency misses.
**Re-runs:** safe.

## 1.35 appimagetool invocation and artifact naming — lines 1769–1786

- `MODE_SUFFIX` — `-native` for native builds (so it can never masquerade
  as the portable one), plus `-gui`/`-tui` for the single-frontend
  variants; the complete build keeps the historical plain name.
- `ARCH="$ARCH" "$TOOL" --no-appstream --runtime-file "$RUNTIME" …` — the
  architecture is passed explicitly (the tool otherwise guesses from the
  binaries), and `--runtime-file` hands over the shed's runtime so the
  tool NEVER reaches the network at this point.
- Output: `$DESKTOP_DIR/SakuraStarter-<version>-<arch><suffix>.AppImage`.

## 1.36 Checksums and dist staging — lines 1788–1802

`sha256sum` (or `shasum -a 256`) over every Desktop
`SakuraStarter-<version>-*.AppImage`; then `./dist/` is created and the
matching artifact(s) copied in — for a suffixed build, every Desktop
AppImage of this version carrying that suffix; for the complete build the
suffix is empty, so every `SakuraStarter-<version>-*.AppImage` on the
Desktop matches. The GitHub release workflow stages `./dist` (the Windows
path copies its exe into `./dist` in its own delivery section, 1.28).

## 1.37 The inventory budget report and the closing report — lines 1804–1838

- `du -sk` per inventory part (`cargo`, `target`, `tools`, and the legacy
  `appimagetool` dir if it still exists) → a GB-per-part report plus the
  total; above `SAKURA_DEV_INV_MAX_GB` (default 12) → a stale-generation
  warning with the `--prune-inventory` hint. The user always SEES what
  the inventory costs.
- The closing report speaks the platform actually built — the Windows exe
  (one bare file, GUI only, with the Desktop path and `./dist/`) or the
  AppImage (with its full output path) — plus the one-line inventory
  note (crates · target · tools; self-pruning; the shed tools download
  once, reuse forever).

---

# Part 2 — The overall pipeline

One run of `build.sh`, start to finish (dependencies flow downward):

```text
flags ──or── interactive menu
        │
        ├─ plan banners (platform · travel mode · variant)
        ├─ preflights: cargo/rustc → host OS → Linux desktop libraries
        │              → glibc note → asset checks (icon, fonts)
        ├─ SakuraDevInv inventory (CARGO_HOME + CARGO_TARGET_DIR)
        ├─ gates: Cargo.lock → VERSION read → CHANGELOG gate
        │         → generation gate (prune stale artifacts) → free disk
        ├─ [AppImage] tool shed: appimagetool + type-2 runtime (EARLY)
        ├─ tests (cargo test --locked, per-variant package set)
        ├─ compile
        │     ├─ [windows on Linux] cross-toolchain ensure + WebView2 shim
        │     └─ SAKURA_VARIANT cargo build --locked → verify binaries
        ├─ packaging
        │     ├─ [windows] single-file proof → Desktop + dist exe → sha256
        │     └─ [appimage] staging (fixed, trapped) → copy binaries
        │           → vendor libs → leaf-library bundle (one recursion)
        │           → rtld harvest (loader + matched glibc)
        │           → [optional] vendor harvest back into the project
        │           → icon + desktop entry + AppRun (native | bundle)
        │           → portability self-check through the bundled loader
        │           → appimagetool --runtime-file → the .AppImage
        ├─ checksums → ./dist staging
        └─ inventory budget report + closing report
```

Key dependency reasons: the sheds run EARLY (before tests and compile) so
one networked run caches everything a later network-less run needs; the
changelog gate runs BEFORE any expensive work — a release without its
changelog section must not even compile; the generation gate runs before
the compile so the cache it prunes is the cache the compile would reuse;
the self-check runs BEFORE appimagetool so a broken payload is caught
before it is sealed into an artifact.

The three axes a run chooses: **platform** (AppImage | Windows exe),
**travel mode** (bundle | native — AppImage only), **frontend variant**
(both | gui | tui — the Windows artifact is always GUI-only).

---

# Part 3 — Building and maintaining `build.sh`

## 3.1 How this script is structured (the reusable skeleton)

1. Header contract block — the script's own manual; `--help` prints it.
2. `set -euo pipefail` + absolute root resolution + `cd "$ROOT"`.
3. Plain-string defaults (one variable per axis).
4. Output/question helpers (`say`, `err`, `ask`, `ask_choice`).
5. Flag parsing (`ORIG_ARGC` + while/case) + value validation.
6. The interactive menu for bare terminal runs — gated on
   `ORIG_ARGC == 0 && [[ -t 0 ]] && ! --yes`.
7. Preflights (toolchain, host OS, platform libraries, assets).
8. The external inventory + environment exports.
9. Gates (lockfile, version, changelog, generation, disk).
10. Early tool ensures (everything the packaging will need — download
    once, reuse forever, verify before trusting).
11. Tests → compile → verify the expected binaries exist.
12. Packaging per platform, with FIXED trapped staging.
13. Checksums + `./dist` staging.
14. The budget report + honest closing report.

## 3.2 Paths

- Everything project-relative resolves against `$ROOT` after the initial
  `cd` — the script may be invoked from anywhere.
- Everything downloaded or produced goes to the INVENTORY (`$DEV_INV`):
  `$DEV_INV/cargo` (crates), `$DEV_INV/target` (artifacts),
  `$DEV_INV/tools` (the shed: appimagetool, the type-2 runtime,
  llvm-mingw, the webview2-static dir) and
  `$DEV_INV/appimage-staging` (the throwaway AppDir, trap-cleaned). The
  project folder stays clean; replacing a source zip never erases a
  build cache.
- Finished artifacts land on the DESKTOP (`SAKURA_DESKTOP_DIR`, fallback
  `$HOME`) and in `./dist/` (the release workflow's staging). `./dist` is
  the only thing the build writes inside the project tree.
- Overrides: `SAKURA_DEV_INV`, `SAKURA_DESKTOP_DIR`, `APPIMAGE_ARCH`,
  `SAKURA_DEV_INV_MAX_GB`, `SAKURA_VENDOR_LIBS`.

## 3.3 Error handling — the discipline that keeps it alive

- `set -euo pipefail` everywhere; no command is "best effort" unless it is
  explicitly wrapped (`|| true`, `if`, `2>/dev/null`) WITH a comment
  saying why.
- **Never parse versions through a pipe** (`ldd --version | head` was a
  1-in-5 SIGPIPE suicide) — capture the string, then parse.
- Inside loops under `set -e`, use `if`, not `&&`, when a failed match
  must not kill the build (the readelf and rtld walks do exactly this).
- Every download is bounded (connect timeout, max time, retries), atomic
  (`.part` → verify → `mv`), and verified (the ELF magic check — a
  hijacked 200-answer is not a tool).
- Staging is a FIXED directory, wiped before use and cleaned by
  `trap … EXIT` plus `trap … INT TERM` — an interrupted build leaves
  nothing behind.
- Failure messages say WHAT failed, WHY it matters, and the exact fix
  (the distro-specific install commands, the manual runtime URL).

## 3.4 Outputs

- ONE authoritative version — read from `Cargo.toml` (the workspace
  version), enforced by the changelog gate, embedded by `release_notes.rs`,
  carried in every artifact filename
  (`SakuraStarter-<version>-<arch>[-native][-gui|-tui].AppImage`,
  `SakuraStarter-<version>-windows-x86_64.exe`).
- Every artifact is sha256-printed at the end of its delivery section.
- The build builds the COMPLETE product by default (launcher + GUI +
  TUI); the single-frontend flags are developer diagnostics, never the
  release.

## 3.5 Assets and bundling

- Build inputs: `assets/icon.png` (the one icon, embedded by `build.rs`,
  carried in the AppImage) and `assets/custom_fonts/*` (the bundled UI
  font family, "Sakura Custom Font"). Both are checked EARLY with
  explicit continue/abort prompts — never discovered missing at the end.
- BUNDLE mode carries: the allowlisted leaf libraries (walked one
  recursion deep), the project-carried `vendor/appimage-libs/` set, and
  the runtime loader + matched glibc in `usr/lib/rtld/`. NATIVE mode
  carries nothing.
- Windows carries nothing at all — the WebView2 loader is linked
  statically INTO the exe (the shed's `.a` twin + the MSVC-compat shim),
  and Windows 10/11 ships the WebView2 runtime itself.

## 3.6 What changes when a capability is added

| The change | What to touch |
|---|---|
| A new crate / binary joins the workspace | `BINS` + `BUILD_BINS` (all three variant cases + the windows case), the staging copy loop benefits automatically, the desktop entry only if the launch surface changes |
| A new runtime shared library the binaries need | `BUNDLE_LIB_PATTERNS` + the self-check's `FATAL_PATTERNS` (keep them in sync!), then `SAKURA_VENDOR_LIBS=1 ./build.sh --bundle` once to harvest it into `vendor/appimage-libs/` |
| A new mandatory host tool for the GUI build | the desktop-library probe + its per-distro install hints |
| A new asset type the app must ship | the asset checks (early) + the staging copy |
| A new platform artifact shape | a new `PLATFORM_CHOICE` case end-to-end: menu entry, flags, host gate, compile list, its own delivery section — and the macOS retirement stays retired until the owner says otherwise |
| A version bump | nothing here — the changelog gate FORCES the `CHANGELOG.md` section first (AGENTS.md rule 1 governs the rest) |
| The compile-time feature set (e.g. switch button) | the `SAKURA_VARIANT` env contract into `build.rs` — never a second script |

## 3.7 How not to break the current build

- Never weaken the gates (changelog, lockfile, generation) to make a
  build pass — the gate failing IS the build telling the truth.
- Keep the shed ensures EARLY and the staging FIXED + trapped.
- Keep pipes out of version parsing; keep `if`-not-`&&` inside the
  set-e loops; keep the AppRun heredoc's escaping exactly as documented
  (one unquoted interpolation, everything else escaped).
- After ANY change, re-run both platform paths (`--platform appimage`
  and `--platform windows-exe`) and both travel modes before delivering —
  and update this file in the same delivery.

---

# Part 4 — How a future product extends this script

Blueprint §10.4.1: a new project created from the Sakura Starter examines
the Starter's build system FIRST and extends it only as the product
requires. This section records which parts of the script are the
reusable family pattern, which parts are the Starter's own identity, and
exactly where that identity lives — the seam a product renames.

## 4.1 The identity seam — what a product renames

The script's structure is product-agnostic; the product identity appears
as a closed set of strings. A product created from the Starter renames
exactly these (grep them all):

| String | Where it lives |
|---|---|
| `Sakura Starter` | the header (line 3), the banner (line 327), the desktop entry `Name=`, the closing report |
| `sakura-starter` / `sakura-starter-gui` / `sakura-starter-tui` | `BINS` + `BUILD_BINS` (lines 1221–1236), the AppRun exec targets (lines 1653, 1668, 1672, 1678), the desktop entry `Exec`/`StartupWMClass` |
| `sakura-starter-core` / `-gui` / `-tui` (test packages) | the test package sets (lines 1051–1052) — they follow the workspace's crate names |
| `^(sakura-)?starter-` | the generation gate's workspace-crate filter (lines 1005–1006) — must match the new product's crate name prefix or the surgical clean will treat the product's own crates as drifting dependencies |
| `SakuraStarter.AppDir` | the staging AppDir name (line 1369) |
| `SakuraStarter-<version>-…` | every artifact filename (lines 1327, 1785–1786, 1792–1800) |
| `sakura-starter.desktop`, `sakura-starter.png` | the desktop entry filename and the AppImage icon filename (lines 1594–1633) |
| `GenericName=Application Base`, the `Comment` line | the desktop entry's identity fields — the product states what IT is |
| `Sakura Custom Font` | the bundled font family label (line 666) — only if the product's embedded font family changes |

Family-wide, NOT renamed: `SakuraDevInv`, the `SAKURA_*` environment
variables, the `.sakura-generation` markers, the shed layout. Every
Sakura product on the machine shares the one inventory and the one tool
shed — that sharing is the point. One known cosmetic leftover from the
Starter's own adaptation: the comment baked into the generated NATIVE
AppRun (line 1652) still says `netscope-core` where it means the core
crate; a renaming product should fix the spelling while it is touching
that heredoc anyway.

## 4.2 Reusable family patterns (adapt the shape, not the names)

- The skeleton of Part 3.1 and the error-handling discipline of Part 3.3.
- The changelog gate — any product whose update popup cuts its notes from
  the changelog at build time needs exactly this gate.
- The one-external-inventory layout (crates / target / tools outside the
  source tree) + the generation gate + the budget report.
- The download-once tool shed: cached → reuse, broken cache → heal once,
  download → verify ELF → atomic move; ensured EARLY.
- Fixed trapped staging; per-distro install hints; pipe-free version
  parsing; `SAKURA_VARIANT`-style compile-time configuration via
  environment instead of script forks.
- The leaf-library allowlist bundling with one-deep recursion and the
  `vendor/appimage-libs` round-trip; the rtld harvest with
  `--library-path` (never `LD_LIBRARY_PATH`); the AppRun quoting rules;
  the self-check's bundled-family vs system-family logic;
  `--runtime-file`; artifact naming with version/arch/mode; checksums +
  `./dist` staging.

## 4.3 Starter-specific parts (the Starter's own — do not copy blindly)

- Binary names (`sakura-starter*`), the desktop entry's
  name/generic-name/comment/categories, the icon and its embedded
  fallback, the `SakuraStarter.AppDir` name.
- The vendor sets: `vendor/webview2-com-sys` (the static-loader patch,
  selected by `Cargo.toml`'s `[patch.crates-io]`), `vendor/msvcrt-compat`,
  `vendor/appimage-libs` — these carry THIS product's resolved dependency
  decisions.
- The GTK/WebKit/xdo preflight — a GUI product's need; a TUI-only product
  has none of it.
- The Windows artifact's SHAPE — one bare GUI-only exe is the owner's
  explicit field-report decision for this family; another product's
  owner may decide differently.
- The `~/AppImages`-style install destinations are a Blueprint §14
  concern (the About-page install flow), not this script's.

## 4.4 The rule

Never invent a new build process from general knowledge when a working
one exists in the Starter. Examine, adapt the identity seam (4.1) and the
product-specific parts (4.3), keep the patterns (4.2), and keep the
script paired with its `build.md`.
