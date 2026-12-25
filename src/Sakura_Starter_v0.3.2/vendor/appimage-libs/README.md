# vendor/appimage-libs — the project-carried AppImage libraries

A v0.9.65 field report: «لایبری‌هایی که قبل اضافه شده بود برای دوستم هم میگه
باز نداره … ایندفعه توی پوشه‌ی پروژه بزارش و بعد موقع کامپایل با build.sh
از تو پوشه‌ی پروژه بزاره توی فایل .appimage» — "the libraries should sit in
the project folder, and build.sh should embed them into the .appimage from
there."

## How it works

- Every `*.so*` file in THIS folder is copied into the AppImage's
  `usr/lib/` at build time — **before** the build-host scan — so a library
  dropped here once travels with the project and every later build embeds
  it, whatever this machine's package layout looks like.
- `build.sh` then still scans the compiled binaries (`ldd`) and adds any
  allowlisted leaf library it finds resolved on the build host
  (`libxdo.so.*`, `libssl.so.*`, `libcrypto.so.*`, `libz.so.*`).
- With `SAKURA_VENDOR_LIBS=1` the build copies everything it just bundled
  **back into this folder**, so the project starts carrying the exact
  sonames the binaries link:

      ./build.sh && SAKURA_VENDOR_LIBS=1 ./build.sh   # or in one run:
      SAKURA_VENDOR_LIBS=1 ./build.sh

## Which libraries belong here

The sonames your compiled binaries actually link — on a newer stack that
is typically:

- `libxdo.so.4` (the tray/menu backend's xdotool leaf)
- `libssl.so.4` / `libcrypto.so.4` (OpenSSL 4 — Mint-era stacks only have
  `so.3`)
- `libz.so.1` (libcrypto's leaf)

After a build, the exact list is printed by:

      ldd target/release/sakura-netscope-gui | grep "not found"

Harvest them from the machine that BUILT the binaries (their versions
must match what the binary was linked against):

      cp -L /usr/lib/x86_64-linux-gnu/libxdo.so.4 \
            /usr/lib/x86_64-linux-gnu/libssl.so.4 \
            /usr/lib/x86_64-linux-gnu/libcrypto.so.4 \
            "$(dirname "$0")/../vendor/appimage-libs/"

(or simply run the build once with `SAKURA_VENDOR_LIBS=1`).

## What does NOT belong here — the glibc pair

`libc.so.6`, `libm.so.6`, `ld-linux-*.so.2` must never be dropped HERE:
since v0.9.67 glibc does ride along, but through its OWN channel —
build.sh harvests the build machine's dynamic loader and its MATCHED
glibc into `AppDir/usr/lib/rtld/` and AppRun execs the payload through
that loader with `--library-path`. A glibc dropped into this folder (or
into `usr/lib`) could ride `LD_LIBRARY_PATH` into HOST children (ssh,
gio, terminals) and poison them with a mismatched libc — which is why
the loader route uses `--library-path` (per-invocation, inherited by
nothing) and why `SAKURA_VENDOR_LIBS=1` harvests only the leaf
libraries: the rtld subdirectory is skipped on purpose.

A friend's `ldd … | grep "not found"` on the extracted binary still
lists the bundled leaves as missing — that test bypasses AppRun and
never sees the bundled loader or libraries (see below). The
`GLIBC_2.4x not found` line, though, is GONE for real: the host's loader
is no longer consulted at all.

## Why a friend's `ldd | grep "not found"` still lists them

`ldd` run directly on the extracted binary does not load `AppRun`, so it
never sees the `LD_LIBRARY_PATH` AppRun exports — the bundled libraries
are invisible to that test even when the AppImage itself runs fine. Run
the AppImage (not ldd) to test portability; since v0.9.67 the honest
one-liner is:

      ./SakuraNetScope-*-x86_64.AppImage --version

— it rides the bundled loader end to end and prints the version on any
host, old glibc or new.
