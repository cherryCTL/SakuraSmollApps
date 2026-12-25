#!/usr/bin/env bash
# ─────────────────────────────────────────────────────────────────────────────
# Sakura Starter — the ONE build script, every platform.
#
# v0.9.108: THE WINDOWS ARTIFACT BECOMES ONE BARE EXE (a field report:
# «برای ویندوز هم الان چندتا فایل مختلف میده … بیا تک فایلش کن و فقط gui
# کامپایل بشه ویندوز … نسخه ی مک هم نیاز نداره … سعی کن خروجی ویندوز یدونه
# .exe ساده و خالی باشه بدون هیچ پوشه ای دقیقا مثل فایلی که برای لینوکس
# .appimage عه»). The Windows build compiles the GUI ALONE and delivers ONE
# portable `SakuraStarter-<version>-windows-x86_64.exe` on the Desktop and
# in ./dist/ — no zip, no folder, no README, no DLL sidecar (the WebView2
# loader links STATICALLY through a shed-cached shim of the crate's own
# WebView2LoaderStatic.lib; if that ever fails the build degrades loudly and
# puts the DLL beside the exe). The macOS platform is RETIRED — no .app
# bundle is built or offered anywhere («نسخه ی مک هم نیاز نداره»), and the
# v0.9.107 platform picker keeps its two survivors:
#
#   ./build.sh --platform appimage      the DEFAULT and the historical
#                                       artifact — the Linux AppImage,
#                                       built natively on a Linux host
#   ./build.sh --platform windows-exe   the ONE-FILE Windows portable exe
#                                       (alias: ./build.sh --windows; the
#                                       v0.9.107 "windows-zip" spelling
#                                       still maps here for muscle memory).
#                                       On Linux it CROSS-COMPILES the GUI
#                                       through the x86_64-pc-windows-gnu
#                                       target (system mingw-w64 if present,
#                                       else the tool shed's llvm-mingw
#                                       fetched ONCE); on a Windows host
#                                       (CI, Git Bash) it builds natively.
#
# Every platform's artifact lands on the DESKTOP and in ./dist/ (what the
# GitHub release workflow stages). The AppImage still compiles the launcher
# and both frontends together (§21.8 --gui/--tui dispatch) unless a frontend
# variant flag cuts the list; the Windows exe is the GUI alone, always.
#
# v0.9.14: the build keeps the PROJECT FOLDER CLEAN. Everything a build
# downloads or produces lives in ONE dev inventory folder — SakuraDevInv —
# and the finished artifact lands on the DESKTOP:
#
#   • SakuraDevInv/cargo        — the cargo home: every downloaded crate,
#                                 registry cache and git dependency
#   • SakuraDevInv/target       — every compilation artifact (debug/release)
#   • SakuraDevInv/tools        — the TOOL SHED (v0.9.73): downloaded build
#                                 tools — appimagetool, and since v0.9.107
#                                 the Windows cross toolchain (llvm-mingw)
#                                 — fetched once and reused by every later
#                                 build
#   • ~/Desktop/ + ./dist/      — the finished artifacts
#
# SakuraDevInv prefers /home/SakuraDevInv exactly as requested; when /home
# is not writable by this user it falls back to $HOME/SakuraDevInv (the
# user's own home). Override with SAKURA_DEV_INV=/path.
# The Desktop output honours SAKURA_DESKTOP_DIR=/path (default ~/Desktop).
#
# v0.9.52: the inventory is SELF-PRUNING. A field report measured the
# SakuraDevInv folder at ~50GB after ~10 builds — every compile seemed to
# "copy the crates again". Diagnosis (reproduced on a toy workspace):
# rebuilding the SAME version replaces its artifacts in place (≈0 growth),
# but every VERSION BUMP and every Cargo.lock drift orphans the previous
# artifact generation in the target dir, and cargo never garbage-collects
# them — generations pile up, gigabytes per delivered release. The fix:
#   • a generation marker (workspace version · rustc id · Cargo.lock sha)
#     in the inventory — when it changes, stale generations are cleaned
#     SURGICALLY (cargo clean --workspace for our crates, cargo clean -p
#     for each dependency that actually drifted) so every untouched
#     dependency keeps its compile cache;
#   • the AppImage staging dir is a FIXED folder inside the inventory that
#     is wiped before the build and trap-cleaned on exit (the old
#     `mktemp -d` staging leaked one full AppDir per build into /tmp);
#   • a free-disk preflight and an end-of-build inventory budget report.
#   • ./build.sh --prune-inventory wipes the whole compile cache on demand.
#
#   ./build.sh                          INTERACTIVE MENU on a terminal —
#                                       pick the platform, the build mode,
#                                       the frontend variant, the profile
#                                       and the tests (Enter = default);
#                                       without a terminal it stays the
#                                       classic tests → release → AppImage
#   ./build.sh --no-test                skip the test run (any flag at
#                                       all bypasses the interactive menu)
#   ./build.sh --debug                  debug-profile build (rarely useful)
#   ./build.sh --yes                    accept every default (no prompts)
#   ./build.sh --prune-inventory        wipe the compile cache and exit
#   ./build.sh --windows                the ONE-FILE Windows exe (the
#                                       --platform windows-exe alias)
#
# v0.9.108 WINDOWS NOTES — the cross build needs NOTHING installed when the
# shed can fetch llvm-mingw (network once); a system mingw-w64
# (x86_64-w64-mingw32-gcc) is preferred when present. The artifact is ONE
# bare exe — the GUI alone, WebView2Loader linked in statically; Windows
# 10/11 ships the WebView2 runtime itself. Host-side, the GTK/WebKit dev
# stack is only needed for the AppImage — a --windows build runs on a
# headless machine (pass --no-test when the GUI's dev libraries are absent,
# exactly like the AppImage's --tui path).
#
# v0.9.78 FRONTEND VARIANTS — one tree, three products («جدا جدا بشه
# کامپایل کرد برنامه رو»):
#   ./build.sh --both                   BOTH frontends in ONE AppImage (the
#                                       default and the historical artifact:
#                                       launcher + GUI + TUI, the About
#                                       "switch to" button and F1 alive).
#                                       Pressing 1 in the menu does the same.
#   ./build.sh --gui                    GUI ONLY: the TUI binary is neither
#                                       compiled nor packaged; the switch
#                                       button and the F1 chord compile out.
#                                       The artifact appends "-gui".
#   ./build.sh --tui                    TUI ONLY: no GUI binary, no GTK/
#                                       WebKit dev stack needed on the build
#                                       machine; the desktop entry launches
#                                       inside a terminal. The artifact
#                                       appends "-tui".
#
# v0.9.68 BUILD MODES — one artifact, two philosophies:
#   ./build.sh --bundle                 BUNDLE EVERYTHING into the AppImage
#                                      (the default): the small runtime-only
#                                      leaf libraries, the project-carried
#                                      vendor set AND the build host's
#                                      dynamic loader + matched glibc ride
#                                      along, so the AppImage runs on any
#                                      x86_64 host — at the cost of size.
#   ./build.sh --native                 compile FOR THIS MACHINE: no
#                                      bundling at all (system loader,
#                                      system libraries, plain AppRun) —
#                                      a small AppImage that runs only on
#                                      machines compatible with this one's
#                                      glibc and library set. The artifact
#                                      carries a -native suffix so it can
#                                      never masquerade as the portable one.
#
# v0.9.69: a BARE ./build.sh on a terminal now ASKS instead of assuming.
# The interactive menu ("به جای اینکه بنویسم ./build.sh --whatever، وقتی
# خود build.sh اجرا شد بهم گذینه های مختلف بده") offers the build mode —
# portable vs native, how far the AppImage travels — then the profile and
# the test suite, plus a cache-clean and a quit entry. Every question
# accepts Enter for its default; ANY flag skips the menu entirely, and
# --yes / a non-terminal stdin keep unattended runs unattended.
#
# v0.9.70: the portability self-check catches BOTH loader failure shapes.
# `--list` on a binary whose DIRECT dependency resolves nowhere ABORTS with
# "…: <lib>: cannot open shared object file" — the v0.9.67 grep for "not
# found" was blind to exactly that line, so a build machine whose libxdo
# lived outside the loader's default search (a prefix, a sysroot) silently
# shipped an AppImage that died at launch. The abort line now gets the
# same family logic as the trace-mode misses: a bundled-family member is
# fatal, a system-provided family (webkit, gtk) only warns.
#
# v0.9.73: the TOOL SHED. Field report: "حس میکنم build.sh میاد چیزایی مثل
# appimage tool رو دانلود میکنه دوباره هر بار کامپایل میکنی… بیا یه بار
# دانلودش کنه توی پوشه ی sakuradevinv بزارش توی یه پوشه بعد موقع کامپایل
# اون پوشه رو نگاه کنه اگه اونجا بود دیگه دانلودش نکنه" — appimagetool
# (the ONLY thing this script ever downloads; the crates live in the
# inventory's cargo home) now lives in SakuraDevInv/tools/ and the build
# looks THERE FIRST: a valid cached copy is reused with a message that
# says so, downloads are atomic and ELF-verified (.part → move), a broken
# cache heals itself with exactly one fresh download, and the v0.9.14
# location is adopted instead of re-fetched. The shed is also visible:
# every build states where its appimagetool came from.
#
# v0.9.74: the shed moved to the EARLY preflight. The second field report
# ("یه بار کامپایل کردمش بعد نت خاموش کردم دوباره کامپایل کردم و نوشت
# نتونسته دانلود کنه") showed the download ran too LATE — at the very end
# of the build — so a first run that failed or was interrupted before the
# packaging step never cached the tool and the next network-less run had
# nothing to reuse. The tool is ensured FIRST now (after the prune exit,
# before the tests and the compile): one run with a network caches it for
# every run after, wherever that build ends up.
#
# v0.9.75: the RUNTIME half of the shed + the flaky-death fixes.
# Field report: "هنوزم دقیقا همون مشکل رو داره به اضافه ی اینکه یکم باگی تر
# شده" — two separate diseases, one release:
#   • appimagetool (v0.9.73/74) was only HALF the story: at the very END
#     of the build the tool still downloaded the AppImage type-2 RUNTIME
#     from GitHub itself — "Failed to download runtime: server returned
#     status code 0" AFTER the tests and compile had already passed. The
#     runtime now rides the SAME shed contract: ensured EARLY, ELF-
#     verified, atomic, reused forever, and the packaging passes
#     --runtime-file so appimagetool NEVER touches the network. Offline
#     recovery: any type-2 AppImage on this machine (the shed's own
#     appimagetool, older builds on the Desktop) can DONATE its runtime —
#     a type-2 AppImage is runtime bytes + squashfs, so everything before
#     the squashfs magic (hsqs) IS a working runtime.
#   • `ldd --version | head -n1` under `set -euo pipefail` was Russian
#     roulette: whenever head closed the pipe before ldd finished writing
#     (≈1 run in 5 on a loaded machine), ldd died of SIGPIPE (141), the
#     assignment failed and `set -e` killed the script SILENTLY right
#     after "Host platform: Linux" — three of the report's four runs died
#     exactly there. The version lines are now parsed from captured
#     strings — no pipes, no race. Same treatment for the Cargo.toml and
#     rustc version reads and the readelf interpreter probe; the libxdo
#     preflight also learns the multiarch library dir so Debian-family
#     machines stop refusing builds their own packages satisfy.
#
# App icon: ONE icon — assets/icon.png — is the product artwork everywhere:
# the GUI window icon, the in-app About brand block, the .desktop entry and
# desktop shortcut the About-page install flow writes, and the AppImage's
# own icon (v0.9.12; the old light/dark pair was retired).
#
# Smart asset checks happen FIRST:
#   • assets/icon.png → the app icon (warn when missing)
#   • assets/custom_fonts/*.ttf|otf|woff|woff2 → bundled as the UI font
#     (Persian Vazirmatn by default); when the folder is empty you are asked
#     whether to continue without bundled fonts.
# ─────────────────────────────────────────────────────────────────────────────
set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]:-$0}")" && pwd)"
# Absolute path of this script — $0 stops resolving after the `cd "$ROOT"`
# below when the script is invoked through a relative path from elsewhere.
SCRIPT_PATH="${BASH_SOURCE[0]:-$0}"
case "$SCRIPT_PATH" in
  /*) ;;
  *)  SCRIPT_PATH="$PWD/$SCRIPT_PATH" ;;
esac
cd "$ROOT"

PROFILE="release"
ASSUME_YES="no"
RUN_TESTS="yes"
PRUNE_INVENTORY="no"
# v0.9.108: the platform picker — "appimage" (the default and the
# historical artifact) or "windows-exe" (the ONE-FILE portable Windows
# exe; cross-compiled from Linux or built natively on a Windows host). The
# macOS platform is RETIRED (a field report: «نسخه ی مک هم نیاز نداره").
PLATFORM_CHOICE="appimage"
# v0.9.68: the build mode — "bundle" (the default, everything rides along)
# or "native" (this machine only: no bundled libraries, no bundled
# loader, the plain classic AppRun).
BUILD_MODE="bundle"
# v0.9.78: the FRONTEND VARIANT — "both" (the default and the historical
# artifact: launcher + GUI + TUI in one AppImage, the About switch button
# and F1 alive), "gui" (only the graphical interface; no TUI binary, no
# switch affordances) or "tui" (only the terminal interface; the GTK/
# WebKit dev stack is not even required on the build machine).
FRONTEND_VARIANT="both"

say() { printf '%s\n' "$*"; }
err() { printf '%s\n' "$*" >&2; }

ask() {
  local prompt="$1" default="$2" answer
  if [[ "$ASSUME_YES" == "yes" ]]; then printf '%s' "$default"; return; fi
  printf '%s [%s] ' "$prompt" "$default" >&2
  read -r answer || answer=""
  printf '%s' "${answer:-$default}"
}

# v0.9.69: the numbered-menu question the interactive build menu rides on.
# $1 prompt, $2 default, $3.. the valid answers (e.g. "1 2 3 q"). Prints the
# chosen answer; re-asks on junk input; Enter (or a closed stdin) takes the
# default. Unlike ask() it never consults ASSUME_YES — the menu only ever
# appears when nothing else was asked for in the first place.
ask_choice() {
  local prompt="$1" default="$2" answer valid
  shift 2
  while :; do
    printf '%s [%s] ' "$prompt" "$default" >&2
    read -r answer || answer=""
    answer="${answer:-$default}"
    for valid in "$@"; do
      if [[ "$answer" == "$valid" ]]; then
        printf '%s' "$answer"
        return 0
      fi
    done
    err "  Please answer one of: $* (Enter = $default)."
  done
}

# v0.9.69: how many flags came in. ZERO flags + a terminal = the
# interactive menu below; any flag (or a piped stdin) keeps the classic
# flag-driven behaviour untouched.
ORIG_ARGC="$#"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --release)  PROFILE="release"; shift ;;
    --debug)    PROFILE="debug"; shift ;;
    --yes|-y)   ASSUME_YES="yes"; shift ;;
    --no-test)  RUN_TESTS="no"; shift ;;
    --prune-inventory) PRUNE_INVENTORY="yes"; shift ;;
    # v0.9.108: the platform picker. --platform takes a value
    # (appimage / windows-exe); --windows is the bare alias the field
    # report asked for; the v0.9.107 "windows-zip" spelling still maps
    # onto windows-exe for muscle memory, and the retired macOS platform
    # is refused with an honest pointer.
    --platform)
      [[ $# -ge 2 ]] || { err "--platform needs a value: appimage | windows-exe"; exit 1; }
      PLATFORM_CHOICE="$2"; shift 2 ;;
    --platform=*)
      PLATFORM_CHOICE="${1#--platform=}"; shift ;;
    --windows)  PLATFORM_CHOICE="windows-exe"; shift ;;
    --macos)
      err "The macOS .app bundle is retired (v0.9.108: «نسخه ی مک هم نیاز نداره») — no Mac artifact is built any more."
      exit 1 ;;
    # v0.9.68: the two build philosophies (see the header). The default
    # stays "bundle" — an explicit --bundle only asserts it.
    --bundle)   BUILD_MODE="bundle"; shift ;;
    --native)   BUILD_MODE="native"; shift ;;
    # v0.9.78: the frontend variant flags. The default stays "both" — the
    # classic complete AppImage; --gui/--tui compile and package exactly
    # one frontend (and strip the About switch button + F1 chord, which
    # only make sense when both binaries ship).
    --both)     FRONTEND_VARIANT="both"; shift ;;
    --gui)      FRONTEND_VARIANT="gui"; shift ;;
    --tui)      FRONTEND_VARIANT="tui"; shift ;;
    # v0.9.73: the help now prints the WHOLE header block (the old fixed
    # 2,87p range had gone stale as the header grew and silently cut the
    # asset-check notes). Everything from line 2 down to `set -euo…`.
    --help|-h)  sed -n '2,/^set -euo pipefail$/p' "$SCRIPT_PATH" | sed '$d' | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) err "Unknown option: $1 (see --help)"; exit 1 ;;
  esac
done

# v0.9.108: the platform value check (kept OUT of the case arms so the
# --platform=… spellings share one validator). The v0.9.107 "windows-zip"
# spelling folds onto windows-exe; macOS is refused with its own message.
case "$PLATFORM_CHOICE" in
  appimage|windows-exe) ;;
  windows-zip) PLATFORM_CHOICE="windows-exe" ;;
  macos-app)
    err "The macOS .app bundle is retired (v0.9.108) — this build script ships the Linux AppImage and the Windows exe only."
    exit 1 ;;
  *) err "Unknown platform: '$PLATFORM_CHOICE' — expected appimage | windows-exe (see --help)"; exit 1 ;;
esac

say "╭──────────────────────────────────────────────╮"
say "│  Sakura Starter — the one build script     │"
say "╰──────────────────────────────────────────────╯"
say "Platform: $PLATFORM_CHOICE"

# ── v0.9.69: the interactive menu for a bare run ─────────────────────────────
# "وقتی خود build.sh اجرا شد بهم گذینه های مختلف بده" — a bare ./build.sh
# on a real terminal now ASKS what to do instead of silently building the
# default. Passing ANY flag still skips the menu (scripts, CI and muscle
# memory keep the classic behaviour); --yes and a non-terminal stdin (pipe,
# cron, CI) never see it either and fall back to the historical defaults.
# v0.9.108: the questions follow the PLATFORM (a field report: «الان موقع
# بیلد کردن ویندوز میپرسه appimage میخوای بسازم ازش») — a Windows run is
# never asked the AppImage's own questions (the travel mode, the frontend
# variant): the Windows artifact is the GUI alone, one bare exe.
if (( ORIG_ARGC == 0 )) && [[ -t 0 ]] && [[ "$ASSUME_YES" != "yes" ]]; then
  say ""
  say "No flags given — what should this run do?"
  say "  (any flag skips this menu; ./build.sh --help lists them all)"
  say ""
  # v0.9.107: the PLATFORM question comes FIRST — the Windows exe is the
  # report's own ask («یه کاری کن که بشه با build.sh خروجی گرفت برای
  # windows»), so it opens the menu; Enter keeps the historical Linux
  # AppImage default untouched. v0.9.108: macOS is gone («نسخه ی مک هم
  # نیاز نداره») and the Windows choice is the ONE-FILE GUI exe.
  say "── Platform ───────────────────────────────────────────────────"
  say "  1) Linux AppImage — the classic artifact (DEFAULT): the Sakura"
  say "     borderless app on any x86_64 Linux."
  say ""
  say "  2) Windows exe — ONE bare portable .exe (GUI only, no folder, no"
  say "     zip), cross-compiled HERE; runs on Windows 10/11."
  say ""
  MENU_PLATFORM="$(ask_choice 'Your choice' 1 1 2)"
  case "$MENU_PLATFORM" in
    2) PLATFORM_CHOICE="windows-exe" ;;
    *) PLATFORM_CHOICE="appimage" ;;
  esac
  say ""
  if [[ "$PLATFORM_CHOICE" == "appimage" ]]; then
    # v0.9.72: NATIVE leads the list — the report's own build ritual is
    # "2 1 1", so the daily path is now Enter, Enter, Enter (Native is the
    # menu default; the flag-driven and non-terminal paths keep the
    # historical bundle default untouched).
    say "── How far the artifact travels ───────────────────────────────"
    say "  1) Native AppImage — NATIVE: compiled for THIS machine only; the"
    say "     system's own loader and libraries launch it. Small file, runs"
    say "     only on machines compatible with this one."
    say ""
    say "  2) Portable AppImage — BUNDLE: the leaf libraries, the vendor set,"
    say "     the runtime loader and glibc all ride INSIDE the file, so it"
    say "     runs on any x86_64 Linux (Arch, Mint, Ubuntu, Debian…). Bigger."
    say ""
    say "  3) Clean the build cache — wipe SakuraDevInv's compile artifacts"
    say "     and exit (same as --prune-inventory; the next build recompiles)."
    say ""
    say "  q) Quit — do nothing."
    say ""
    say "  Host: $(uname -s) $(uname -m) — the AppImage is built for this"
    say "  machine's architecture either way; the choice is how far it travels."
    say ""
    MENU_PICK="$(ask_choice 'Your choice' 1 1 2 3 q Q)"
    case "$MENU_PICK" in
      1) BUILD_MODE="native" ;;
      2) BUILD_MODE="bundle" ;;
      3) PRUNE_INVENTORY="yes"; BUILD_MODE="bundle" ;;
      q|Q)
        say ""
        say "Quit — nothing was built and nothing was touched."
        exit 0
        ;;
    esac
    say ""
  else
    # v0.9.108: the Windows artifact has NO travel mode and NO frontend
    # variant — it is the GUI alone, one bare exe, by design.
    say "• Windows exe: the GUI alone, ONE portable .exe (WebView2 linked"
    say "  in statically) — no folder, no zip, no sidecar files."
    say ""
  fi
  # The follow-ups only make sense when a build is actually happening —
  # the cache-clean path just wipes and exits further below.
  if [[ "$PRUNE_INVENTORY" != "yes" ]]; then
    say "── Build profile ─────────────────────────────────────────────"
    say "  1) release — optimized; the artifact you ship"
    say "  2) debug   — unoptimized, quick compile, development only"
    PROFILE_PICK="$(ask_choice 'Your choice' 1 1 2)"
    [[ "$PROFILE_PICK" == "2" ]] && PROFILE="debug"
    say ""
    if [[ "$PLATFORM_CHOICE" == "appimage" ]]; then
      # v0.9.78: the FRONTEND VARIANT question — the report's own ask
      # («موقع بیلد کردن با build.sh برنامه بیاد بپرسه کامل باشه برنامه یا
      # فقط gui رو داشته باشه یا tui یعنی جدا جدا بشه کامپایل کرد»).
      # Pressing 1 (or Enter) keeps BOTH — the historical complete build.
      say "── Frontend variant ────────────────────────────────────────────"
      say "  1) both — the complete app: launcher + GUI + TUI in ONE AppImage"
      say "     (the About \"switch to\" button and F1 stay alive)"
      say ""
      say "  2) gui  — only the graphical interface (no TUI binary rides along;"
      say "     the switch button and F1 are compiled out)"
      say ""
      say "  3) tui  — only the terminal interface (no GUI binary; the GTK/"
      say "     WebKit development stack is not even required on this machine)"
      say ""
      VARIANT_PICK="$(ask_choice 'Your choice' 1 1 2 3)"
      case "$VARIANT_PICK" in
        2) FRONTEND_VARIANT="gui" ;;
        3) FRONTEND_VARIANT="tui" ;;
        *) FRONTEND_VARIANT="both" ;;
      esac
      say ""
    fi
    say "── Test suite ────────────────────────────────────────────────"
    say "  1) yes — cargo test runs first and catches breakage early"
    say "  2) no  — skip straight to the compile (faster)"
    TESTS_PICK="$(ask_choice 'Your choice' 1 1 2)"
    [[ "$TESTS_PICK" == "2" ]] && RUN_TESTS="no"
    say ""
    TESTS_WORD="on"
    [[ "$RUN_TESTS" == "no" ]] && TESTS_WORD="off"
    if [[ "$PLATFORM_CHOICE" == "windows-exe" ]]; then
      say "✔ Plan: WINDOWS exe (one bare .exe, GUI only) · $PROFILE profile · tests $TESTS_WORD."
    else
      VARIANT_WORD="GUI + TUI (complete)"
      [[ "$FRONTEND_VARIANT" == "gui" ]] && VARIANT_WORD="GUI only"
      [[ "$FRONTEND_VARIANT" == "tui" ]] && VARIANT_WORD="TUI only"
      if [[ "$BUILD_MODE" == "native" ]]; then
        say "✔ Plan: NATIVE AppImage (this machine) · $VARIANT_WORD · $PROFILE profile · tests $TESTS_WORD."
      else
        say "✔ Plan: PORTABLE AppImage (any x86_64 Linux) · $VARIANT_WORD · $PROFILE profile · tests $TESTS_WORD."
      fi
    fi
    say ""
  fi
fi

# v0.9.108: the travel-mode banner is an AppImage truth; a Windows run has
# no bundle/native dimension at all.
if [[ "$PLATFORM_CHOICE" == "appimage" ]]; then
  if [[ "$BUILD_MODE" == "native" ]]; then
    say "Build mode: NATIVE — compiled for THIS machine (no bundled libraries, no bundled loader)."
  else
    say "Build mode: BUNDLE — leaf libraries + runtime loader + glibc ride along (portable)."
  fi
fi
# v0.9.78: the chosen variant speaks here too (the flag-driven path never
# saw the menu above). v0.9.108: the Windows artifact is the GUI ALONE
# (a field report: «فقط gui کامپایل بشه ویندوز») — whatever variant flag
# came in, the Windows build compiles exactly the graphical interface.
if [[ "$PLATFORM_CHOICE" == "windows-exe" ]]; then
  FRONTEND_VARIANT="gui"
  say "Frontend variant: GUI ONLY (the Windows artifact) — the launcher and the TUI binary are not compiled."
else
  case "$FRONTEND_VARIANT" in
    gui) say "Frontend variant: GUI ONLY — the TUI binary is not compiled and the switch affordances are stripped." ;;
    tui) say "Frontend variant: TUI ONLY — the GUI binary is not compiled and the switch affordances are stripped." ;;
    *)   say "Frontend variant: BOTH — the complete app (launcher + GUI + TUI; the About switch button and F1 stay alive)." ;;
  esac
fi

# ── Toolchain preflight ──────────────────────────────────────────────────────
command -v cargo >/dev/null 2>&1 || { err "cargo is required (install the stable Rust toolchain from rustup.rs)."; exit 1; }
command -v rustc >/dev/null 2>&1 || { err "rustc is required (install the stable Rust toolchain from rustup.rs)."; exit 1; }

# v0.9.108: the host gate follows the PLATFORM — the AppImage needs a
# Linux host (unchanged); the Windows exe builds natively on a Windows
# host (MSYS/Cygwin — the CI runner) and cross-compiles on Linux. The
# macOS platform is retired: no .app bundle is built anywhere.
OS="$(uname -s)"
case "$PLATFORM_CHOICE" in
  appimage)
    if [[ "$OS" != "Linux"* ]]; then
      err "The AppImage is built on a Linux host only (this host is: $OS)."
      exit 1
    fi
    ;;
  windows-exe)
    if [[ "$OS" != "Linux"* && "$OS" != "MINGW"* && "$OS" != "MSYS"* && "$OS" != "CYGWIN"* && "$OS" != "Windows"* ]]; then
      err "The Windows exe builds on a Linux (cross-compiled) or Windows host only (this host is: $OS)."
      exit 1
    fi
    ;;
esac
say "Host platform: $OS · target platform: $PLATFORM_CHOICE"

# v0.9.107: the Linux desktop-library probe is an APPIMAGE (native GUI
# compile) need — a Windows cross build never compiles the GUI against
# GTK/WebKit, so headless machines stay valid windows-exe builders.
if command -v pkg-config >/dev/null 2>&1 && [[ "$FRONTEND_VARIANT" != "tui" ]] && [[ "$PLATFORM_CHOICE" == "appimage" ]]; then
  # v0.9.78: the GTK/WebKit/xdo dev stack is a GUI-frontend build need — a
  # TUI-only variant compiles no GUI binary, so a headless machine may
  # build it without any of these packages.
  missing=()
  for module in gtk+-3.0 webkit2gtk-4.1; do
    pkg-config --exists "$module" || missing+=("$module")
  done
  # Debian/Ubuntu's libxdo-dev provides xdo.h and libxdo.so but does not
  # provide a libxdo.pc file, so validate the actual compiler/linker
  # assets. The probe covers the toolchain's default roots (/usr, /lib)
  # AND the standard prefix environment (LIBRARY_PATH / CPATH /
  # LD_LIBRARY_PATH) so sysroot- or prefix-style setups validate too.
  if ! pkg-config --exists libxdo; then
    # v0.9.75: the search covers the toolchain's default roots (incl. the
    # Debian-family MULTIARCH dir /usr/lib/<arch>-linux-gnu — the old probe
    # never looked there, so Debian/Ubuntu machines with libxdo-dev duly
    # installed were told the module was missing) plus the standard prefix
    # environment (LIBRARY_PATH / CPATH / LD_LIBRARY_PATH) so sysroot- or
    # prefix-style setups validate too.
    xdo_lib_dirs=(/usr/lib /lib "/usr/lib/$(uname -m)-linux-gnu" /usr/lib64)
    IFS=: read -ra _env_libs <<< "${LIBRARY_PATH:-}:${LD_LIBRARY_PATH:-}"
    for _d in "${_env_libs[@]}"; do
      if [[ -n "$_d" ]]; then xdo_lib_dirs+=("$_d"); fi
    done
    XDO_LIB=""
    for _d in "${xdo_lib_dirs[@]}"; do
      XDO_LIB="$(find "$_d" -maxdepth 1 -name 'libxdo.so*' -print -quit 2>/dev/null || true)"
      if [[ -n "$XDO_LIB" ]]; then break; fi
    done
    xdo_inc_dirs=("/usr/include")
    IFS=: read -ra _env_inc <<< "${CPATH:-}"
    for _d in "${_env_inc[@]}"; do
      if [[ -n "$_d" ]]; then xdo_inc_dirs+=("$_d"); fi
    done
    xdo_header=no
    for _d in "${xdo_inc_dirs[@]}"; do
      if [[ -f "$_d"/xdo.h ]]; then xdo_header=yes; break; fi
    done
    if [[ "$xdo_header" != "yes" || -z "$XDO_LIB" ]]; then
      missing+=("libxdo")
    fi
  fi
  if ((${#missing[@]})); then
    err "Missing Linux development modules: ${missing[*]}"
    case "$(. /etc/os-release 2>/dev/null; printf '%s' "${ID:-}")" in
      arch|endeavouros|manjaro) err "Install them with: sudo pacman -S gtk3 webkit2gtk-4.1 xdotool pkgconf base-devel" ;;
      debian|ubuntu|linuxmint|pop) err "Install them with: sudo apt install build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev" ;;
      fedora) err "Install them with: sudo dnf install gcc gtk3-devel webkit2gtk4.1-devel libxdo-devel" ;;
      *) err "Install GTK 3, WebKitGTK 4.1 and libxdo development packages for your distribution." ;;
    esac
    exit 1
  fi
else
  if [[ "$PLATFORM_CHOICE" == "windows-exe" ]]; then
    # v0.9.108: the Windows cross build never compiles against the host's
    # GTK/WebKit — headless machines stay valid windows-exe builders and
    # the Linux-library preflight says nothing at all.
    say "• Windows exe: the GTK/WebKit development stack is not needed — the Linux library preflight is skipped."
  elif [[ "$FRONTEND_VARIANT" == "tui" ]]; then
    # v0.9.78: TUI-only — nothing graphical is compiled; the GTK/WebKit
    # preflight is skipped entirely.
    say "• TUI-only variant: the GTK/WebKit development stack is not needed — the preflight is skipped."
  else
    err "pkg-config is recommended to verify the Linux desktop libraries; continuing without the check."
  fi
fi

# ── v0.9.67: the bundled runtime loader — glibc RIDES ALONG ─────────────────
# A v0.9.65 field report, round two: a friend on Linux Mint could not run an
# AppImage built on a newer distribution —
#   /lib/x86_64-linux-gnu/libm.so.6: version `GLIBC_2.43' not found
#   (required by .../sakura-starter-gui)
#   libxdo.so.4 => not found
#   libssl.so.4 => not found
#   libcrypto.so.4 => not found
# The leaf libraries were already bundled since v0.9.46; the glibc line is the
# one no LD_LIBRARY_PATH can ever fix, because it is the HOST's dynamic
# loader that rejects the binary. v0.9.65's honest answer was a warning plus
# a "build inside ubuntu:22.04" container recipe. v0.9.67 stops asking the
# host entirely: the AppImage carries the BUILD MACHINE's dynamic loader and
# its matched glibc (usr/lib/rtld/ — ld-linux, libc, libm, libgcc_s) and
# AppRun execs usr/bin/sakura-starter THROUGH that loader with
# --library-path, so the payload never touches the host's ld.so or libc:
# a binary built on a brand-new Arch runs on Mint 21/22, Ubuntu 22.04/24.04,
# Debian 12 — any x86_64 host with a kernel new enough for the bundled glibc
# (≥ 3.2: every distro of the last decade) and the webkit2gtk-4.1 runtime,
# which stays system-provided by design. The former warning is now an
# informational note: the newer this machine's glibc, the more old hosts the
# AppImage still covers (build on the NEWEST distro you care about).
# v0.9.75: the glibc version is read WITHOUT A PIPE. The old form
#   (ldd --version piped into head -n1, then grep, then head again)
# was a SIGPIPE roulette under `set -euo pipefail` (head closes the pipe
# after line one; ldd is still writing its copyright block → 141 → the
# assignment fails → set -e kills the script SILENTLY right here — the
# field report's three dead runs all ended at this line). Captured-string
# parsing cannot race.
HOST_GLIBC=""
raw_ldd="$(ldd --version 2>/dev/null || true)"
raw_ldd="${raw_ldd%%$'\n'*}"
if [[ "$raw_ldd" =~ [0-9]+\.[0-9]+ ]]; then
  HOST_GLIBC="${BASH_REMATCH[0]}"
fi
# v0.9.108: the loader note is an APPIMAGE truth — a Windows run has no
# bundled loader dimension, so it stays silent.
if [[ "$PLATFORM_CHOICE" == "appimage" && -n "$HOST_GLIBC" && "$BUILD_MODE" == "bundle" ]]; then
  say "• Bundled runtime loader: this machine's glibc ${HOST_GLIBC} rides along in usr/lib/rtld —"
  say "  the AppImage runs on OLDER glibc hosts (Mint 21/22, Ubuntu 22.04/24.04, Debian 12) as-is,"
  say "  with no container build. System-provided stays: webkit2gtk-4.1 (+ its GTK stack) and every"
  say "  host tool (ssh, terminals, gio) keep using the host's own loader untouched."
elif [[ "$PLATFORM_CHOICE" == "appimage" && -n "$HOST_GLIBC" ]]; then
  # v0.9.69: the note above is bundle-mode truth; a native build must not
  # read as if glibc rides along — it does not (that is the whole point).
  say "• Native build on this machine's glibc ${HOST_GLIBC}: the system's own loader and"
  say "  libraries launch the payload — the artifact runs where the host's glibc is"
  say "  equal or newer (the PORTABLE mode is the one that carries its loader along)."
fi

# ── Smart asset checks ───────────────────────────────────────────────────────
say ""
say "── Asset checks ────────────────────────────────────────────────────"

if [[ -f "assets/icon.png" ]]; then
  say "✔ App icon: assets/icon.png (embedded by build.rs; the AppImage carries it)"
else
  say "✘ No app icon found at assets/icon.png."
  say "  The default location has been ensured — drop the icon there and rerun."
  if [[ "$ASSUME_YES" != "yes" ]]; then
    answer="$(ask "Continue WITHOUT the app icon (system default icon)?" "n")"
    case "$answer" in
      n|N|no|NO) say "Aborted. Add assets/icon.png and rerun ./build.sh"; exit 0 ;;
    esac
  fi
fi
mkdir -p assets
# v0.9.12: the appearance-aware icon pair (assets/icons/light.png +
# dark.png) was retired in favour of the ONE assets/icon.png. A tree
# extracted over an older release may still carry the stale folder —
# nothing reads it, so remove it to keep the tree tidy.
if [[ -d "assets/icons" ]]; then
  say "• Removing the retired assets/icons/ pair folder (one icon everywhere since v0.9.12)."
  rm -rf assets/icons
fi

mkdir -p assets/custom_fonts
font_names=()
for pattern in "*.ttf" "*.otf" "*.woff" "*.woff2"; do
  for file in assets/custom_fonts/$pattern; do
    [[ -f "$file" ]] && font_names+=("$(basename "$file")")
  done
done
if ((${#font_names[@]} > 0)); then
  FONT_LIST="$(printf '%s ' "${font_names[@]}")"
  say "✔ Custom fonts: ${#font_names[@]} file(s) bundled as family 'Sakura Custom Font':"
  say "  $FONT_LIST"
  say "  (Persian UI text renders with these fonts even on systems with no"
  say "   Persian font installed.)"
else
  say "✘ No custom fonts found in assets/custom_fonts/ (expected .ttf/.otf/.woff/.woff2)."
  say "  The default folder has been created — drop fonts there (e.g. Vazirmatn)"
  say "  and rerun to bundle them into the app."
  if [[ "$ASSUME_YES" != "yes" ]]; then
    answer="$(ask "Continue WITHOUT bundled fonts (Persian will use system fonts)?" "y")"
    case "$answer" in
      n|N|no|NO) say "Aborted. Add font files to assets/custom_fonts/ and rerun ./build.sh"; exit 0 ;;
    esac
  fi
fi

say ""
# v0.9.108: the artifact line speaks the platform being built.
if [[ "$PLATFORM_CHOICE" == "windows-exe" ]]; then
  say "Artifact: the ONE-FILE Windows exe (GUI only · profile: $PROFILE)"
else
  say "Artifact: AppImage (profile: $PROFILE)"
fi

# ── The SakuraDevInv inventory (v0.9.14) ──────────────────────────────
# One folder outside the project carries everything a build downloads or
# produces: the cargo home (crates), the compilation target and
# appimagetool. Preferred location: /home/SakuraDevInv; when /home is not
# writable the user's own home takes it. SAKURA_DEV_INV overrides both.
if [[ -n "${SAKURA_DEV_INV:-}" ]]; then
  DEV_INV="${SAKURA_DEV_INV%/}"
  mkdir -p "$DEV_INV" || { err "Cannot create SAKURA_DEV_INV=$DEV_INV"; exit 1; }
elif mkdir -p /home/SakuraDevInv 2>/dev/null && [[ -w /home/SakuraDevInv ]]; then
  DEV_INV="/home/SakuraDevInv"
else
  DEV_INV="$HOME/SakuraDevInv"
  mkdir -p "$DEV_INV" || { err "Cannot create $DEV_INV"; exit 1; }
  say "• /home is not writable by this user — using $DEV_INV instead"
  say "  (create /home/SakuraDevInv yourself with write access to use it)"
fi
say "• Dev inventory: $DEV_INV (crates · target · tools) — this one folder is reused by every build."

# Crates download into the inventory, never into the project.
export CARGO_HOME="$DEV_INV/cargo"
# Compilation artifacts land in the inventory's target dir.
export CARGO_TARGET_DIR="$DEV_INV/target"
mkdir -p "$CARGO_HOME" "$CARGO_TARGET_DIR"

# ── Lockfile ─────────────────────────────────────────────────────────────────
if [[ ! -f Cargo.lock ]]; then
  err "Cargo.lock is absent; resolving dependencies once now."
  cargo generate-lockfile
fi

# v0.9.75: pipe-free (a `| head -n1` tail is the same SIGPIPE roulette
# as the glibc line — the day Cargo.toml grows a second `version =` line,
# random builds would start dying here).
VERSIONS_ALL="$(sed -n 's/^version = "\([^"]*\)"$/\1/p' Cargo.toml 2>/dev/null || true)"
VERSION="${VERSIONS_ALL%%$'\n'*}"
[[ -n "$VERSION" ]] || { err "Could not read the version from Cargo.toml."; exit 1; }

# ── v0.9.77: the CHANGELOG GATE ──────────────────────────────────────
# AGENTS.md rule 1 made flesh: the update popup's "what's new" list is
# cut from CHANGELOG.md AT BUILD TIME (release_notes.rs embeds the file
# into the binary), so a release whose changelog does not open with its
# own version's bilingual section is a broken release — the popup would
# show the previous version's notes. The gate reads the first `## `
# heading's version with a single pipe-free awk (the v0.9.75 SIGPIPE
# lesson: no producer ever dies writing into a closed tail).
CHANGELOG_HEAD="$(awk '/^## /{ print $2; exit }' CHANGELOG.md 2>/dev/null || true)"
if [[ "${CHANGELOG_HEAD:-}" != "$VERSION" ]]; then
  err "CHANGELOG.md does not open with a '## $VERSION' section (found '${CHANGELOG_HEAD:-nothing}')."
  err "Every version bump lands its bilingual changelog section FIRST — see AGENTS.md (repo root)."
  exit 1
fi

# ── v0.9.52: the generation gate — a bounded SakuraDevInv ─────────────
# The inventory's target dir never garbage-collects on its own: a build
# of the SAME version+lockfile replaces its artifacts in place, but a
# version bump or a Cargo.lock drift orphans the previous generation
# (new artifact hashes; the old files stay forever). Ten delivered
# releases therefore piled ~50GB into SakuraDevInv. The gate below
# compares the inventory's recorded generation (workspace version ·
# rustc id · Cargo.lock sha) with the current one and prunes exactly the
# stale generations — surgically, so untouched dependencies keep their
# compile cache and same-version rebuilds stay incremental.
raw_rustc="$(rustc --version 2>/dev/null || true)"
RUSTC_ID="${raw_rustc%%$'\n'*}"
if [[ -z "$RUSTC_ID" ]]; then RUSTC_ID="unknown-rustc"; fi
LOCK_SHA="$(sha256sum Cargo.lock 2>/dev/null | cut -d' ' -f1 || echo no-lock-sha)"
GEN_KEY="${VERSION}|${RUSTC_ID}|${LOCK_SHA}"
GEN_FILE="$CARGO_TARGET_DIR/.sakura-generation"
LOCK_SNAP="$CARGO_TARGET_DIR/.sakura-lock-snapshot"

# The manual big red button: wipe the whole compile cache and exit.
if [[ "$PRUNE_INVENTORY" == "yes" ]]; then
  say "── --prune-inventory: wiping the compile cache ──────────────────"
  rm -rf "$CARGO_TARGET_DIR" "$GEN_FILE" "$LOCK_SNAP"
  say "✔ $CARGO_TARGET_DIR removed (the crate cache in $CARGO_HOME and the tool shed in $DEV_INV/tools stay — nothing re-downloads)."
  say "  The next build recompiles everything once and records a fresh generation."
  exit 0
fi

ARCH="${APPIMAGE_ARCH:-$(uname -m)}"
case "$ARCH" in x86_64|aarch64) ;; *) ARCH=x86_64 ;; esac

# v0.9.107: the two AppImage sheds below (appimagetool + the type-2
# runtime) are APPIMAGE-packaging needs — every other platform skips them
# entirely (the Windows cross toolchain has its own ensure, next to the
# compile step, so a windows-exe build on a network-less machine with a
# warm cache downloads nothing at all).
if [[ "$PLATFORM_CHOICE" == "appimage" ]]; then

# ── v0.9.73→v0.9.74: the TOOL SHED — SakuraDevInv/tools, EARLY ────────
# appimagetool is the only thing this script downloads. It lives in ONE
# dedicated folder — SakuraDevInv/tools/ — and the build looks THERE FIRST
# (never at $PATH first, never in the project folder, never in ~/.cache):
#   • a cached copy that is a real, non-empty, executable ELF file is
#     REUSED, and the build says so on screen (zero network use);
#   • a broken cache (a truncated download, a lost +x bit) heals itself
#     with exactly one fresh download — downloads land in a .part file,
#     are VERIFIED as a real ELF before they move in ATOMICALLY, so an
#     interrupted or hijacked download can never poison the shed;
#   • the old v0.9.14 location (SakuraDevInv/appimagetool/) is honoured:
#     a valid existing copy is ADOPTED into the shed, never re-fetched;
#   • a network failure falls back to a system appimagetool when one
#     exists (so a flaky network blocks nothing).
# v0.9.74 moved the whole shed to the EARLY preflight — BEFORE the tests,
# the compile and the packaging. The field report's experiment (“یه بار
# کامپایل کردمش بعد نت خاموش کردم دوباره کامپایل کردم و نوشت نتونسته
# دانلود کنه”) proved the old placement wrong: the download used to run
# at the very END of the build, so a first run that failed (or was
# interrupted) before packaging never cached the tool and the next
# network-less run had nothing to reuse. Ensuring the tool FIRST means
# ONE run with a network caches it for every run after, no matter where
# the rest of that build ends up.
TOOLS_DIR="$DEV_INV/tools"
mkdir -p "$TOOLS_DIR"
TOOL_NAME="appimagetool-${ARCH}.AppImage"
TOOL="$TOOLS_DIR/$TOOL_NAME"
if [[ ! -f "$TOOL" && -x "$DEV_INV/appimagetool/$TOOL_NAME" ]]; then
  mv -f "$DEV_INV/appimagetool/$TOOL_NAME" "$TOOL"
  rmdir "$DEV_INV/appimagetool" 2>/dev/null || true
  say "• appimagetool: adopted the copy already in SakuraDevInv (the old v0.9.14 location)."
fi
tool_is_valid() {
  # $1: candidate path. A usable cached appimagetool is executable,
  # non-empty, comfortably over 100KB, and starts with the ELF magic
  # every AppImage carries — anything else is a broken cache.
  [[ -x "$1" && -s "$1" ]] || return 1
  local size magic
  size="$(stat -c%s "$1" 2>/dev/null || echo 0)"
  (( size > 102400 )) || return 1
  magic="$(head -c4 "$1" 2>/dev/null | od -An -tx1 | tr -d ' \n')"
  [[ "$magic" == "7f454c46" ]]
}
if tool_is_valid "$TOOL"; then
  say "✔ appimagetool: cached in the tool shed — $TOOL (reused, nothing downloaded)."
else
  say "• appimagetool: not cached in $TOOLS_DIR — downloading it ONCE (requires network):"
  TOOL_PART="$TOOLS_DIR/.${TOOL_NAME}.part"
  rm -f "$TOOL_PART"
  CACHED="no"
  if curl -fL --proto '=https' --connect-timeout 15 --max-time 120 --retry 2 \
    -o "$TOOL_PART" \
    "https://github.com/AppImage/appimagetool/releases/download/continuous/${TOOL_NAME}"; then
    chmod +x "$TOOL_PART"
    # A hijacked 200-answer (an ISP proxy page) is NOT an appimagetool —
    # only a real, executable ELF file moves into the shed.
    if tool_is_valid "$TOOL_PART"; then
      mv -f "$TOOL_PART" "$TOOL"
      CACHED="yes"
      say "  ✔ cached and verified for every future build: $TOOL"
    fi
  fi
  if [[ "$CACHED" != "yes" ]]; then
    rm -f "$TOOL_PART"
    SYSTEM_TOOL="$(command -v appimagetool || true)"
    if [[ -n "$SYSTEM_TOOL" ]]; then
      TOOL="$SYSTEM_TOOL"
      say "  ⚠ download unusable — falling back to the system appimagetool at $TOOL."
    else
      err "✗ appimagetool could not be fetched into the shed at $TOOLS_DIR"
      err "  (the network is off, or the answer was not a real executable). Nothing was cached"
      err "  from the failed attempt — fix the network and rerun; the shed then holds it forever."
      exit 1
    fi
  fi
fi

# ── v0.9.75: the RUNTIME half of the shed ───────────────────────────────
# appimagetool (v0.9.73/74) was only HALF of what the packaging step
# needs: at the very end appimagetool also fetches the AppImage type-2
# RUNTIME from GitHub — the field report's builds ALL died on that very
# line ("Failed to download runtime: server returned status code 0"),
# AFTER the tests and the compile had already passed, wasting the whole
# run. The runtime now rides the SAME shed contract as appimagetool:
# ensured EARLY (before the tests and the compile — the v0.9.74 lesson,
# applied to the second network dependency), ELF-verified, atomic, and
# reused forever; the packaging step below passes --runtime-file so
# appimagetool NEVER touches the network at all.
# Sources, tried in order:
#   1. a valid cached runtime in SakuraDevInv/tools (zero network);
#   2. ONE bounded download attempt (short timeout, atomic, ELF-check);
#   3. OFFLINE RECOVERY — a type-2 AppImage already on this machine
#      donates its runtime: the shed's own appimagetool AppImage, earlier
#      SakuraStarter builds (Desktop, Applications, AppImages,
#      Downloads, the project folder) — newest first. A type-2 AppImage
#      is literally runtime-bytes + squashfs, so everything before the
#      squashfs magic (hsqs) IS a working runtime, verified by the same
#      ELF check before it may move into the shed.
RUNTIME_NAME="runtime-${ARCH}"
RUNTIME="$TOOLS_DIR/$RUNTIME_NAME"
runtime_is_valid() {
  # $1: candidate runtime. Non-empty, comfortably over 100KB, and starts
  # with the ELF magic — the same contract tool_is_valid holds.
  [[ -f "$1" && -s "$1" ]] || return 1
  local size magic
  size="$(stat -c%s "$1" 2>/dev/null || echo 0)"
  (( size > 102400 )) || return 1
  magic="$(head -c4 "$1" 2>/dev/null | od -An -tx1 | tr -d ' \n')"
  [[ "$magic" == "7f454c46" ]]
}
looks_type2() {
  # $1: a file that starts like a type-2 AppImage (ELF magic + the
  # 0x41 0x49 0x02 0x00 marker at offset 8) — a runtime donor candidate.
  [[ -f "$1" ]] || return 1
  local m0 m8
  m0="$(head -c4 "$1" 2>/dev/null | od -An -tx1 | tr -d ' \n')"
  [[ "$m0" == "7f454c46" ]] || return 1
  m8="$(od -An -tx1 -j8 -N4 "$1" 2>/dev/null | tr -d ' \n')"
  [[ "$m8" == "41490200" ]]
}
runtime_extract_from() {
  # $1: a type-2 AppImage; $2: destination file. Copies the runtime
  # bytes (everything before the squashfs magic) and verifies them.
  local offset
  offset="$(LC_ALL=C grep -aob -m1 -- 'hsqs' "$1" 2>/dev/null | cut -d: -f1 || true)"
  offset="${offset%%$'\n'*}"
  [[ -n "$offset" ]] || return 1
  if ! head -c "$offset" -- "$1" > "$2" 2>/dev/null; then
    rm -f "$2"
    return 1
  fi
  chmod +x "$2" 2>/dev/null || true
  runtime_is_valid "$2"
}
if runtime_is_valid "$RUNTIME"; then
  say "✔ AppImage runtime: cached in the tool shed — $RUNTIME (reused, nothing downloaded)."
else
  RUNTIME_CACHED="no"
  RUNTIME_PART="$TOOLS_DIR/.${RUNTIME_NAME}.part"
  rm -f "$RUNTIME_PART"
  say "• AppImage runtime: not cached in $TOOLS_DIR — securing it now:"
  # (2) ONE bounded, atomic, ELF-verified download attempt.
  if curl -fL --proto '=https' --connect-timeout 15 --max-time 90 --retry 2 \
    -o "$RUNTIME_PART" \
    "https://github.com/AppImage/type2-runtime/releases/download/continuous/${RUNTIME_NAME}"; then
    if runtime_is_valid "$RUNTIME_PART"; then
      mv -f "$RUNTIME_PART" "$RUNTIME"
      RUNTIME_CACHED="yes"
      say "  ✔ runtime downloaded and cached for every future build: $RUNTIME"
    fi
  fi
  if [[ "$RUNTIME_CACHED" != "yes" ]]; then
    # (3) offline recovery: a type-2 AppImage at hand donates its runtime.
    rm -f "$RUNTIME_PART"
    runtime_candidates=()
    for _src_dir in "$TOOLS_DIR" "${SAKURA_DESKTOP_DIR:-$HOME/Desktop}" \
      "$HOME/Applications" "$HOME/AppImages" "$HOME/Downloads" "$ROOT"; do
      if [[ -d "$_src_dir" ]]; then
        for _cand in "$_src_dir"/*.AppImage; do
          if [[ -f "$_cand" ]]; then runtime_candidates+=("$_cand"); fi
        done
      fi
    done
    if ((${#runtime_candidates[@]} > 0)); then
      # Newest donor first: the newest AppImage carries the newest runtime.
      runtime_order="$(printf '%s\n' "${runtime_candidates[@]}" \
        | xargs -r -d '\n' stat -c '%Y %n' 2>/dev/null | sort -rn | cut -d' ' -f2- || true)"
      while IFS= read -r _donor; do
        if [[ -z "${_donor:-}" ]]; then continue; fi
        if [[ -f "$_donor" ]] && looks_type2 "$_donor" \
          && runtime_extract_from "$_donor" "$RUNTIME_PART"; then
          mv -f "$RUNTIME_PART" "$RUNTIME"
          RUNTIME_CACHED="yes"
          say "  ✔ runtime recovered offline from: $_donor"
          break
        fi
      done <<< "$runtime_order"
    fi
    rm -f "$RUNTIME_PART"
  fi
  if [[ "$RUNTIME_CACHED" != "yes" ]]; then
    err "✗ the AppImage runtime could not be secured for the shed at $TOOLS_DIR"
    err "  (the network was unavailable and no local type-2 AppImage could donate one)."
    err "  Fix: download https://github.com/AppImage/type2-runtime/releases/download/continuous/${RUNTIME_NAME}"
    err "  and copy it to $TOOLS_DIR/$RUNTIME_NAME — every later build then reuses it offline."
    exit 1
  fi
fi

fi  # v0.9.107: end of the AppImage-only tool sheds

lock_pkg_lines() {
  # "name version" for every [[package]] section of a Cargo.lock.
  awk '/^\[\[package\]\]/{inp=1;name="";ver=""}
       inp && /^name *=/{gsub(/"/,"",$3);name=$3}
       inp && /^version *=/{gsub(/"/,"",$3);ver=$3}
       inp && /^$/{if(name!="")print name" "ver;inp=0}
       END{if(inp&&name!="")print name" "ver}' "$1" | sort -u
}

if [[ "$(cat "$GEN_FILE" 2>/dev/null || true)" == "$GEN_KEY" ]]; then
  say "• Inventory generation matches ($VERSION, same lockfile and toolchain) — incremental build, nothing stale to prune."
else
  say "• Inventory generation changed (version / toolchain / lockfile) — pruning stale artifact generations:"
  PREV_KEY="$(cat "$GEN_FILE" 2>/dev/null || true)"
  PREV_RUSTC="$(printf '%s' "$PREV_KEY" | cut -d'|' -f2)"
  PREV_VER="$(printf '%s' "$PREV_KEY" | cut -d'|' -f1)"
  if [[ -z "$PREV_RUSTC" || "$PREV_RUSTC" != "$RUSTC_ID" || ! -f "$LOCK_SNAP" ]]; then
    # First run of the bounded-inventory build (or a toolchain change):
    # nothing in the target dir is knowably reusable — one full clean
    # reclaims every piled-up generation at once. This runs exactly once
    # on an existing inventory (the ~50GB case) and never again while
    # the toolchain stays put.
    say "  • no comparable generation on record (first bounded build or new rustc) — full cargo clean."
    cargo clean -q 2>/dev/null || true
  else
    if [[ "$PREV_VER" != "$VERSION" ]]; then
      say "  • workspace ${PREV_VER} → ${VERSION}: cargo clean --workspace (our crates' every generation; the dependency cache stays)."
      cargo clean --workspace -q 2>/dev/null || true
    fi
    if ! cmp -s "$LOCK_SNAP" Cargo.lock; then
      # Dependency drift: surgical clean of ONLY the packages whose
      # version changed (or that entered/left the lockfile). Every
      # untouched dependency keeps its compiled artifacts.
      OLD_L="$(lock_pkg_lines "$LOCK_SNAP")"
      NEW_L="$(lock_pkg_lines Cargo.lock)"
      CHANGED="$(comm -13 <(printf '%s\n' "$OLD_L") <(printf '%s\n' "$NEW_L") | awk 'NF{print $1}' | grep -vE '^(sakura-)?starter-' || true)"
      LEFT="$(comm -23 <(printf '%s\n' "$OLD_L") <(printf '%s\n' "$NEW_L") | awk 'NF{print $1}' | grep -vE '^(sakura-)?starter-' || true)"
      if [[ -n "${CHANGED// }" ]]; then
        say "  • dependency drift — surgical clean of: $(printf '%s ' $CHANGED)"
        for P in $CHANGED; do
          cargo clean -p "$P" -q 2>/dev/null \
            || rm -rf "$CARGO_TARGET_DIR"/debug/build/"$P" "$CARGO_TARGET_DIR"/release/build/"$P"
        done
      fi
      if [[ -n "${LEFT// }" ]]; then
        # Packages that left the lockfile cannot be resolved by cargo
        # clean -p any more — remove their build dirs directly.
        say "  • left the lockfile (build dirs removed): $(printf '%s ' $LEFT)"
        for P in $LEFT; do
          rm -rf "$CARGO_TARGET_DIR"/debug/build/"$P" "$CARGO_TARGET_DIR"/release/build/"$P"
        done
      fi
    fi
  fi
  mkdir -p "$CARGO_TARGET_DIR"
  printf '%s' "$GEN_KEY" > "$GEN_FILE"
  cp -f Cargo.lock "$LOCK_SNAP"
  say "  • fresh generation recorded: $VERSION."
fi

# ── v0.9.52: free-disk preflight ───────────────────────────────────────
# A full test+release build transiently needs several GB in the inventory
# (debug test binaries + release artifacts); running out mid-compile is
# the classic "ld: bus error" crash. Warn loudly before that happens.
AVAIL_MB="$(df -Pm "$DEV_INV" 2>/dev/null | awk 'NR==2{print $4}')"
if [[ -n "${AVAIL_MB:-}" ]] && (( AVAIL_MB < 5000 )); then
  say "⚠ Only ${AVAIL_MB}MB free on $DEV_INV's filesystem — a full build needs several GB."
  say "  Free space (or run ./build.sh --prune-inventory on a stale cache) before continuing."
fi

# ── Tests ────────────────────────────────────────────────────────────────────
if [[ "$RUN_TESTS" == "yes" ]]; then
  say ""
  say "── cargo test ────────────────────────────────────────────────────────"
  # v0.9.78: the contract batteries pin the COMPLETE product, so tests
  # always run in the full (both) variant regardless of the packaging
  # choice below — a TUI-only build on a headless machine may not even be
  # able to compile the GUI crate's tests, and a GUI-only build has no
  # reason to demand the TUI's.
  TEST_PACKAGES=(--workspace)
  case "$FRONTEND_VARIANT" in
    gui) TEST_PACKAGES=(-p sakura-starter-core -p sakura-starter-gui) ;;
    tui) TEST_PACKAGES=(-p sakura-starter-core -p sakura-starter-tui) ;;
  esac
  if [[ "${TEST_PACKAGES[0]}" == "--workspace" ]]; then
    cargo test --locked --all-targets
  else
    cargo test --locked "${TEST_PACKAGES[@]}" --all-targets
  fi
fi

# ── v0.9.107: the WINDOWS CROSS TOOLCHAIN ENSURE ──────────────────────
# The windows-exe build on a Linux host needs three things, resolved in
# the shed's own download-once contract:
#   1. the Rust std for x86_64-pc-windows-gnu (rustup target add — a
#      no-op when already installed);
#   2. a C toolchain the cc crates can call — a SYSTEM mingw-w64
#      (x86_64-w64-mingw32-gcc on PATH) wins; otherwise the shed fetches
#      llvm-mingw ONCE (a clang+lld+mingw-w64-libraries bundle), prunes
#      the architectures this project never builds and reuses it forever;
#   3. the gcc-compat pair — rustc's windows-gnu link line asks for
#      -lgcc/-lgcc_eh, which real mingw ships but a clang toolchain does
#      not: libgcc.a ← compiler-rt's builtins, libgcc_eh.a ← mingw-w64's
#      libunwind (Rust's own unwinder rides in the sysroot rlibs; the
#      stub only satisfies the -l resolution). System mingw needs none
#      of this.
WINDOWS_GNU_TRIPLE="x86_64-pc-windows-gnu"
LLVM_MINGW_VERSION="20261104"
LLVM_MINGW_TARBALL="llvm-mingw-${LLVM_MINGW_VERSION}-ucrt-ubuntu-22.04-x86_64.tar.xz"
LLVM_MINGW_URL="https://github.com/mstorsjo/llvm-mingw/releases/download/${LLVM_MINGW_VERSION}/${LLVM_MINGW_TARBALL}"
WINDOWS_TOOLS_DIR="$DEV_INV/tools"
ensure_windows_cross_toolchain() {
  # (1) the Rust target — rustup prints "info: downloading" the first
  # time and nothing at all once installed.
  if command -v rustup >/dev/null 2>&1; then
    if ! rustup target list --installed 2>/dev/null | grep -qx "$WINDOWS_GNU_TRIPLE"; then
      say "• Rust target $WINDOWS_GNU_TRIPLE: installing (one-time; needs network)."
      rustup target add "$WINDOWS_GNU_TRIPLE" \
        || { err "✗ could not install the $WINDOWS_GNU_TRIPLE target (rustup)."; exit 1; }
    else
      say "✔ Rust target $WINDOWS_GNU_TRIPLE: already installed."
    fi
  else
    # A non-rustup toolchain (distro rustc): the target must be present
    # already — let the compile fail with its own clear message if not.
    say "• rustup not found — assuming the toolchain already carries $WINDOWS_GNU_TRIPLE."
  fi

  # (2) the C toolchain. System mingw first — nothing downloads.
  if command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
    say "✔ C toolchain: the system mingw-w64 (x86_64-w64-mingw32-gcc)."
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="x86_64-w64-mingw32-gcc"
    return 0
  fi

  mkdir -p "$WINDOWS_TOOLS_DIR"
  LLVM_MINGW_DIR="$WINDOWS_TOOLS_DIR/${LLVM_MINGW_TARBALL%.tar.xz}"
  if [[ -x "$LLVM_MINGW_DIR/bin/x86_64-w64-mingw32-gcc" ]] \
    && "$LLVM_MINGW_DIR/bin/x86_64-w64-mingw32-gcc" --version >/dev/null 2>&1; then
    say "✔ C toolchain: llvm-mingw cached in the tool shed — $LLVM_MINGW_DIR (reused, nothing downloaded)."
  else
    say "• C toolchain: no system mingw-w64 — fetching llvm-mingw into the shed ONCE (needs network):"
    rm -rf "$LLVM_MINGW_DIR"
    PART="$WINDOWS_TOOLS_DIR/.${LLVM_MINGW_TARBALL}.part"
    rm -f "$PART"
    if ! curl -fL --proto '=https' --connect-timeout 15 --max-time 600 --retry 2 \
      -o "$PART" "$LLVM_MINGW_URL"; then
      rm -f "$PART"
      err "✗ llvm-mingw could not be fetched ($LLVM_MINGW_URL)."
      err "  Alternative: install mingw-w64 (Debian/Ubuntu: sudo apt install gcc-mingw-w64-x86-64;"
      err "  Arch: sudo pacman -S mingw-w64-gcc; Fedora: sudo dnf install mingw64-gcc) and rerun."
      exit 1
    fi
    if ! tar xf "$PART" -C "$WINDOWS_TOOLS_DIR"; then
      rm -f "$PART"
      err "✗ the downloaded llvm-mingw tarball did not extract — nothing was cached."
      exit 1
    fi
    rm -f "$PART"
    # Only the x86_64 target rides along — the bundle's other
    # architectures (aarch64/armv7/i686, ~700MB extracted) are dead
    # weight for this project.
    rm -rf "$LLVM_MINGW_DIR/aarch64-w64-mingw32" \
           "$LLVM_MINGW_DIR/armv7-w64-mingw32" \
           "$LLVM_MINGW_DIR/i686-w64-mingw32"
    "$LLVM_MINGW_DIR/bin/x86_64-w64-mingw32-gcc" --version >/dev/null 2>&1 || {
      err "✗ the extracted llvm-mingw does not run on this machine."
      exit 1
    }
    say "  ✔ cached and verified for every future build: $LLVM_MINGW_DIR"
  fi

  # (3) the gcc-compat pair for the clang toolchain.
  COMPAT_DIR="$LLVM_MINGW_DIR/x86_64-w64-mingw32/lib/gcc-compat"
  LLVM_AR="$LLVM_MINGW_DIR/bin/llvm-ar"
  [[ -x "$LLVM_AR" ]] || LLVM_AR="$LLVM_MINGW_DIR/bin/x86_64-w64-mingw32-llvm-ar"
  BUILTINS_LIB=""
  for _rt in "$LLVM_MINGW_DIR"/lib/clang/*/lib/windows/libclang_rt.builtins-x86_64.a; do
    [[ -f "$_rt" ]] && BUILTINS_LIB="$_rt"
  done
  UNWIND_LIB="$LLVM_MINGW_DIR/x86_64-w64-mingw32/lib/libunwind.a"
  if [[ -f "$COMPAT_DIR/libgcc.a" && -f "$COMPAT_DIR/libgcc_eh.a" ]]; then
    say "✔ gcc-compat pair: cached in the shed ($COMPAT_DIR)."
  elif [[ -n "$BUILTINS_LIB" && -f "$UNWIND_LIB" && -x "$LLVM_AR" ]]; then
    mkdir -p "$COMPAT_DIR"
    cp -f "$BUILTINS_LIB" "$COMPAT_DIR/libgcc.a"
    cp -f "$UNWIND_LIB" "$COMPAT_DIR/libgcc_eh.a"
    say "✔ gcc-compat pair: built (libgcc.a ← compiler-rt builtins, libgcc_eh.a ← mingw libunwind)."
  else
    err "✗ the llvm-mingw bundle is missing expected pieces (builtins/unwind/ar)."
    exit 1
  fi

  # The cross build's whole environment: the mingw bin dir rides FIRST so
  # cc-rs, rustc's raw-dylib dlltool and the linker all resolve, the
  # linker is the mingw gcc driver (crt + import libraries + search
  # paths), and the compat dir answers -lgcc/-lgcc_eh.
  export PATH="$LLVM_MINGW_DIR/bin:$PATH"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="x86_64-w64-mingw32-gcc"
  export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-L native=$COMPAT_DIR"
}

