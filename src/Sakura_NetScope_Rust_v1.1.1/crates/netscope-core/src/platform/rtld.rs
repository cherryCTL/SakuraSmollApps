//! v0.9.67: the BUNDLED RUNTIME LOADER context (Blueprint §21.8 rider).
//!
//! A v0.9.65 field report cut both ways: on a friend's Linux Mint the
//! extracted binary reported
//!
//! ```text
//! /lib/x86_64-linux-gnu/libm.so.6: version `GLIBC_2.43' not found
//! libxdo.so.4 => not found
//! libssl.so.4 => not found
//! libcrypto.so.4 => not found
//! ```
//!
//! The leaf libraries were already bundled (v0.9.46→v0.9.65) — but no
//! `LD_LIBRARY_PATH` can ever fix the FIRST line: it is the HOST's dynamic
//! loader that rejects the binary, because the binary records the BUILD
//! machine's glibc symbol versions and glibc is backward-compatible only.
//!
//! The v0.9.67 fix stops asking the host entirely. The AppImage carries
//! the build host's dynamic loader plus its matched glibc
//! (`usr/lib/rtld/`), and `AppRun` executes `usr/bin/sakura-netscope`
//! THROUGH that loader with `--library-path` — so the payload never
//! touches the host's `ld.so` or `libc`, whatever glibc the host runs.
//! Every spawn of one of THIS product's binaries must ride the same
//! route, and this module is the single place that decides it.
//!
//! The handshake is three environment variables `AppRun` exports:
//!
//! * `SAKURA_RTLD` — absolute path of the bundled `ld-linux-*.so`;
//! * `SAKURA_RTLD_LIBRARY_PATH` — the exact `--library-path` value
//!   (`usr/lib/rtld:usr/lib` — the loader's glibc resolves FIRST so
//!   loader and libc always stay a matched pair, then the bundled leaf
//!   libraries);
//! * `SAKURA_RTLD_TARGET` — the product binary that is ACTUALLY running.
//!
//! The third variable exists because `/proc/self/exe` — which
//! `std::env::current_exe()` reads — points at the LOADER, not at the
//! program, whenever a program is started as `ld.so <program>`
//! (verified: `ld-linux-x86-64.so.2 /bin/readlink /proc/self/exe`
//! prints the loader's own path). Every code path that used
//! `current_exe()` to locate a sibling binary or the install target must
//! go through [`product_exe`] instead; every spawn that hands one of our
//! binaries to ANOTHER process (a terminal emulator) must plant the
//! variable on that child through [`target_env`].
//!
//! When the variables are absent — a plain `cargo` dev run, a system
//! package, any non-AppImage launch — every helper here is a transparent
//! no-op: plain `Command`s, plain `current_exe`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
#[cfg(test)]
use std::sync::Mutex;

/// Serialises the test batteries that fake the bundled-loader environment
/// (this module's matrix and the desktop-entry launch-line battery): the
/// environment is process-global and cargo runs tests in parallel threads.
/// Production code never touches this lock.
#[cfg(test)]
pub(crate) static ENV_TEST_LOCK: Mutex<()> = Mutex::new(());

/// The bundled loader path AppRun exports when the product runs through
/// the AppImage's own `ld.so` (absent on plain installs).
pub const RTLD_ENV: &str = "SAKURA_RTLD";

/// The `--library-path` value AppRun exports alongside [`RTLD_ENV`].
pub const RTLD_LIBRARY_PATH_ENV: &str = "SAKURA_RTLD_LIBRARY_PATH";

/// The product binary that is actually running (see the module docs for
/// why `/proc/self/exe` cannot say this under the bundled loader).
pub const RTLD_TARGET_ENV: &str = "SAKURA_RTLD_TARGET";

/// The loader + its library path, when the bundled-loader context is live.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BundledLoader {
    /// Absolute path of the bundled `ld-linux-*.so` ELF.
    pub loader: PathBuf,
    /// The `--library-path` value the payload must be started with.
    pub library_path: PathBuf,
}

