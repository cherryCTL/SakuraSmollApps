# Sakura NetScope — `build.md`

The complete, official documentation of **`build.sh`** — the ONE release
build script of this project (Blueprint §10.4.1: the family's single
sanctioned Bash exception). This file documents the script as it exists at
**Sakura NetScope 1.1.0** (`build.sh`, the v0.9.108 platform surface).
**Pairing rule:** every change to `build.sh` updates this file in the same
delivery, and this file never documents a command the script does not run.
If the two ever disagree, the script wins — and this file is stale, which
is a bug.

The script's own header (its first ~200 comment lines) is the first-class
documentation; this file is the complete explanation the header
summarizes. The PRODUCT version is the single workspace version in
`Cargo.toml` — the version the changelog gate enforces and every artifact
filename carries.

The workspace the script builds: four crates, one shared SemVer —
`crates/netscope-core` (package `sakura-netscope-core`),
`crates/netscope-gui` (`sakura-netscope-gui`), `crates/netscope-tui`
(`sakura-netscope-tui`), `crates/netscope-launcher` (binary
`sakura-netscope`).

---

## 0. The command surface

```bash
./build.sh                            # bare run on a terminal: the
                                      # INTERACTIVE MENU (platform, build
                                      # mode, profile, frontend variant,
                                      # tests); without a terminal it stays
                                      # the classic tests -> release ->
                                      # AppImage.
./build.sh --platform appimage        # the DEFAULT platform: the Linux
                                      # AppImage, built natively.
./build.sh --platform windows-exe     # the ONE-FILE Windows portable exe
                                      # (alias: --windows; the old
                                      # "windows-zip" spelling still maps
                                      # here). GUI alone, WebView2 loader
                                      # linked statically, no zip, no
                                      # folder, no DLL sidecar.
./build.sh --bundle                   # BUNDLE EVERYTHING into the AppImage
                                      # (the default): the leaf libraries,
                                      # the vendor set and the host's
                                      # loader + matched glibc ride along —
                                      # runs on any x86_64 host.
./build.sh --native                   # compile FOR THIS MACHINE: no
                                      # bundling; the artifact carries a
                                      # -native suffix.
./build.sh --both                     # frontend variant BOTH (the default):
                                      # launcher + GUI + TUI in one AppImage.
./build.sh --gui                      # GUI-only variant (suffix -gui): the
                                      # TUI binary is neither compiled nor
                                      # packaged; the switch button and F1
                                      # compile out.
./build.sh --tui                      # TUI-only variant (suffix -tui): no
                                      # GUI binary, no GTK/WebKit dev stack
                                      # needed on the build machine.
./build.sh --release | --debug        # profile (release is the default)
./build.sh --no-test                  # skip the test run
./build.sh --yes                      # accept every default, no prompts
./build.sh --prune-inventory          # wipe the compile cache and exit
```

Every artifact lands on the DESKTOP and in `./dist/` (what the GitHub
release workflow stages). `SAKURA_DESKTOP_DIR=/path` redirects the Desktop
output.

## 1. The gates (a release that fails a gate does not build)

1. **The changelog gate (v0.9.77).** The update popup's "what's new" list
   is cut from `CHANGELOG.md` AT BUILD TIME (`release_notes.rs` embeds the
   file into the binary), so the build refuses to run unless
   `CHANGELOG.md` opens with a `## <workspace-version>` section — a
   release without its bilingual changelog section is a broken release
   (see `agent/AGENTS.md`, rule 1).
2. **The version coherence gate.** The workspace version in `Cargo.toml`,
   the four member entries in `Cargo.lock` and the changelog head must
   all agree before anything compiles.
3. **The test gate.** Unless `--no-test` is passed, the contract
   batteries (`sakura-netscope-core` incl. `gui_contracts`, the TUI
   render battery, the launcher battery) run inside the build; a red
   test stops the release.

## 2. The dev inventory — SakuraDevInv (v0.9.14/52/73)

The build keeps the PROJECT FOLDER CLEAN: everything it downloads or
produces lives in ONE dev inventory folder:

- `SakuraDevInv/cargo` — the cargo home (every crate, registry cache,
  git dependency);
- `SakuraDevInv/target` — every compilation artifact;
- `SakuraDevInv/tools` — the TOOL SHED: downloaded build tools
  (appimagetool; since v0.9.107 the Windows cross toolchain llvm-mingw),
  fetched once and reused by every later build.

`SakuraDevInv` prefers `/home/SakuraDevInv`; when `/home` is not writable
it falls back to `$HOME/SakuraDevInv`. Override with
`SAKURA_DEV_INV=/path`. The inventory is SELF-PRUNING (v0.9.52): a
generation marker (workspace version · rustc id · Cargo.lock sha) detects
version bumps and dependency drift, and cleans only the stale generations
surgically — untouched dependency caches survive. `--prune-inventory`
wipes everything on demand.

## 3. The Linux AppImage platform (the default)

- Compiles the launcher and both frontends together (§21.8
  `--gui`/`--tui` dispatch) unless a frontend variant flag cuts the list.
- `--bundle` (default) harvests the runtime libraries, the project's
  vendor set and the host's dynamic loader + matched glibc so the
  AppImage runs on any x86_64 host; `--native` compiles for this machine
  only (suffix `-native`).
- The AppImage's internal desktop entry and icon names derive from the
  AppID law (§23.10): `sakura-netscope` — the same slug the Core
  constants own.
- Artifact: `SakuraNetScope-<version>-x86_64[-native][-gui|-tui]
  .AppImage`.

## 4. The Windows platform (v0.9.107/108)

- `./build.sh --windows` (or `--platform windows-exe`) builds the GUI
  ALONE — no launcher, no TUI — as ONE bare portable
  `SakuraNetScope-<version>-windows-x86_64.exe`: no folder, no zip, no
  README, no DLL sidecar. `webview2-com-sys` is vendored at
  `vendor/webview2-com-sys` with the link macro pinned to
  `WebView2LoaderStatic.lib` so the loader links statically inside the
  file; Windows 10/11 ships the WebView2 runtime itself.
- On a Linux host it CROSS-COMPILES through the `x86_64-pc-windows-gnu`
  target — a system mingw-w64 (`x86_64-w64-mingw32-gcc`) is preferred
  when present, else the shed fetches llvm-mingw ONCE; on a Windows host
  (CI, Git Bash) it builds natively.
- The GTK/WebKit dev stack is only needed for the AppImage; a `--windows`
  build runs on a headless machine (pass `--no-test` when the GUI dev
  libraries are absent).
- The macOS platform is RETIRED (v0.9.108): no `.app` bundle is built or
  offered.

## 5. The interactive menu (v0.9.69)

A BARE `./build.sh` on a terminal ASKS instead of assuming: the platform
(v0.9.107 picker), the build mode (portable vs native), the frontend
variant, the profile and the test suite, plus cache-clean and quit
entries. Enter takes the default at every question; any flag on the
command line bypasses the menu entirely. Without a terminal the script
stays the classic tests → release → AppImage flow.

## 6. What the build does NOT do

- It never writes outside `SakuraDevInv`, `./dist`, the Desktop output
  and the fixed staging folder inside the inventory (trap-cleaned on
  exit).
- It never publishes: pushing a release to the family repository
  `cherryCTL/SakuraSmollApps` (§23.12) is the owner's release workflow,
  not the build's.