# v0.9.108: the WebView2 loader's STATIC archive — the vendored
# webview2-com-sys patch (see Cargo.toml's [patch.crates-io]) links
# WebView2LoaderStatic on every target. lld (the llvm-mingw toolchain)
# resolves NAME.lib straight from the crate's own build-script out dir,
# but a SYSTEM mingw's GNU ld only tries the lib*.a / *.a spellings, so
# the shed carries an .a-named twin of the vendored .lib for exactly
# that — one copy, reused by every later build.
#
# The MSVC-compiled static loader also needs a handful of MSVC CRT
# helpers mingw does not ship (the /GS cookie, the _Init_thread
# thread-safe-static family, the nothrow new/delete pair) —
# vendor/msvcrt-compat/msvcrt_compat.c emulates them, compiled here with
# whichever C toolchain is in play and linked as a plain object.
WEBVIEW2_STATIC_DIR="$DEV_INV/tools/webview2-static"
MSVCRT_COMPAT_SRC="$ROOT/vendor/msvcrt-compat/msvcrt_compat.c"
ensure_webview2_static_shim() {
  mkdir -p "$WEBVIEW2_STATIC_DIR"
  cp -f "$ROOT/vendor/webview2-com-sys/x64/WebView2LoaderStatic.lib" \
    "$WEBVIEW2_STATIC_DIR/libWebView2LoaderStatic.a"
  # Compile the MSVC-compat shim (the C compiler is on PATH by now: the
  # shed's mingw clang or the system mingw-w64 gcc).
  local cc
  if command -v x86_64-w64-mingw32-clang >/dev/null 2>&1; then
    cc=x86_64-w64-mingw32-clang
  else
    cc=x86_64-w64-mingw32-gcc
  fi
  "$cc" -c -O2 -o "$WEBVIEW2_STATIC_DIR/msvcrt_compat.o" "$MSVCRT_COMPAT_SRC" \
    || { err "✗ the MSVC-compat shim did not compile ($cc)."; exit 1; }
  say "✔ MSVC-compat shim: compiled ($cc) — the static loader's CRT helpers ride in."
}