/// The live bundled-loader context, or `None` on plain (non-AppImage)
/// launches. A loader variable that points at a missing file is treated
/// as absent — a half-dead context must degrade to the classic direct
/// exec, never to a broken spawn.
pub fn bundled_loader() -> Option<BundledLoader> {
    let loader = PathBuf::from(std::env::var_os(RTLD_ENV)?);
    let library_path = PathBuf::from(std::env::var_os(RTLD_LIBRARY_PATH_ENV)?);
    if !loader.is_file() {
        return None;
    }
    Some(BundledLoader {
        loader,
        library_path,
    })
}

/// Whether `path` names one of THIS product's shipped binaries. Only
/// these ever ride the bundled loader: a host program (ssh, gio, a
/// terminal) must keep using the host's own loader, and neither must the
/// .AppImage FILE itself (its runtime is a static ELF — feeding it to
/// `ld.so` is an error, and its own AppRun starts the loader dance
/// anyway).
pub fn is_product_binary(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let launcher = crate::services::handoff::LAUNCHER_BINARY_NAME;
    name == launcher
        || name == crate::cli::Frontend::Gui.binary_name()
        || name == crate::cli::Frontend::Tui.binary_name()
}

/// The product binary that is actually running. Under the bundled loader
/// `/proc/self/exe` is the LOADER, so the environment variable AppRun
/// planted is the truth; everywhere else it is the classic
/// `current_exe()`. A variable that no longer points at a file (a mount
/// that vanished) falls back to `current_exe()` rather than a lie.
pub fn product_exe() -> PathBuf {
    if let Some(target) = std::env::var_os(RTLD_TARGET_ENV) {
        let target = PathBuf::from(target);
        if target.is_file() {
            return target;
        }
    }
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("sakura-netscope"))
}

/// One of our binaries routed through the bundled loader: the full argv
/// that starts it and the `SAKURA_RTLD_TARGET` its own process must see.
#[derive(Clone, Debug)]
pub struct WrappedLaunch {
    argv: Vec<OsString>,
    target: PathBuf,
}

impl WrappedLaunch {
    /// The complete argv — `[loader, --library-path, <path>, binary]` —
    /// for `Command::new(argv[0]).args(argv[1..])` or an exec-style
    /// adapter that needs one flat vector.
    pub fn argv(&self) -> &[OsString] {
        &self.argv
    }

    /// A `Command` that starts the binary through the bundled loader and
    /// plants the child's own `SAKURA_RTLD_TARGET`.
    pub fn command(&self) -> Command {
        let mut argv = self.argv.clone();
        let program = argv.remove(0);
        let mut command = Command::new(program);
        command.args(argv);
        command.env(RTLD_TARGET_ENV, &self.target);
        command
    }

    /// The value a MIDDLEMAN (a terminal emulator, a desktop entry, a
    /// shell wrapper) must export as `SAKURA_RTLD_TARGET` so the binary
    /// it eventually starts still knows its own path.
    pub fn target_env(&self) -> OsString {
        self.target.as_os_str().to_os_string()
    }

    /// The binary the launch runs.
    pub fn target(&self) -> &Path {
        &self.target
    }
}

/// Route `binary` through the bundled loader when (and only when) the
/// bundled-loader context is live AND `binary` is one of this product's
/// own binaries. Everything else — host tools, the .AppImage file, plain
/// dev runs — gets `None` and stays on the classic direct exec.
pub fn wrapped(binary: &Path) -> Option<WrappedLaunch> {
    let context = bundled_loader()?;
    if !is_product_binary(binary) || !binary.is_file() {
        return None;
    }
    let mut argv = Vec::with_capacity(4);
    argv.push(context.loader.into_os_string());
    argv.push(OsString::from("--library-path"));
    argv.push(context.library_path.into_os_string());
    argv.push(binary.as_os_str().to_os_string());
    Some(WrappedLaunch {
        argv,
        target: binary.to_path_buf(),
    })
}