# ── Compile ──────────────────────────────────────────────────────────────────
say ""
say "── cargo build ($PROFILE) ─────────────────────────────────────────────"
if [[ "$PROFILE" == "release" ]]; then
  BUILD_ARGS=(--release)
else
  BUILD_ARGS=()
fi
# One workspace, three binaries: the launcher plus both frontends share this
# revision and SemVer (Blueprint §21.8). The launcher dispatches --gui/--tui,
# and the artifact below carries all three.
# v0.9.78: the FRONTEND VARIANT cuts the compile list — and SAKURA_VARIANT
# rides the cargo invocation so every crate's build.rs emits the matching
# compile-time cfg (the switch button and F1 compile out of single-frontend
# builds; an unset value keeps the historical full build).
# v0.9.108: the Windows artifact is the GUI ALONE («فقط gui کامپایل بشه
# ویندوز») — no launcher, no TUI binary, exactly one exe.
BINS=(sakura-starter sakura-starter-gui sakura-starter-tui)
BUILD_BINS=(--bin sakura-starter --bin sakura-starter-gui --bin sakura-starter-tui)
case "$FRONTEND_VARIANT" in
  gui)
    BINS=(sakura-starter sakura-starter-gui)
    BUILD_BINS=(--bin sakura-starter --bin sakura-starter-gui)
    ;;
  tui)
    BINS=(sakura-starter sakura-starter-tui)
    BUILD_BINS=(--bin sakura-starter --bin sakura-starter-tui)
    ;;
esac
if [[ "$PLATFORM_CHOICE" == "windows-exe" ]]; then
  BINS=(sakura-starter-gui)
  BUILD_BINS=(--bin sakura-starter-gui)
fi

# v0.9.108: the PLATFORM decides HOW the binaries come to be. The AppImage
# (and a Windows-exe build on a Windows host) compiles for THIS machine as
# it always did. A windows-exe build on a Linux host CROSS-COMPILES through
# the x86_64-pc-windows-gnu target, and that path first ensures its
# toolchain (the shed's own contract).
EXE_SUFFIX=""
CARGO_TARGET_FLAGS=()
if [[ "$PLATFORM_CHOICE" == "windows-exe" ]]; then
  if [[ "$OS" == "MINGW"* || "$OS" == "MSYS"* || "$OS" == "CYGWIN"* || "$OS" == "Windows"* ]]; then
    # A Windows host builds natively — the exes land in the plain profile
    # dir with their .exe names.
    EXE_SUFFIX=".exe"
  else
    ensure_windows_cross_toolchain
    ensure_webview2_static_shim
    CARGO_TARGET_FLAGS=(--target "$WINDOWS_GNU_TRIPLE")
    EXE_SUFFIX=".exe"
    # The shed's static WebView2 dir rides the link search AFTER whatever
    # the toolchain ensure already exported (the gcc-compat pair), and the
    # MSVC-compat shim links as a plain object.
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="${CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS:-} -L native=$WEBVIEW2_STATIC_DIR -C link-arg=$WEBVIEW2_STATIC_DIR/msvcrt_compat.o"
  fi