/// A `Command` for one of this product's binaries: through the bundled
/// loader (with the child's `SAKURA_RTLD_TARGET` planted) when that
/// context is live, plain otherwise. Host programs are passed through
/// untouched.
pub fn command(binary: &Path) -> Command {
    match wrapped(binary) {
        Some(launch) => launch.command(),
        None => Command::new(binary),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One serialised battery: the environment is process-global, so
    /// every env-dependent case lives in a single test to stay
    /// race-free against the rest of the suite.
    #[test]
    fn the_bundled_loader_matrix() {
        // The lock serialises every env-faking battery (see ENV_TEST_LOCK);
        // the prologue also CLEARS the variables, so a battery that panicked
        // halfway through a previous run cannot poison this one.
        let _guard = ENV_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            std::env::remove_var(RTLD_ENV);
            std::env::remove_var(RTLD_LIBRARY_PATH_ENV);
            std::env::remove_var(RTLD_TARGET_ENV);
        }
        // ── No context: everything is the classic direct exec ──────────
        assert!(bundled_loader().is_none());
        assert!(wrapped(Path::new("/usr/bin/sakura-netscope-gui")).is_none());
        assert_eq!(
            command(Path::new("/usr/bin/ssh")).get_program(),
            std::ffi::OsStr::new("/usr/bin/ssh")
        );

        // ── Live context in a scratch AppDir ───────────────────────────
        let dir = std::env::temp_dir().join(format!("sakura-rtld-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let loader = dir.join("ld-linux-x86-64.so.2");
        std::fs::write(&loader, b"#!/bin/sh\n").unwrap();
        let gui = dir.join("sakura-netscope-gui");
        std::fs::write(&gui, b"#!/bin/sh\n").unwrap();

        // SAFETY: tests run in one process; only this battery reads or
        // writes these three variables (nothing else in the workspace
        // consults them), and the cases below run strictly in order.
        unsafe {
            std::env::set_var(RTLD_ENV, &loader);
            std::env::set_var(RTLD_LIBRARY_PATH_ENV, format!("{}/rtld:{}/lib", dir.display(), dir.display()));
        }

        // The context is live and the GUI binary rides the loader.
        let launch = wrapped(&gui).expect("the GUI binary rides the bundled loader");
        let argv: Vec<String> = launch
            .argv()
            .iter()
            .map(|value| value.to_string_lossy().to_string())
            .collect();
        assert_eq!(
            argv,
            vec![
                loader.display().to_string(),
                "--library-path".to_string(),
                format!("{}/rtld:{}/lib", dir.display(), dir.display()),
                gui.display().to_string(),
            ],
            "the argv is [loader, --library-path, <path>, binary]"
        );
        assert_eq!(launch.target_env(), gui.as_os_str());
        // The planted target lets product_exe() name the binary, not the
        // loader — the /proc/self/exe trap the module exists to fix.
        unsafe {
            std::env::set_var(RTLD_TARGET_ENV, &gui);
        }
        assert_eq!(product_exe(), gui);

        // A host program NEVER rides the loader, and neither does the
        // .AppImage file itself (a static runtime, not one of our bins).
        assert!(wrapped(Path::new("/usr/bin/ssh")).is_none());
        assert!(wrapped(&dir.join("SakuraNetScope-0.9.67.AppImage")).is_none());
        // A product binary that does not exist on disk degrades to the
        // plain exec instead of promising the loader a missing file.
        assert!(wrapped(&dir.join("sakura-netscope-tui")).is_none());
        // A stale loader path degrades the whole context to "absent".
        unsafe {
            std::env::set_var(RTLD_ENV, dir.join("missing-loader"));
        }
        assert!(bundled_loader().is_none());
        assert!(wrapped(&gui).is_none());

        // ── Cleanup: no context for the rest of the suite ─────────────
        unsafe {
            std::env::remove_var(RTLD_ENV);
            std::env::remove_var(RTLD_LIBRARY_PATH_ENV);
            std::env::remove_var(RTLD_TARGET_ENV);
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(bundled_loader().is_none());
    }

    #[test]
    fn product_binary_names_are_exactly_the_shipped_bins() {
        assert!(is_product_binary(Path::new("/opt/app/usr/bin/sakura-netscope")));
        assert!(is_product_binary(Path::new("/opt/app/usr/bin/sakura-netscope-gui")));
        assert!(is_product_binary(Path::new("/opt/app/usr/bin/sakura-netscope-tui")));
        assert!(!is_product_binary(Path::new("/opt/SakuraNetScope-0.9.67-x86_64.AppImage")));
        assert!(!is_product_binary(Path::new("/usr/bin/ssh")));
        assert!(!is_product_binary(Path::new("sakura-netscope-backup")));
    }
}