fi
SAKURA_VARIANT="$FRONTEND_VARIANT" cargo build --locked "${BUILD_ARGS[@]}" "${CARGO_TARGET_FLAGS[@]}" "${BUILD_BINS[@]}"
BINDIR="$CARGO_TARGET_DIR/release"
[[ "$PROFILE" == "debug" ]] && BINDIR="$CARGO_TARGET_DIR/debug"
# The cross build's exes live one target-triple dir deeper — the triple
# rides CARGO_TARGET_FLAGS[1] ("--target" is its own word).
if [[ ${#CARGO_TARGET_FLAGS[@]} -gt 1 ]]; then
  BINDIR="$CARGO_TARGET_DIR/${CARGO_TARGET_FLAGS[1]}/${PROFILE}"
fi
for B in "${BINS[@]}"; do
  BPATH="$BINDIR/$B$EXE_SUFFIX"
  [[ -f "$BPATH" ]] || { err "Expected binary not found: $BPATH"; exit 1; }
  say "Binary: $BPATH ($(du -h "$BPATH" | cut -f1))"
done

# ── v0.9.108: the PLATFORM PACKAGING DISPATCH ─────────────────────────
# The AppImage packaging below stays the AppImage's own — the Windows
# build delivers its ONE bare exe here, then jumps straight to the shared
# budget report. (The macOS .app bundle is RETIRED — v0.9.108: «نسخه ی مک
# هم نیاز نداره».)
ARTIFACT_PATH=""
if [[ "$PLATFORM_CHOICE" == "windows-exe" ]]; then
  # ── The ONE-FILE Windows exe ────────────────────────────────────────
  # (a field report: «برای ویندوز هم الان چندتا فایل مختلف میده … بیا تک
  # فایلش کن و فقط gui کامپایل بشه ویندوز … سعی کن خروجی ویندوز یدونه .exe
  # ساده و خالی باشه بدون هیچ پوشه ای دقیقا مثل فایلی که برای لینوکس
  # .appimage عه») — the GUI exe alone: no folder, no zip, no README, no DLL
  # sidecar. The WebView2 loader rides INSIDE the exe (the vendored
  # webview2-com-sys patch links the crate's own WebView2LoaderStatic.lib on
  # every target), and Windows 10/11 ships the WebView2 runtime itself.
  WINDOWS_DESKTOP="${SAKURA_DESKTOP_DIR:-$HOME/Desktop}"
  if ! mkdir -p "$WINDOWS_DESKTOP" 2>/dev/null || [[ ! -w "$WINDOWS_DESKTOP" ]]; then
    WINDOWS_DESKTOP="$HOME"
  fi
  say ""
  say "── Delivering the Windows exe ────────────────────────────────────"
  GUI_EXE="$BINDIR/sakura-starter-gui.exe"
  [[ -f "$GUI_EXE" ]] || { err "Expected the GUI exe not found: $GUI_EXE"; exit 1; }
  # The single-file PROOF: the import table must NOT carry WebView2Loader.
  # The DLL name rides the import table as an ASCII NUL-terminated string,
  # so a byte scan for that exact form answers it with no PE tooling —
  # and it cannot false-positive on the embedded changelog text (those
  # strings are never NUL-terminated).
  WEBVIEW2_IMPORT="no"
  if command -v rg >/dev/null 2>&1; then
    rg -a -q 'WebView2Loader\.dll\x00' "$GUI_EXE" 2>/dev/null && WEBVIEW2_IMPORT="yes"
  elif grep -aqP 'WebView2Loader\.dll\x00' "$GUI_EXE" 2>/dev/null; then
    WEBVIEW2_IMPORT="yes"
  else
    if python3 - "$GUI_EXE" <<'PYCHK'
import sys
data = open(sys.argv[1], "rb").read()
sys.exit(0 if data.count(b"WebView2Loader.dll\x00") else 1)
PYCHK
    then
      WEBVIEW2_IMPORT="yes"
    fi
  fi
  if [[ "$WEBVIEW2_IMPORT" == "yes" ]]; then
    err "⚠ The exe still IMPORTS WebView2Loader.dll — the static link did not take."
    err "  Degrading loudly: the DLL is copied BESIDE the exe so the app still"
    err "  runs; check the vendor/webview2-com-sys patch and rebuild for the"
    err "  one-file artifact."
    cp -f "$ROOT/vendor/webview2-com-sys/x64/WebView2Loader.dll" "$WINDOWS_DESKTOP/"
  else
    say "✔ WebView2Loader: linked statically INSIDE the exe — no DLL sidecar, one bare file."
  fi
  WIN_EXE_NAME="SakuraStarter-$VERSION-windows-x86_64.exe"
  cp -f "$GUI_EXE" "$WINDOWS_DESKTOP/$WIN_EXE_NAME"
  mkdir -p "$ROOT/dist"
  cp -f "$GUI_EXE" "$ROOT/dist/$WIN_EXE_NAME"
  ARTIFACT_PATH="$WINDOWS_DESKTOP/$WIN_EXE_NAME"
  say "Windows exe: $ARTIFACT_PATH ($(du -h "$ARTIFACT_PATH" | cut -f1))"
  say "             $ROOT/dist/$WIN_EXE_NAME"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$ARTIFACT_PATH"
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$ARTIFACT_PATH"
  fi
fi

# The AppImage path continues below — untouched.
if [[ "$PLATFORM_CHOICE" == "appimage" ]]; then

# ── AppImage packaging (the only artifact) ──────────────────────────────
# v0.9.14: the finished AppImage lands on the DESKTOP. The staging AppDir
# stays in a throwaway temp dir; nothing build-related is written into the
# project folder.
DESKTOP_DIR="${SAKURA_DESKTOP_DIR:-$HOME/Desktop}"
if ! mkdir -p "$DESKTOP_DIR" 2>/dev/null || [[ ! -w "$DESKTOP_DIR" ]]; then
  say "• Cannot write to $DESKTOP_DIR — falling back to $HOME"
  DESKTOP_DIR="$HOME"
fi


say ""
say "── Assembling AppImage ───────────────────────────────────────────────"
# v0.9.52: the staging dir is a FIXED folder inside the dev inventory —
# wiped before the build and trap-cleaned on exit (success OR failure).
# The old `mktemp -d` staging leaked one full AppDir (three binaries +
# bundled libs, ~100MB) into /tmp on EVERY build, forever.
STAGE="$DEV_INV/appimage-staging"
rm -rf "$STAGE"
mkdir -p "$STAGE"
trap 'rm -rf "$STAGE"' EXIT
# v0.9.75: Ctrl-C now cleans the staging dir too — the EXIT trap alone
# does not run when a signal terminates the shell, and one interrupted
# build used to leave a full ~100MB AppDir inside the inventory.
trap 'rm -rf "$STAGE"; exit 130' INT TERM
APPDIR="$STAGE/SakuraStarter.AppDir"
mkdir -p "$APPDIR/usr/bin"
# The AppImage carries the launcher and BOTH frontends (§21.8); --gui/--tui
# dispatch works without a Rust toolchain on the target.
# v0.9.78: a single-frontend variant copies just its own pair — the other
# binary is not built at all, so it cannot ride along.
for B in "${BINS[@]}"; do
  cp "$BINDIR/$B" "$APPDIR/usr/bin/$B"
done

# ── v0.9.46→v0.9.53: bundle the small runtime-only shared libraries ─────
# v0.9.68: this whole section (and the vendor merge, the rtld harvest and
# the self-check below) is the BUNDLE mode's own work — a --native build
# deliberately takes everything from the system (the report's "کامپایل
# بشه روی کامپیوتر خودت برای کامپیوتر خودت یعنی از منابع و لایبری های
# سیستم بگیره"), so nothing bundles and AppRun stays the plain classic
# exec. The runtime falls back across BOTH sides either way: bundled
# first, then the system, and a miss on both sides opens the TUI's
# Library errors screen (see services/libprobe.rs in starter-core).
# A field report: on a target machine without the xdotool runtime
# package the AppImage dies at launch with
#   "error while loading shared libraries: libxdo.so.4: cannot open
#    shared object file: No such file or directory".
# libxdo enters the binary through muda (the tray/menu backend the
# desktop frontends ride) and is small enough to carry inside the
# AppImage: every libxdo.so.* the compiled binaries actually link is
# copied into AppDir/usr/lib, and AppRun prepends that directory to
# LD_LIBRARY_PATH so the dynamic loader finds it wherever the AppImage
# runs. The heavyweight platform libs (gtk, webkit2gtk…) stay
# system-provided by design — only the small always-safe leaf libraries
# are bundled (extend BUNDLE_LIB_PATTERNS if another field report
# names one).
#
# v0.9.53: the SAME field report walked a v0.9.42 AppImage on a Mint X11
# machine and ldd reported THREE not-found leaves:
#   libxdo.so.4 => not found
#   libssl.so.4 => not found
#   libcrypto.so.4 => not found
# libssl/libcrypto enter the GUI binary through tungstenite's
# native-tls (Dioxus desktop's own websocket transport), and the build
# machine's OpenSSL soname (so.4 there, so.3 on Mint-era stacks) has to
# ride WITH the AppImage or the friend's machine dies at launch exactly
# like the xdotool case. The allowlist therefore grows libssl.so.* and
# libcrypto.so.*, and the bundling now walks ONE RECURSION DEEP: the
# bundled libs' OWN NEEDED leaf libs that match the allowlist (libcrypto
# wants libz on many stacks) are pulled in too, so the bundle is
# self-contained at the leaf level. glibc/gtk/webkit NEVER ride along.
BUNDLE_LIB_PATTERNS=("libxdo.so.*" "libssl.so.*" "libcrypto.so.*" "libz.so.*")
bundle_needed_libs() {
  # $1: the binary or library to walk. Prints "path basename" pairs for
  # every NEEDED entry the loader resolves AND the allowlist names.
  ldd "$1" 2>/dev/null | awk '/=> \/|^\//{for(i=3;i<=NF;i++) if ($i ~ /^\//) print $i}' \
  | while IFS= read -r LIBPATH; do
    [[ -f "$LIBPATH" ]] || continue
    LIBNAME="$(basename "$LIBPATH")"
    for PATTERN in "${BUNDLE_LIB_PATTERNS[@]}"; do
      if [[ "$LIBNAME" == $PATTERN ]]; then
        printf '%s %s\n' "$LIBPATH" "$LIBNAME"
        break
      fi
    done
  done
}
copy_bundle_lib() {
  # $1: resolved path, $2: basename. Copies once (dedup), reports.
  if [[ ! -f "$APPDIR/usr/lib/$2" ]]; then
    cp -L "$1" "$APPDIR/usr/lib/$2"
    say "  bundled library: $2"
  fi
}
mkdir -p "$APPDIR/usr/lib"
BUNDLING="no"
if [[ "$BUILD_MODE" == "bundle" ]]; then
  BUNDLING="yes"
fi

# ── v0.9.65: the PROJECT-CARRIED library folder ─────────────────────────────
# A field report: "put the libraries in the project folder this time, and
# when compiling with build.sh put them into the .appimage from the project
# folder" — vendor/appimage-libs/ is that folder. Every *.so* file in it is
# copied into AppDir/usr/lib VERBATIM, before the build-host walk below, so
# a library harvested once travels with the project and every later build
# embeds it without depending on this machine's package layout. This is
# exactly the fix for a friend whose machine lacks libxdo.so.4 / libssl.so.4 /
# libcrypto.so.4: those sonames only exist on newer stacks, and the ones
# the BINARY was actually linked against are the ones that must ride along.
VENDOR_LIBS="$ROOT/vendor/appimage-libs"
if [[ "$BUNDLING" == "yes" && -d "$VENDOR_LIBS" ]]; then
  VENDORED=0
  for VLIB in "$VENDOR_LIBS"/*.so*; do
    [[ -f "$VLIB" ]] || continue
    if [[ ! -f "$APPDIR/usr/lib/$(basename "$VLIB")" ]]; then
      cp -L "$VLIB" "$APPDIR/usr/lib/"
      say "  vendored from the project: $(basename "$VLIB")"
      VENDORED=$((VENDORED + 1))
    fi
  done
  ((VENDORED == 0)) && say "  vendor/appimage-libs: no libraries carried (empty folder — see its README)"
fi

if [[ "$BUNDLING" == "yes" ]]; then
  for BIN in "$APPDIR"/usr/bin/*; do
    [[ -f "$BIN" ]] || continue
    # Resolve every NEEDED entry the loader actually links…
    while read -r LIBPATH LIBNAME; do
      copy_bundle_lib "$LIBPATH" "$LIBNAME"
    done < <(bundle_needed_libs "$BIN")
  done
  # …and ONE recursion deep into the bundled libraries themselves, so
  # their own leaf dependencies (libcrypto → libz) ride along too.
  for BUNDLED in "$APPDIR"/usr/lib/*; do
    [[ -f "$BUNDLED" ]] || continue
    while read -r LIBPATH LIBNAME; do
      copy_bundle_lib "$LIBPATH" "$LIBNAME"
    done < <(bundle_needed_libs "$BUNDLED")
  done
else
  say "• Native build: the system provides every library (nothing bundled)."
fi

# ── v0.9.67: the bundled RUNTIME LOADER harvest (glibc rides along) ───
# v0.9.68: BUNDLE mode only — a native build wants the HOST's loader and
# libc (that is the whole point of compiling for this machine).
# The build host's dynamic loader + its matched glibc go to usr/lib/rtld/.
# Everything the binary needs from the glibc family is harvested from the
# SAME machine that compiled it (loader and libc must stay a matched pair);
# the leaf libraries above stay in usr/lib/ and resolve AFTER the rtld dir
# through --library-path. glibc deliberately never lands in usr/lib itself
# and never in vendor/appimage-libs (the SAKURA_VENDOR_LIBS harvest below
# iterates FILES of usr/lib and skips the rtld subdirectory) — a glibc that
# rode LD_LIBRARY_PATH would leak into HOST children (ssh, gio, terminals)
# and poison them with a mismatched libc.
RTLD_DIR="$APPDIR/usr/lib/rtld"
RTLD_LIBPATTERNS=("libc.so.6" "libm.so.6" "libgcc_s.so.1" "libpthread.so.0"
  "libdl.so.2" "librt.so.1" "libresolv.so.2" "libutil.so.1" "libanl.so.1")
APPINTERP=""
if [[ "$BUNDLING" != "yes" ]]; then
  say "• Native build: the system loader and libc launch the payload."
elif command -v readelf >/dev/null 2>&1; then
  for BIN in "$APPDIR"/usr/bin/*; do
    [[ -f "$BIN" ]] || continue
    CAND="$(readelf -l "$BIN" 2>/dev/null \
      | sed -n 's/.*Requesting program interpreter: \(.*\)\]/\1/p' | head -n1 || true)"
    # `if` (not `&&`): a bin without an interpreter must not end the loop
    # non-zero under `set -euo pipefail`.
    if [[ -n "${CAND:-}" ]]; then
      APPINTERP="$CAND"
      break
    fi
  done
else
  say "⚠ readelf not found — the bundled runtime loader cannot be assembled;"
  say "  the AppImage falls back to the host's dynamic loader (v0.9.65 behaviour)."
fi
if [[ -n "$APPINTERP" && -f "$APPINTERP" ]]; then
  mkdir -p "$RTLD_DIR"
  cp -L "$APPINTERP" "$RTLD_DIR/$(basename "$APPINTERP")"
  say "  bundled runtime loader: $(basename "$APPINTERP") (from $APPINTERP)"
  # The glibc family the binaries actually NEED, straight from this
  # machine's resolver so the pair always matches the loader above.
  copy_rtld_lib() {
    if [[ -n "${2:-}" && ! -f "$RTLD_DIR/$2" ]]; then
      cp -L "$1" "$RTLD_DIR/$2"
      say "  bundled glibc family: $2"
    fi
  }
  for BIN in "$APPDIR"/usr/bin/*; do
    [[ -f "$BIN" ]] || continue
    ldd "$BIN" 2>/dev/null \
      | awk '/=> \/|^\//{for(i=3;i<=NF;i++) if ($i ~ /^\//) print $i}' \
      | while IFS= read -r LIBPATH; do
        [[ -f "$LIBPATH" ]] || continue
        LIBNAME="$(basename "$LIBPATH")"
        # `if` (not `&&`) so the loop body never ends non-zero under
        # `set -euo pipefail` — a failed match must not kill the build.
        for PATTERN in "${RTLD_LIBPATTERNS[@]}"; do
          if [[ "$LIBNAME" == "$PATTERN" ]]; then
            printf '%s %s\n' "$LIBPATH" "$LIBNAME"
            break
          fi
        done
      done | while read -r LIBPATH LIBNAME; do
        copy_rtld_lib "$LIBPATH" "$LIBNAME"
      done
  done
  # Best-effort dlopen companions from the loader's own directory: glibc
  # dlopens libgcc_s for backtrace/cancellation, and pre-2.34 glibcs keep
  # nss_files/nss_dns as separate modules. Present on modern glibc: absent
  # (merged into libc) — copying is skipped silently.
  INTERP_DIR="$(dirname "$APPINTERP")"
  for EXTRA in libgcc_s.so.1 libnss_files.so.2 libnss_dns.so.2; do
    CAND="$(find "$INTERP_DIR" -maxdepth 2 -name "$EXTRA" -print -quit 2>/dev/null || true)"
    # `if` (not `&&`): a missing companion must not end the loop non-zero
    # under `set -euo pipefail`.
    if [[ -n "${CAND:-}" && -f "$CAND" ]]; then
      copy_rtld_lib "$CAND" "$EXTRA"
    fi
  done
else
  if [[ -n "${APPINTERP:-}" ]]; then
    say "⚠ interpreter $APPINTERP not readable — the bundled loader is skipped."
  fi
fi
# The basename AppRun embeds (defined once, before the AppRun heredoc that
# interpolates it and before the self-check that names the file).
APPINTERP_BASENAME="${APPINTERP:+$(basename "$APPINTERP")}"

# v0.9.65: the HARVEST — the same field report's other half. With
# SAKURA_VENDOR_LIBS=1 the build copies every library it just bundled
# from THIS machine back into vendor/appimage-libs/, so the project folder
# carries them from now on and future builds embed them even on a machine
# whose package layout changes. The harvested files are the exact sonames
# the compiled binaries link — version-locked by construction.
if [[ "${SAKURA_VENDOR_LIBS:-0}" == "1" && "$BUNDLING" == "yes" ]]; then
  mkdir -p "$VENDOR_LIBS"
  for BUNDLED in "$APPDIR"/usr/lib/*; do
    [[ -f "$BUNDLED" ]] || continue
    cp -L "$BUNDLED" "$VENDOR_LIBS/"
  done
  say "  harvested $(ls "$VENDOR_LIBS" | wc -l) bundled librar(y|ies) into $VENDOR_LIBS"
fi

# v0.9.12: the AppImage icon is the ONE app icon — assets/icon.png first,
# then the legacy neutral fallbacks, then the old embedded flower.
if [[ -f assets/icon.png ]]; then
  cp assets/icon.png "$APPDIR/sakura-starter.png"
elif [[ -f assets/icon.ico ]]; then
  cp assets/icon.ico "$APPDIR/sakura-starter.png"
elif [[ -f assets/icon ]]; then
  cp assets/icon "$APPDIR/sakura-starter.png"
else
  # Same embedded fallback flower icon the legacy packager used.
  base64 -d > "$APPDIR/sakura-starter.png" <<'ICON'
iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAYAAACqaXHeAAABTUlEQVR4nO3UQQ7CMAwEwHeg3vkuD+GRRT0CUZp417Ed25KvYWebcDye51FbW1tbW1u7ZM/Xe2itc1r7d+1h1h+hi5lsiN9bB5JcqN9LD9JMLL9lB0gmpt+iA0aeXe0r74BX+wq/Z/tIxkh2T/4o9ru8Gey93BHsXvxWdpa/ZdD2M3pj2ZE7gGb24pfcAUZOL/am/xogt/b7UdneDOZlvD2THgZGIwvip+WYGHb/bP90H5Ih3jtt/20nCf1fXST2Q7OBP+v3z/T+s/3/i3JMDPxbRD/zO8zaWVnM3aMdDOaN6v/7jc47Z2Z0cfdbflJuDTvbLz0fzYz4mR0g50pzo3aWHz2X4Yjsj9wB88xoHWh0mt0fpQPNNxWhA22/5w603lOUDlbZPXaw8ttb2lsW1vuJYv81rfJbW5l3Jptd4rfOa+W3zllbW1tbu+d+AKOzsaDBIUAdAAAAAElFTkSuQmCC
ICON
fi
# v0.9.78: the desktop entry follows the variant — a TUI-only AppImage
# launches inside a terminal emulator (Terminal=true), while the complete
# and GUI-only builds keep the ordinary window launch.
# v0.2.0 (AppID law, Blueprint §23.10): every literal `sakura-starter`
# below IS the AppID derivation — the Core's APP_SLUG (`sakura-<APP_ID>`,
# the product name's second word). A renaming product re-cuts these names
# together with the Core constants; the AppID coherence contract test
# fails until every slot agrees, and this script's names must follow it.
if [[ "$FRONTEND_VARIANT" == "tui" ]]; then
  cat > "$APPDIR/sakura-starter.desktop" <<'DESKTOP_TUI'
[Desktop Entry]
Type=Application
Name=Sakura Starter
GenericName=Application Base
Comment=The Sakura family's shared application base (terminal interface)
Exec=sakura-starter
Icon=sakura-starter
Terminal=true
Categories=Development;Utility;
StartupWMClass=sakura-starter
DESKTOP_TUI
else
  cat > "$APPDIR/sakura-starter.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=Sakura Starter
GenericName=Application Base
Comment=The Sakura family's shared application base
Exec=sakura-starter
Icon=sakura-starter
Terminal=false
Categories=Development;Utility;
StartupWMClass=sakura-starter
DESKTOP
fi
# The heredoc below is deliberately UNQUOTED so the loader basename embeds
# at BUILD time — every OTHER $ must therefore be backslash-escaped. The
# v0.9.67 regression this comment guards against: the HERE line shipped
# unescaped, the build machine's CWD got baked into the AppRun as a literal
# path, and the AppImage then died with "No such file or directory" on every
# machine that did not happen to own the build directory.
if [[ "$BUNDLING" != "yes" ]]; then
  # v0.9.68 NATIVE: the plain classic AppRun — the system's own loader
  # launches the launcher binary, every library resolves from the system
  # (and the launcher's library probe falls back to the TUI's Library
  # errors screen whenever something is missing).
  cat > "$APPDIR/AppRun" <<'APPRUN_NATIVE'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "$0")")"
# v0.9.68 native build: compiled for the BUILD machine's own loader and
# library set — nothing is bundled, nothing is preloaded. The runtime
# library fallback chain (bundled → system → TUI recovery) still guards
# the launch: see services/libprobe.rs in starter-core.
exec "$HERE/usr/bin/sakura-starter" "$@"
APPRUN_NATIVE
  chmod +x "$APPDIR/AppRun"
else
cat > "$APPDIR/AppRun" <<APPRUN
#!/usr/bin/env bash
HERE="\$(dirname "\$(readlink -f "\$0")")"
# v0.9.67: run through the BUNDLED runtime loader — the payload never asks
# the HOST for ld.so or libc, so a build on a new distro still runs on the
# old ones (the friend's GLIBC_2.43 report). --library-path — NOT
# LD_LIBRARY_PATH — resolves usr/lib: an env-var path would leak into HOST
# children (ssh, gio, terminals) and poison them with our libc;
# --library-path is per-invocation and inherited by nothing. SAKURA_RTLD_TARGET
# exists because /proc/self/exe names the LOADER under this exec style, and
# the product needs to know its own path (sibling binaries, desktop entries).
RTLD="\$HERE/usr/lib/rtld/$(basename "${APPINTERP:-ld-linux-x86-64.so.2}")"
if [[ -x "\$RTLD" ]]; then
  export SAKURA_RTLD="\$RTLD"
  export SAKURA_RTLD_LIBRARY_PATH="\$HERE/usr/lib/rtld:\$HERE/usr/lib"
  export SAKURA_RTLD_TARGET="\$HERE/usr/bin/sakura-starter"
  exec "\$RTLD" --library-path "\$SAKURA_RTLD_LIBRARY_PATH" "\$SAKURA_RTLD_TARGET" "\$@"
fi
# Fallback (no bundled loader — e.g. a dev tree): the classic v0.9.46
# leaf-library path. Deliberately NOT exported in the loader branch above.
export LD_LIBRARY_PATH="\$HERE/usr/lib\${LD_LIBRARY_PATH:+:\$LD_LIBRARY_PATH}"
exec "\$HERE/usr/bin/sakura-starter" "\$@"
APPRUN
chmod +x "$APPDIR/AppRun"
fi

# ── v0.9.67: the portability SELF-CHECK ──────────────────────────
# The only machine where the payload can be verified completely is THIS one
# (the bundled loader and every bundled library came from it). Every binary
# is resolved through the BUNDLED loader exactly the way AppRun will run it:
# a miss in a family we bundle (glibc core, xdo/ssl/crypto/z) is a BROKEN
# build and fails loudly here; a miss in a system-provided family (webkit,
# gtk) only warns — the target host owns those, and odd dev machines may
# legitimately lack them at runtime.
# v0.9.70: the check catches BOTH loader failure shapes. `--list` on a
# binary whose DIRECT dependency resolves nowhere ABORTS with "error while
# loading shared libraries: … cannot open shared object file" (no list, no
# "not found" line — the v0.9.67 grep was blind to exactly this, so a
# machine whose libxdo lived in a non-default prefix shipped an AppImage
# that died at launch); the trace-mode list, when the loader gets that far,
# reports the rest as "=> not found". Both are fatal for bundled families.
self_check_list() {
  # $1: the binary to trace through the bundled loader.
  local out
  out="$("$RTLD_DIR/$APPINTERP_BASENAME" --library-path "$SELF_CHECK_PATH" --list "$1" 2>&1 || true)"
  if [[ "$out" == *"cannot open shared object file"* ]]; then
    printf '%s\n' "$out"
    return 0
  fi
  printf '%s\n' "$out" | grep -i "not found" || true
}
if [[ "$BUNDLING" == "yes" && -n "${APPINTERP_BASENAME:-}" && -x "$RTLD_DIR/$APPINTERP_BASENAME" ]]; then
  SELF_CHECK_PATH="$APPDIR/usr/lib/rtld:$APPDIR/usr/lib"
  FATAL_PATTERNS=("${RTLD_LIBPATTERNS[@]}" "${BUNDLE_LIB_PATTERNS[@]}")
  SELF_FAILED=0
  for BIN in "$APPDIR"/usr/bin/*; do
    [[ -f "$BIN" ]] || continue
    while IFS= read -r MISS; do
      [[ -z "${MISS:-}" ]] && continue
      LIBNAME="$(printf '%s' "$MISS" | awk '{print $1}')"
      # v0.9.70: the loader-abort line ("…: <lib>: cannot open shared object
      # file…") gets the SAME family logic as the not-found lines — a
      # bundled-family member that cannot even be traced is fatal; a
      # system-provided family (webkit, gtk) only warns, exactly as the
      # trace-mode misses do (odd dev machines may legitimately lack them).
      if [[ "$MISS" == *"cannot open shared object file"* ]]; then
        ABORT_LIB="$(printf '%s' "$MISS" | sed -n 's/.*loading shared libraries: \([^:]*\):.*/\1/p')"
        IS_FATAL=0
        for PATTERN in "${FATAL_PATTERNS[@]}"; do
          case "$ABORT_LIB" in $PATTERN) IS_FATAL=1; break ;; esac
        done
        if (( IS_FATAL )); then
          err "✗ self-check: $BIN misses bundled family member $ABORT_LIB:"
          err "    $MISS"
          SELF_FAILED=1
        else
          say "⚠ self-check: $MISS (system-provided on the target; not bundled)"
        fi
        continue
      fi
      case "$MISS" in
        *"version GLIBC"*|*"version 'GLIBC"*)
          # The bundled loader must satisfy every glibc symbol version the
          # binary records — a miss here means the harvest is incomplete.
          err "✗ self-check: $MISS"
          SELF_FAILED=1 ;;
        *)
          IS_FATAL=0
          for PATTERN in "${FATAL_PATTERNS[@]}"; do
            case "$LIBNAME" in $PATTERN) IS_FATAL=1; break ;; esac
          done
          if (( IS_FATAL )); then
            err "✗ self-check: $BIN misses bundled family member $MISS"
            SELF_FAILED=1
          else
            say "⚠ self-check: $MISS (system-provided on the target; not bundled)"
          fi ;;
      esac
    done < <(self_check_list "$BIN")
  done
  if (( SELF_FAILED )); then
    err "✗ the AppImage payload is NOT self-contained through the bundled loader — aborting."
    err "  Fix the harvest above (every FATAL family member must land in usr/lib or usr/lib/rtld)."
    exit 1
  fi
  say "• Self-check: every bundled-family dependency resolves through the bundled loader."
fi
if [ "${APPIMAGE_EXTRACT_AND_RUN:-}" != "1" ] \
  && ! fusermount3 -V >/dev/null 2>&1 \
  && ! fusermount -V >/dev/null 2>&1; then
  export APPIMAGE_EXTRACT_AND_RUN=1
fi
# Pass the architecture explicitly — appimagetool otherwise guesses it
# from the AppDir binaries.
MODE_SUFFIX=""
if [[ "$BUILD_MODE" == "native" ]]; then
  MODE_SUFFIX="-native"
fi
# v0.9.78: a single-frontend artifact names itself — the complete build
# keeps the historical plain name (nothing downstream changes), while the
# gui/tui variants append their frontend so both can sit side by side.
case "$FRONTEND_VARIANT" in
  gui) MODE_SUFFIX="${MODE_SUFFIX}-gui" ;;
  tui) MODE_SUFFIX="${MODE_SUFFIX}-tui" ;;
esac
# v0.9.75: --runtime-file — the runtime came from the shed above; the
# tool itself must never reach for the network at this point again.
ARCH="$ARCH" "$TOOL" --no-appstream --runtime-file "$RUNTIME" \
  "$APPDIR" "$DESKTOP_DIR/SakuraStarter-${VERSION}-${ARCH}${MODE_SUFFIX}.AppImage"
say "AppImage: $DESKTOP_DIR/SakuraStarter-${VERSION}-${ARCH}${MODE_SUFFIX}.AppImage"

# ── Checksums ────────────────────────────────────────────────────────────────
say ""
say "── sha256 ────────────────────────────────────────────────────────────"
if command -v sha256sum >/dev/null 2>&1; then
  sha256sum "$DESKTOP_DIR"/SakuraStarter-"${VERSION}"-*.AppImage 2>/dev/null || true
elif command -v shasum >/dev/null 2>&1; then
  shasum -a 256 "$DESKTOP_DIR"/SakuraStarter-"${VERSION}"-*.AppImage 2>/dev/null || true
fi

# v0.9.107: the release workflow stages ./dist — the AppImage joins the
# other platforms' artifacts there.
mkdir -p "$ROOT/dist"
cp -f "$DESKTOP_DIR"/SakuraStarter-"${VERSION}"-*"${MODE_SUFFIX}".AppImage "$ROOT/dist/" 2>/dev/null || true

fi  # v0.9.107: end of the AppImage packaging path

# ── v0.9.52: inventory budget report ────────────────────────────────────
# The user always SEES what the dev inventory costs after a build, and a
# threshold warns when something stale crept past the generation gate.
say ""
say "── Inventory budget ─────────────────────────────────────────────────"
inv_total_kb=0
for part in cargo target tools appimagetool; do
  if [[ -d "$DEV_INV/$part" ]]; then
    part_kb="$(du -sk "$DEV_INV/$part" 2>/dev/null | cut -f1)"
    [[ -n "$part_kb" ]] || part_kb=0
    say "  • $part: $(awk -v k="$part_kb" 'BEGIN{printf "%.2f GB", k/1048576}')"
    inv_total_kb=$((inv_total_kb + part_kb))
  fi
done
say "  • total: $(awk -v k="$inv_total_kb" 'BEGIN{printf "%.2f GB", k/1048576}')"
MAX_GB="${SAKURA_DEV_INV_MAX_GB:-12}"
if (( inv_total_kb > MAX_GB * 1048576 )); then
  say "  ⚠ The inventory exceeds ${MAX_GB}GB — a stale generation may have crept in."
  say "    ./build.sh --prune-inventory wipes the compile cache (next build recompiles once)."
fi

say ""
# v0.9.108: the closing report speaks the platform that was actually
# built — the AppImage or the ONE-FILE Windows exe (macOS is retired).
case "$PLATFORM_CHOICE" in
  windows-exe)
    say "✔ Sakura Starter $VERSION Windows exe (one bare file, GUI only) built ($PROFILE)."
    say "  Output: $ARTIFACT_PATH (and $ROOT/dist/)"
    ;;
  *)
    say "✔ Sakura Starter $VERSION AppImage built ($PROFILE)."
    say "  Output: $DESKTOP_DIR/SakuraStarter-${VERSION}-${ARCH}${MODE_SUFFIX}.AppImage"
    ;;
esac
say "  Inventory: $DEV_INV (crates · target · tools) — self-pruning since v0.9.52; the shed tools download once, reuse forever"
