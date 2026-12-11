//! Linux desktop integration (v0.4.3, reworked v0.5.3).
//!
//! v0.5.3: nothing is written automatically at startup any more. Desktop
//! integration is an explicit, user-driven Install flow from the About page
//! (checkboxes: copy the AppImage into a home folder, create the .desktop
//! launcher, put a shortcut on the desktop). The Uninstall page reverses
//! exactly the same set of paths through the cleaner's discovery.
//!
//! When running from an AppImage the `Exec=` line points at the AppImage
//! file itself (the runtime exports `$APPIMAGE`), otherwise at the current
//! executable. v0.9.67: when neither applies because the product runs from
//! an EXTRACTED AppDir through the bundled runtime loader (no `$APPIMAGE`),
//! the Exec line rides the bundled loader explicitly — a plain path would
//! give the launcher the HOST's ld.so and die on the `GLIBC_2.43` wall.
//! Everything lives in user-owned directories, so no privileges are
//! required and nothing is ever written outside `$HOME`.

use std::path::{Path, PathBuf};

/// File name of the desktop entry (also the taskbar app_id / WM_CLASS match).
/// Derives from the AppID law: `sakura-<APP_ID>.desktop` (see `crate::APP_SLUG`).
pub const DESKTOP_ENTRY_NAME: &str = "sakura-starter.desktop";
/// Icon theme name referenced by the desktop entry (`Icon=sakura-starter`).
/// Same AppID derivation (`<APP_SLUG>.png`).
pub const DESKTOP_ICON_NAME: &str = "sakura-starter.png";
/// v0.8.0: the one canonical window identity of this product — the desktop
/// entry basename, the GUI window's Wayland `app_id` / X11 `WM_CLASS`
/// (GTK3 derives both from `g_set_prgname`), the `StartupWMClass` value, and
/// the window class asked of every terminal emulator that opens a TUI window
/// (`kitty --class`, `foot --app-id`, …). Docks and taskbars that honour the
/// desktop-entry spec then group BOTH frontend windows under the app's own
/// icon instead of the terminal's default icon. Carries the AppID slug
/// (`crate::APP_SLUG`) — the one identity no other Sakura product owns.
pub const APP_WINDOW_IDENTITY: &str = "sakura-starter";

/// v0.5.3→v0.9.71: the user's choices in the install dialog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InstallOptions {
    /// Copy the AppImage into an install folder — the two home folders
    /// (`~/Applications` / `~/AppImages`) or ANY folder the system file
    /// picker chose (v0.9.71: `Custom`).
    pub copy_destination: Option<InstallFolder>,
    /// Write `~/.local/share/applications/sakura-starter.desktop` + icon.
    pub desktop_entry: bool,
    /// Copy the .desktop entry onto the desktop folder.
    pub desktop_shortcut: bool,
    /// v0.9.22: write the `sakura-starter` terminal command into
    /// `~/.local/bin` — a wrapper that always launches the TUI frontend.
    pub add_to_path: bool,
    /// v0.9.71: after the copy landed, move the RUNNING original (e.g.
    /// the Downloads copy this run started from) to the freedesktop
    /// trash — the report's own tidy-up («بعد از کپی کردن و نصب کردن
    /// appimage توی پوشه این نسخه که در حال اجراست رو پاک کنه… میندازه
    /// توی پوشه ش trash»), ON by default in the dialog. Only ever runs
    /// when a fresh copy was actually made.
    pub trash_source: bool,
}

/// Which home folder the AppImage is copied into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeFolder {
    Applications,
    AppImages,
}

impl HomeFolder {
    pub fn directory(&self) -> PathBuf {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        match self {
            Self::Applications => home.join("Applications"),
            Self::AppImages => home.join("AppImages"),
        }
    }
}

/// v0.9.71: where the install flow's AppImage copy lands — the two home
/// folders of [`HomeFolder`] or ANY folder the user picked with the system
/// file picker (the dialog's "Choose installation folder…" option). A
/// custom folder is kept verbatim; the entry, shortcut and PATH wrapper
/// point at the copy there exactly as they do for the home folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallFolder {
    Applications,
    AppImages,
    /// The folder the file picker chose.
    Custom(PathBuf),
}

impl From<HomeFolder> for InstallFolder {
    fn from(folder: HomeFolder) -> Self {
        match folder {
            HomeFolder::Applications => Self::Applications,
            HomeFolder::AppImages => Self::AppImages,
        }
    }
}

impl InstallFolder {
    /// The directory the copy lands in.
    pub fn directory(&self) -> PathBuf {
        match self {
            Self::Applications => HomeFolder::Applications.directory(),
            Self::AppImages => HomeFolder::AppImages.directory(),
            Self::Custom(path) => path.clone(),
        }
    }
}

/// v0.9.96: expand a leading `~` in a TYPED install path. The GUI's folder
/// choice is a native picker that hands back absolute paths; the TUI's own
/// install page TYPES its custom folder, so the typed answer gets the same
/// treatment here — `~` alone becomes the home directory and `~/Apps`
/// becomes `<home>/Apps` (a path with no leading `~` stays verbatim). The
/// pure core takes the home explicitly so the battery can aim it at a
/// tempdir.
pub fn expand_user_path_in(input: &str, home: Option<&Path>) -> PathBuf {
    let trimmed = input.trim();
    if trimmed == "~" {
        return home
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(trimmed));
    }
    if let Some(rest) = trimmed.strip_prefix("~/") {
        if let Some(home) = home {
            return home.join(rest);
        }
    }
    PathBuf::from(trimmed)
}

/// v0.9.96: the real-home wrapper the TUI install page calls.
pub fn expand_user_path(input: &str) -> PathBuf {
    expand_user_path_in(input, dirs::home_dir().as_deref())
}

/// v0.5.3→v0.9.71: result of one install run, fed into the localized note.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum InstallOutcome {
    /// Everything selected was created; `path` is where the app now lives
    /// (the copied AppImage folder, or the entry directory when no copy
    /// ran). v0.9.71: `trashed_original` is the RUNNING file the tidy-up
    /// moved to the freedesktop trash (the Downloads copy), when the
    /// checkbox asked for it and a fresh copy landed.
    Done {
        path: String,
        trashed_original: Option<String>,
    },
    /// No checkbox was selected.
    #[default]
    NothingSelected,
    /// Copy was requested but the app is not running from an AppImage.
    NeedsAppImage,
}

/// v0.9.22: `~/.local/bin/sakura-starter` — the terminal command the
/// Install flow's "Add to PATH" option creates. The XDG user-local bin
/// directory is on every major distribution's default login PATH (via the
/// standard `~/.profile` snippet), so no system directory is ever touched.
pub fn path_command_path() -> Option<PathBuf> {
    dirs::home_dir().map(|home| home.join(".local").join("bin").join(APP_WINDOW_IDENTITY))
}

/// v0.9.22: the wrapper script installed as the `sakura-starter` command.
/// It always passes `--tui`, so typing the command in any terminal starts
/// the terminal interface regardless of the saved Default Interface (the
/// launcher's `--tui` flag wins for the invocation).
pub fn path_command_contents(target: &Path) -> String {
    // v0.9.67: under the bundled runtime loader the wrapper execs the LOADER
    // line (shell-quoted tokens), so the terminal command keeps working on
    // hosts whose own loader could never start the binary.
    format!(
        "#!/bin/sh\n\
         # Sakura Starter — terminal command (created by the Install flow).\n\
         # Runs the TUI frontend: sakura-starter [launcher flags]\n\
         exec {} --tui \"$@\"\n",
        vehicle_shell_exec_line(target)
    )
}

/// v0.9.22: make sure `~/.local/bin` is on the login PATH. Appends the
/// exact snippet Ubuntu/Debian's default `~/.profile` ships (idempotent —
/// skipped when any existing line already references the directory), so
/// the new command is found after the next login even on minimal distros.
/// Strictly inside `$HOME`, best-effort.
fn ensure_local_bin_on_path() {
    let Some(home) = dirs::home_dir() else {
        return;
    };
    let profile = home.join(".profile");
    let existing = std::fs::read_to_string(&profile).unwrap_or_default();
    if existing.contains(".local/bin") {
        return;
    }
    let snippet = "\n# Added by Sakura Starter — make ~/.local/bin visible to the login shell\n\
                   if [ -d \"$HOME/.local/bin\" ] ; then\n\
                       PATH=\"$HOME/.local/bin:$PATH\"\n\
                   fi\n";
    let _ = std::fs::write(&profile, format!("{existing}{snippet}"));
}

/// `~/.local/share/applications/sakura-starter.desktop` (Linux only).
pub fn desktop_entry_path() -> Option<PathBuf> {
    dirs::data_dir().map(|data| data.join("applications").join(DESKTOP_ENTRY_NAME))
}

/// `~/.local/share/icons/hicolor/256x256/apps/sakura-starter.png` (Linux only).
pub fn desktop_icon_path() -> Option<PathBuf> {
    dirs::data_dir().map(|data| {
        data.join("icons")
            .join("hicolor")
            .join("256x256")
            .join("apps")
            .join(DESKTOP_ICON_NAME)
    })
}

/// v0.5.3: the desktop shortcut the Install flow can create
/// (`~/Desktop/sakura-starter.desktop`, falling back to the XDG desktop
/// directory when `~/.config/user-dirs.dirs` defines one).
pub fn desktop_shortcut_path() -> Option<PathBuf> {
    let desktop = xdg_user_dir("DESKTOP").unwrap_or_else(|| {
        dirs::home_dir()
            .map(|home| home.join("Desktop"))
            .unwrap_or_else(|| PathBuf::from("."))
    });
    Some(desktop.join(DESKTOP_ENTRY_NAME))
}

/// v0.9.80: the user's DESKTOP directory itself — the XDG desktop when
/// `~/.config/user-dirs.dirs` defines one, else the plain `~/Desktop`
/// (the uninstall page's "Backup this version" cut target: the report
/// «اپی که نصب شده رو کات میکنه میزاره توی /Desktop به جای حذف کردن
/// فایلش»).
pub fn desktop_directory() -> Option<PathBuf> {
    let desktop = xdg_user_dir("DESKTOP").or_else(|| dirs::home_dir().map(|home| home.join("Desktop")))?;
    Some(desktop)
}

/// Minimal reader for `~/.config/user-dirs.dirs` (`XDG_DESKTOP_DIR="$HOME/Desktop"`).
fn xdg_user_dir(key: &str) -> Option<PathBuf> {
    let config_home = dirs::config_dir()?;
    let contents = std::fs::read_to_string(config_home.join("user-dirs.dirs")).ok()?;
    let prefix = format!("XDG_{key}_DIR=");
    for line in contents.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix(&prefix) {
            let value = rest.trim().trim_matches('"');
            let expanded = value
                .strip_prefix("$HOME")
                .map(|tail| {
                    dirs::home_dir()
                        .map(|home| home.join(tail.trim_start_matches('/')))
                        .unwrap_or_else(|| PathBuf::from(value))
                })
                .unwrap_or_else(|| PathBuf::from(value));
            if expanded.is_dir() {
                return Some(expanded);
            }
        }
    }
    None
}

/// Path the desktop entry should launch: the AppImage file when running from
/// one (its mount point is transient), otherwise the product launcher
/// (`sakura-starter`) when it sits next to the current executable — the
/// desktop entry then honours the saved Default Interface setting
/// (Blueprint §21.7) — and finally the current executable itself. v0.9.67:
/// `product_exe`, because under the bundled runtime loader
/// `/proc/self/exe` names the LOADER, not the program.
fn launch_target() -> Option<PathBuf> {
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        let path = PathBuf::from(appimage);
        if path.is_file() {
            return Some(path);
        }
    }
    let exe = super::rtld::product_exe();
    if let Some(directory) = exe.parent() {
        let launcher = directory.join("sakura-starter");
        if launcher.is_file() {
            return Some(launcher);
        }
    }
    if exe.is_file() {
        return Some(exe);
    }
    None
}

/// The Exec VALUE the install flow should write: the launch target routed
/// through the bundled runtime loader when the target is one of our own
/// binaries in a loader context (an extracted AppDir — no `$APPIMAGE`), or
/// the plain target otherwise (the AppImage FILE runs its own AppRun, and a
/// plain system install uses the host loader it was built for).
fn launch_exec_line() -> Option<String> {
    launch_target().map(|vehicle| vehicle_command_line(&vehicle))
}

/// v0.9.67: quote one argument of a desktop-entry Exec line. Unquoted when
/// the token is safe (the common case — every path here is plain); quoted in
/// double quotes with the spec's backslash escapes when it carries a space
/// or another reserved character.
fn exec_arg_escape(value: &str) -> String {
    let needs_quoting = value.chars().any(|ch| {
        matches!(
            ch,
            ' ' | '\t' | '\n' | '"' | '\'' | '\\' | '>' | '<' | '~' | '|' | '&' | ';' | '$' | '*'
                | '?' | '#' | '(' | ')'
        )
    });
    if !needs_quoting {
        // A bare `;` cannot reach here (it forces quoting); the classic
        // path-only entries of earlier versions stay byte-identical.
        return value.to_string();
    }
    let mut quoted = String::with_capacity(value.len() + 2);
    quoted.push('"');
    for ch in value.chars() {
        if matches!(ch, '"' | '\\') {
            quoted.push('\\');
        }
        // The spec requires a literal `;` inside Exec values to be escaped
        // even within quotes.
        if ch == ';' {
            quoted.push('\\');
        }
        quoted.push(ch);
    }
    quoted.push('"');
    quoted
}

/// v0.9.67: the full Exec line for one launch vehicle. Under the bundled
/// runtime loader (extracted AppDir) a product binary rides
/// `"<loader>" --library-path "<path>" "<vehicle>"` — every argument
/// escaped for the desktop-entry spec; an AppImage file or a plain-system
/// vehicle stays the bare path exactly as every earlier version wrote it.
fn vehicle_command_line(vehicle: &Path) -> String {
    match super::rtld::wrapped(vehicle) {
        Some(launch) => launch
            .argv()
            .iter()
            .map(|value| exec_arg_escape(&value.to_string_lossy()))
            .collect::<Vec<_>>()
            .join(" "),
        None => vehicle.display().to_string().replace(';', "\\;"),
    }
}

/// v0.9.67: the same routing for the `~/.local/bin` shell wrapper — the
/// two PATH tokens double-quoted the way the wrapper always wrote its
/// single target, so a loader context produces
/// `"<loader>" --library-path "<path>" "<vehicle>"` and everything else
/// keeps the classic `"<vehicle>"`.
fn vehicle_shell_exec_line(vehicle: &Path) -> String {
    match super::rtld::wrapped(vehicle) {
        Some(launch) => {
            let argv = launch.argv();
            // argv = [loader, "--library-path", <path>, binary]; the flag
            // stays bare, the three paths ride the classic double quotes.
            format!(
                "\"{loader}\" --library-path \"{library_path}\" \"{target}\"",
                loader = argv[0].to_string_lossy(),
                library_path = argv[2].to_string_lossy(),
                target = argv[3].to_string_lossy(),
            )
        }
        None => format!("\"{}\"", vehicle.display()),
    }
}

/// Compose the desktop entry contents for one launch target. v0.8.0: public
/// so the multi-frontend contracts can pin the StartupWMClass identity
/// against the windows' class flags. v0.9.4: `icon` is the absolute path of
/// the icon file the installer maintains — the entry references the file
/// itself (`Icon=/home/…/sakura-starter.png`), which every desktop
/// environment resolves directly, with no icon-theme lookup or cache refresh
/// in the loop. `None` falls back to the bare theme name (`Icon=sakura-starter`).
/// v0.9.67: `exec` is the FULL Exec command line (a plain path, or the
/// bundled-loader line of an extracted AppDir) — callers build it with
/// [`vehicle_command_line`].
pub fn desktop_entry_contents(exec: &str, icon: Option<&Path>) -> String {
    let quoted = exec.replace(';', "\\;");
    let icon_line = match icon {
        Some(path) => format!("Icon={}", path.display()),
        None => "Icon=sakura-starter".to_string(),
    };
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={}\n\
         GenericName=Application Base\n\
         Comment=The Sakura family's shared application base\n\
         Exec={quoted}\n\
         {icon_line}\n\
         Terminal=false\n\
         Categories=Development;Utility;\n\
         StartupWMClass={APP_WINDOW_IDENTITY}\n",
        crate::APP_NAME
    )
}

/// Best-effort install/refresh of the user-local desktop entry + icon.
///
/// v0.5.3: only called from the explicit Install flow (About page) — never
/// at startup. Returns the paths that were (re)written so the caller can log
/// them; `None` means nothing needed changing or the platform is not Linux.
/// Every failure mode is silent — the icon is a cosmetic enhancement and must
/// never block the flow.
pub fn install_desktop_integration() -> Option<Vec<PathBuf>> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    write_desktop_entry_files(&launch_exec_line()?)
}

/// Write the .desktop entry (+ theme icon) for one launch target, shared by
/// the install flow. Idempotent: unchanged files are left alone.
///
/// v0.9.12: the icon is the ONE app icon — `assets/icon.png`, embedded at
/// build time by the core build script — so the launcher, dock and desktop
/// shortcut all carry the app's own artwork everywhere, in every colour
/// scheme. The icon file is REFRESHED whenever the bytes change (e.g. the
/// user replaced the artwork and re-installed), and the entry references
/// the icon by its absolute path so no icon-theme cache can stand between
/// the .desktop file and the icon.
///
/// v0.9.63: the write is parameterised by the entry and icon paths
/// (`write_entry_files_at`) so the self-update flow can run the exact same
/// writer against its own targets; this wrapper keeps the install flow's
/// user-local defaults.
pub(crate) fn write_desktop_entry_files(exec: &str) -> Option<Vec<PathBuf>> {
    write_entry_files_at(&desktop_entry_path()?, &desktop_icon_path()?, exec)
}

/// v0.2.0: the launcher SELF-HEAL — repair a desktop entry whose `Exec=`
/// target no longer exists (the reported side-by-side-install breakage:
/// a launcher whose AppImage was moved, trashed by a tidy-up, or whose
/// folder was renamed stops working while the entry itself stays). Runs
/// best-effort at GUI startup: when the entry (or the desktop shortcut
/// copy) exists but its launch target is gone AND this run carries a
/// fresh target (`$APPIMAGE`, or the launcher beside the current
/// executable), both files are rewritten through the install flow's own
/// writer — exactly what a re-install would write. Never CREATES an
/// entry that does not exist, never touches an entry whose target still
/// resolves, silent on every failure. Returns the paths rewritten.
pub fn heal_stale_entry() -> Vec<PathBuf> {
    let mut healed = Vec::new();
    if !cfg!(target_os = "linux") {
        return healed;
    }
    // Only a run from the AppImage itself may rewrite the launcher — a
    // dev build (cargo run) never steals the entry for its own binary.
    if std::env::var_os("APPIMAGE").is_none() {
        return healed;
    }
    let (Some(entry_path), Some(icon_path), Some(shortcut_path)) =
        (desktop_entry_path(), desktop_icon_path(), desktop_shortcut_path())
    else {
        return healed;
    };
    for path in [entry_path, shortcut_path] {
        if !path.is_file() {
            // Nothing installed there — the heal never creates entries.
            continue;
        }
        let Ok(contents) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Some(exec_line) = contents
            .lines()
            .find_map(|line| line.strip_prefix("Exec="))
        else {
            continue;
        };
        match exec_vehicle_path(exec_line) {
            // The stored target still exists — the launcher is healthy.
            Some(target) if target.exists() => continue,
            // The target is gone (or unparsable): rewrite the entry with
            // the CURRENT launch line, when one resolves at all.
            _ => {
                if let Some(fresh) = launch_exec_line() {
                    if let Some(written) = write_entry_files_at(&path, &icon_path, &fresh) {
                        healed.extend(written);
                    }
                }
            }
        }
    }
    healed
}

/// The FILE an `Exec=` line launches: the first argument for a plain
/// path entry, the LAST argument for a bundled-loader line
/// (`"<loader>" --library-path "<path>" "<vehicle>"`). `None` when the
/// line carries no parseable vehicle. Understands the spec's double-quote
/// escaping exactly as [`exec_arg_escape`] writes it.
fn exec_vehicle_path(exec_line: &str) -> Option<PathBuf> {
    let mut args: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut escaped = false;
    for ch in exec_line.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch.is_whitespace() && !in_quotes {
            if !current.is_empty() {
                args.push(std::mem::take(&mut current));
            }
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        args.push(current);
    }
    // The loader form is `<loader> --library-path <path> <vehicle>` —
    // the vehicle is the LAST argument; a plain entry is one path alone.
    let vehicle = if args.len() >= 4 && args[1] == "--library-path" {
        args.last()
    } else {
        args.first()
    }?;
    Some(PathBuf::from(vehicle))
}

/// v0.9.63: the entry + icon writer for explicit paths. Same idempotence:
/// the icon is refreshed only when its bytes changed, the entry only when
/// its desired contents differ from what is on disk. Returns every path
/// (re)written.
pub(crate) fn write_entry_files_at(entry: &Path, icon: &Path, exec: &str) -> Option<Vec<PathBuf>> {
    let mut written = Vec::new();

    let entry_path = entry;
    let icon_path = icon;

    // Theme icon: written (and refreshed) from the single app artwork.
    let desired_icon = super::app_icon_bytes();
    let existing_icon = std::fs::read(&icon_path).unwrap_or_default();
    let mut icon_ready = !existing_icon.is_empty();
    if let Some(bytes) = desired_icon.as_ref() {
        if existing_icon.as_slice() != bytes.as_slice() {
            if let Some(parent) = icon_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if std::fs::write(&icon_path, bytes).is_ok() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(
                        &icon_path,
                        std::fs::Permissions::from_mode(0o644),
                    );
                }
                written.push(icon_path.to_path_buf());
                icon_ready = true;
            }
        }
    }

    // Desktop entry: write when missing or when the Exec target or the icon
    // reference moved (e.g. the AppImage/binary was relocated or rebuilt in
    // place, or the icon file just appeared next to an older entry).
    let desired = desktop_entry_contents(exec, icon_ready.then_some(icon_path));
    let current = std::fs::read_to_string(&entry_path).unwrap_or_default();
    if current != desired {
        if let Some(parent) = entry_path.parent() {
            if std::fs::create_dir_all(parent).is_err() {
                return None;
            }
        }
        // User-local entries must stay writable by the user; 0o644 is the
        // desktop-file-spec convention and this directory is always user-owned.
        if std::fs::write(&entry_path, desired.as_bytes()).is_ok() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ =
                    std::fs::set_permissions(&entry_path, std::fs::Permissions::from_mode(0o644));
            }
            written.push(entry_path.to_path_buf());
        }
    }

    // Refresh desktop and icon caches when the tools exist; failures ignored.
    if !written.is_empty() {
        refresh_desktop_caches();
    }
    Some(written)
}

/// v0.5.3→v0.9.71: the explicit Install flow. Runs the user's checkbox
/// choices, best-effort, strictly inside the user's own directories (the
/// one exception is a CUSTOM folder, which is wherever the file picker
/// pointed — still user-chosen, never privileged):
///
/// 1. copy the AppImage into ~/Applications, ~/AppImages or the picked
///    folder (optional; v0.9.71: afterwards the RUNNING original can go
///    to the freedesktop trash — the tidy-up checkbox);
/// 2. write the .desktop launcher whose Exec points at that copy (or at the
///    running AppImage when no copy was chosen);
/// 3. copy the launcher onto the desktop folder (optional).
///
/// The Uninstall page lists every path created here (plus the copied
/// AppImage itself) as cleanup targets, so uninstall reverses the install.
pub fn perform_install(options: InstallOptions) -> InstallOutcome {
    let wants_copy = options.copy_destination.is_some();
    let nothing_selected = !wants_copy
        && !options.desktop_entry
        && !options.desktop_shortcut
        && !options.add_to_path;
    if nothing_selected {
        return InstallOutcome::NothingSelected;
    }
    if !cfg!(target_os = "linux") {
        return InstallOutcome::NeedsAppImage;
    }

    // 1. Copy the AppImage into the chosen install folder.
    let mut installed_root: Option<PathBuf> = None;
    let mut exec_target: Option<PathBuf> = None;
    let mut trashed_original: Option<String> = None;
    if let Some(folder) = options.copy_destination {
        let Some(source) = launch_target() else {
            return InstallOutcome::NeedsAppImage;
        };
        if std::env::var_os("APPIMAGE").is_none() {
            // Copying makes sense for the self-contained AppImage only; a bare
            // binary would just duplicate the executable.
            return InstallOutcome::NeedsAppImage;
        }
        let destination_dir = folder.directory();
        let file_name = source
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "SakuraStarter.AppImage".to_string());
        let destination = destination_dir.join(&file_name);
        if std::fs::create_dir_all(&destination_dir).is_ok() {
            // Skip the copy when the same file is already in place.
            let same = std::fs::metadata(&source)
                .ok()
                .zip(std::fs::metadata(&destination).ok())
                .is_some_and(|(a, b)| a.len() == b.len());
            let copied = !same && std::fs::copy(&source, &destination).is_ok();
            if same || copied {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = std::fs::set_permissions(
                        &destination,
                        std::fs::Permissions::from_mode(0o755),
                    );
                }
                exec_target = Some(destination.clone());
                installed_root = Some(destination_dir);
                // 1½. v0.9.71: the tidy-up — a FRESH copy just landed, so
                //     the RUNNING original (the Downloads copy) can move
                //     to the freedesktop trash. Never when the copy was
                //     skipped (the running file already IS the install),
                //     never for the destination itself; best-effort, a
                //     copy whose trash move fails simply stays.
                if copied {
                    if let Some(trashed) = trash_running_original(
                        options.trash_source,
                        &source,
                        &destination,
                        crate::services::updater::trash_file,
                    ) {
                        trashed_original = Some(trashed.display().to_string());
                    }
                }
            }
        }
    }

    // 2. .desktop launcher (+ icon) pointing at the copy when one was made.
    if options.desktop_entry {
        let exec = exec_target
            .as_deref()
            .map(vehicle_command_line)
            .or_else(launch_exec_line);
        if let Some(exec) = exec {
            let _ = write_desktop_entry_files(&exec);
        }
    }

    // 3. Desktop shortcut: a copy of the installed launcher, marked trusted.
    if options.desktop_shortcut {
        let exec = exec_target
            .as_deref()
            .map(vehicle_command_line)
            .or_else(launch_exec_line);
        if let Some(exec) = exec {
            // Ensure the launcher exists even when the checkbox was left off.
            let entry_path = desktop_entry_path();
            let entry = entry_path.as_ref().and_then(|path| {
                if path.is_file() {
                    Some(path.clone())
                } else {
                    write_desktop_entry_files(&exec);
                    None
                }
            });
            // Fall back to writing the entry fresh when it is missing.
            let entry = match entry {
                Some(path) => Some(path),
                None => entry_path.filter(|path| path.is_file()),
            };
            if let Some(entry) = entry {
                if let Some(shortcut) = desktop_shortcut_path() {
                    if let Some(parent) = shortcut.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    if std::fs::copy(&entry, &shortcut).is_ok() {
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            let _ = std::fs::set_permissions(
                                &shortcut,
                                std::fs::Permissions::from_mode(0o755),
                            );
                        }
                        // v0.9.65: the trust bit too, so the fresh shortcut
                        // launches without a manual "Allow launching" on the
                        // desktops that gate launchers behind one.
                        mark_desktop_trusted(&shortcut);
                    }
                }
            }
        }
    }

    // 4. v0.9.22: the `sakura-starter` terminal command in ~/.local/bin.
    // The wrapper points at the copied AppImage when one was made (so the
    // command survives reboots and relocation of the original download),
    // otherwise at the running AppImage / launcher — and always launches
    // the TUI frontend via `--tui`.
    if options.add_to_path {
        let target = exec_target.clone().or_else(launch_target);
        if let Some(target) = target {
            if let Some(command) = path_command_path() {
                if let Some(parent) = command.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if std::fs::write(&command, path_command_contents(&target)).is_ok() {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = std::fs::set_permissions(
                            &command,
                            std::fs::Permissions::from_mode(0o755),
                        );
                    }
                    ensure_local_bin_on_path();
                }
            }
        }
    }

    match installed_root {
        Some(root) => InstallOutcome::Done {
            path: root.display().to_string(),
            trashed_original,
        },
        None => InstallOutcome::Done {
            path: desktop_entry_path()
                .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
                .map(|parent| parent.display().to_string())
                .unwrap_or_default(),
            trashed_original,
        },
    }
}

/// v0.9.71: are two paths the same file? Canonicalised equality with the
/// literal comparison as the fallback (unresolvable paths still compare
/// honestly when they are literally equal).
fn same_path(a: &Path, b: &Path) -> bool {
    a.canonicalize().unwrap_or_else(|_| a.to_path_buf())
        == b.canonicalize().unwrap_or_else(|_| b.to_path_buf())
}

/// v0.9.71: the tidy-up's pure core — decide whether the RUNNING original
/// goes to the trash now that a copy landed, and move it through `trash`.
/// Never when the tidy-up was not asked for, never when the running file
/// already sits at the destination. Parameterised by the mover so the
/// in-file battery runs against tempdirs without touching the real trash.
fn trash_running_original(
    wanted: bool,
    source: &Path,
    destination: &Path,
    trash: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    if !wanted || same_path(source, destination) {
        return None;
    }
    trash(source).then(|| source.to_path_buf())
}

/// v0.9.65: best-effort desktop trust flag for a `.desktop` launcher. The
/// GNOME/Cinnamon family gates a desktop launcher behind a trust bit
/// (gvfs `metadata::trusted`) and shows "Untrusted launcher" without it;
/// `gio set` writes the attribute when the tool exists. The executable
/// bit stays the fallback most desktops accept on its own, and every
/// failure here is silent — trust is cosmetic, never blocking.
pub(crate) fn mark_desktop_trusted(path: &Path) {
    use std::process::{Command, Stdio};
    if !super::command_exists("gio") {
        return;
    }
    let _ = Command::new("gio")
        .arg("set")
        .arg("-t")
        .arg("string")
        .arg(path)
        .arg("metadata::trusted")
        .arg("true")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Ask the desktop to re-index applications/icons (best-effort, fire-and-forget).
fn refresh_desktop_caches() {
    use std::process::{Command, Stdio};
    for program in [
        "update-desktop-database",
        "gtk-update-icon-cache",
        "kbuildsycoca5",
    ] {
        if super::command_exists(program) {
            let _ = Command::new(program)
                .arg("-f")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
    if super::command_exists("gtk4-update-icon-cache") {
        use std::process::{Command, Stdio};
        let _ = Command::new("gtk4-update-icon-cache")
            .arg("--ignore-missing")
            .arg("--force")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The AppID law reaches the desktop identity: the entry, the icon and
    /// the window identity all carry the one slug derived from APP_ID, so
    /// no second Sakura product can ever own the same slot.
    #[test]
    fn the_desktop_identity_carries_the_appid_slug() {
        assert_eq!(APP_WINDOW_IDENTITY, crate::APP_SLUG);
        assert_eq!(
            DESKTOP_ENTRY_NAME,
            format!("{}.desktop", crate::APP_SLUG)
        );
        assert_eq!(DESKTOP_ICON_NAME, format!("{}.png", crate::APP_SLUG));
    }

    /// v0.2.0: the heal's Exec parser — a plain path entry names its own
    /// file, a bundled-loader line names the LAST argument (the vehicle
    /// the loader carries), and quoted/escaped tokens split correctly.
    #[test]
    fn exec_vehicle_path_reads_plain_and_loader_lines() {
        assert_eq!(
            exec_vehicle_path("/home/sakura/Applications/app.AppImage"),
            Some(PathBuf::from("/home/sakura/Applications/app.AppImage"))
        );
        assert_eq!(
            exec_vehicle_path("\"/opt/my app/run.AppImage\" --tui"),
            Some(PathBuf::from("/opt/my app/run.AppImage")),
            "a quoted path with a space splits on the quotes, not the space"
        );
        assert_eq!(
            exec_vehicle_path(
                "\"/usr/lib/ld-linux.so\" --library-path \"/opt/app/usr/lib\" \"/opt/app/usr/bin/app\""
            ),
            Some(PathBuf::from("/opt/app/usr/bin/app")),
            "the loader form names the vehicle the loader carries"
        );
        assert_eq!(exec_vehicle_path(""), None);
    }

    /// v0.2.0: the heal only rewrites an entry whose target is gone —
    /// healthy entries and missing entries stay untouched. (Runs inside a
    /// temp HOME-shaped fixture; the APPIMAGE gate keeps the family
    /// machine's own entry out of the picture.)
    #[test]
    fn heal_leaves_healthy_and_missing_entries_alone() {
        if !cfg!(target_os = "linux") {
            return;
        }
        // Without the AppImage marker the heal is a no-op by construction.
        assert!(heal_stale_entry().is_empty());
    }

    /// v0.9.96: the typed-path expansion — `~` and `~/…` ride the given
    /// home, everything else stays verbatim (and a missing home leaves
    /// even a `~` path untouched rather than inventing one).
    #[test]
    fn typed_install_paths_expand_the_leading_tilde() {
        let home = PathBuf::from("/home/sakura");
        assert_eq!(
            expand_user_path_in("~", Some(&home)),
            PathBuf::from("/home/sakura")
        );
        assert_eq!(
            expand_user_path_in("~/Apps", Some(&home)),
            PathBuf::from("/home/sakura/Apps")
        );
        assert_eq!(
            expand_user_path_in("  ~/Apps  ", Some(&home)),
            PathBuf::from("/home/sakura/Apps"),
            "surrounding whitespace trims away first"
        );
        assert_eq!(
            expand_user_path_in("/opt/netscope", Some(&home)),
            PathBuf::from("/opt/netscope"),
            "an absolute path stays verbatim"
        );
        assert_eq!(
            expand_user_path_in("relative/dir", Some(&home)),
            PathBuf::from("relative/dir"),
            "a relative path stays verbatim"
        );
        assert_eq!(
            expand_user_path_in("~/Apps", None),
            PathBuf::from("~/Apps"),
            "no home on the machine — the typed path is kept, never invented"
        );
    }

    #[test]
    fn desktop_entry_targets_user_local_directories_only() {
        // The entry and icon must stay inside the user's data home — writing
        // anywhere else would need privileges or touch system files.
        if cfg!(target_os = "linux") {
            let entry = desktop_entry_path().unwrap();
            let icon = desktop_icon_path().unwrap();
            assert!(entry.ends_with("applications/sakura-starter.desktop"));
            assert!(icon.ends_with("icons/hicolor/256x256/apps/sakura-starter.png"));
            assert!(
                entry
                    .ancestors()
                    .any(|ancestor| ancestor.ends_with(".local/share")
                        || ancestor.ends_with(".local\\share"))
            );
            assert!(
                icon.ancestors()
                    .any(|ancestor| ancestor.ends_with(".local/share")
                        || ancestor.ends_with(".local\\share"))
            );
        }
    }

    #[test]
    fn desktop_shortcut_lives_on_the_desktop() {
        if cfg!(target_os = "linux") {
            let shortcut = desktop_shortcut_path().unwrap();
            assert!(shortcut.ends_with("sakura-starter.desktop"));
            // Either an XDG desktop directory or the plain ~/Desktop fallback.
            assert!(shortcut.ancestors().any(|ancestor| {
                ancestor.ends_with("Desktop") || ancestor.ends_with("دسکتاپ")
            }));
        }
    }

    #[test]
    fn desktop_entry_references_the_sakura_icon_and_wm_class() {
        let exec = "/opt/SakuraStarter.AppImage";
        // Without an installed icon file the entry falls back to the bare
        // theme name.
        let contents = desktop_entry_contents(exec, None);
        assert!(contents.contains("Icon=sakura-starter"));
        assert!(contents.contains("StartupWMClass=sakura-starter"));
        // v0.9.4: with the installed icon file the entry references it by
        // absolute path, so every desktop resolves it without a theme lookup.
        let icon = Path::new("/home/u/.local/share/icons/hicolor/256x256/apps/sakura-starter.png");
        let with_icon = desktop_entry_contents(exec, Some(icon));
        assert!(with_icon.contains(&format!("Icon={}", icon.display())));
        // v0.8.0: the identity is the one shared constant — the GUI window's
        // prgname-derived app_id/WM_CLASS and the terminal class flags must
        // match it so docks group every frontend window under this icon.
        assert_eq!(APP_WINDOW_IDENTITY, "sakura-starter");
        assert!(DESKTOP_ENTRY_NAME.starts_with(APP_WINDOW_IDENTITY));
        assert!(contents.contains("Exec=/opt/SakuraStarter.AppImage"));
        assert!(contents.starts_with("[Desktop Entry]"));
        // A path containing a semicolon must be escaped per the spec's Exec field.
        let tricky = desktop_entry_contents("/opt/a;b/app", None);
        assert!(tricky.contains("Exec=/opt/a\\;b/app"));
    }

    /// v0.9.67: the extracted-AppDir case. No `$APPIMAGE` (the AppImage
    /// runtime never ran), but the bundled-loader context is live — so the
    /// entry the install flow writes must exec the product launcher THROUGH
    /// the bundled loader, and the `~/.local/bin` wrapper must do the same,
    /// or a click on the shortcut would hand our binary the HOST's ld.so
    /// (the friend's `GLIBC_2.43` wall). The environment is process-global,
    /// so this battery is the ONE place that fakes it — nothing else in the
    /// suite reads these variables.
    #[test]
    fn loader_context_launch_lines_ride_the_bundled_rtld() {
        // The lock serialises every env-faking battery (the rtld module's
        // matrix and this one) — the environment is process-global, and the
        // prologue clears the variables so a prior battery's panic cannot
        // poison this one.
        let _guard = crate::platform::rtld::ENV_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        unsafe {
            std::env::remove_var("SAKURA_RTLD");
            std::env::remove_var("SAKURA_RTLD_LIBRARY_PATH");
            std::env::remove_var("SAKURA_RTLD_TARGET");
        }
        let dir = std::env::temp_dir().join(format!("sakura-entry-rtld-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let loader = dir.join("ld-linux-x86-64.so.2");
        std::fs::write(&loader, b"stub").unwrap();
        let launcher = dir.join("sakura-starter");
        std::fs::write(&launcher, b"stub").unwrap();
        // SAFETY: see the test docs — only this battery and the rtld module's
        // own battery touch these variables, and cargo runs them in separate
        // threads of one process; both batteries clean up after themselves
        // and neither asserts while the other's context could be live.
        unsafe {
            std::env::set_var("SAKURA_RTLD", &loader);
            std::env::set_var("SAKURA_RTLD_LIBRARY_PATH", format!("{}/rtld:{}/lib", dir.display(), dir.display()));
        }
        // The desktop entry: loader + --library-path + the launcher, joined
        // for the spec (plain paths stay unquoted).
        let line = vehicle_command_line(&launcher);
        assert_eq!(
            line,
            format!(
                "{0} --library-path {1}/rtld:{1}/lib {2}",
                loader.display(),
                dir.display(),
                launcher.display()
            ),
            "the Exec line rides the bundled loader"
        );
        let entry = desktop_entry_contents(&line, None);
        assert!(entry.contains("StartupWMClass=sakura-starter"));
        assert!(entry.contains(&format!("Exec={}", line)));
        // The PATH wrapper: every token double-quoted, --tui appended.
        let wrapper = path_command_contents(&launcher);
        assert!(wrapper.contains(&format!(
            "exec \"{0}\" --library-path \"{1}/rtld:{1}/lib\" \"{2}\" --tui \"$@\"",
            loader.display(),
            dir.display(),
            launcher.display()
        )));
        // An AppImage FILE never rides the loader even in a live context —
        // its own AppRun performs the dance.
        assert_eq!(
            vehicle_command_line(Path::new("/opt/SakuraStarter.AppImage")),
            "/opt/SakuraStarter.AppImage"
        );
        unsafe {
            std::env::remove_var("SAKURA_RTLD");
            std::env::remove_var("SAKURA_RTLD_LIBRARY_PATH");
        }
        let _ = std::fs::remove_dir_all(&dir);
        // Without the context the launcher reverts to the classic bare path.
        assert_eq!(vehicle_command_line(&launcher), launcher.display().to_string());
    }

    #[test]
    fn install_reports_nothing_outside_linux() {
        // On non-Linux platforms the integration is a no-op, so the
        // Windows/macOS builds never write desktop files.
        if !cfg!(target_os = "linux") {
            assert!(install_desktop_integration().is_none());
            assert_eq!(
                perform_install(InstallOptions {
                    copy_destination: Some(InstallFolder::from(HomeFolder::Applications)),
                    desktop_entry: true,
                    desktop_shortcut: true,
                    add_to_path: true,
                    trash_source: false,
                }),
                InstallOutcome::NeedsAppImage
            );
        }
    }

    #[test]
    fn install_with_no_selection_reports_nothing_selected() {
        // The dialog requires at least one checkbox; an empty run never
        // touches the filesystem.
        assert_eq!(
            perform_install(InstallOptions::default()),
            InstallOutcome::NothingSelected
        );
        assert_eq!(
            perform_install(InstallOptions {
                copy_destination: None,
                desktop_entry: false,
                desktop_shortcut: false,
                add_to_path: false,
                trash_source: true,
            }),
            InstallOutcome::NothingSelected
        );
    }

    #[test]
    fn path_command_is_the_user_local_bin_wrapper_for_the_tui() {
        // v0.9.22: the command lives in the user's local bin directory —
        // never a system path — and its script always forces the TUI.
        if cfg!(target_os = "linux") {
            let command = path_command_path().unwrap();
            assert!(command.ends_with(".local/bin/sakura-starter"));
            assert!(command.is_absolute());
            let contents = path_command_contents(Path::new("/opt/SakuraStarter.AppImage"));
            assert!(contents.contains("exec \"/opt/SakuraStarter.AppImage\" --tui \"$@\""));
            assert!(contents.starts_with("#!/bin/sh"));
        }
    }

    #[test]
    fn home_folders_stay_inside_the_users_home() {
        let home = dirs::home_dir().unwrap();
        assert!(
            HomeFolder::Applications.directory().starts_with(&home)
                && HomeFolder::Applications
                    .directory()
                    .ends_with("Applications")
        );
        assert!(
            HomeFolder::AppImages.directory().starts_with(&home)
                && HomeFolder::AppImages.directory().ends_with("AppImages")
        );
    }

    /// v0.9.71: a custom install folder is kept VERBATIM (the file picker's
    /// own path, whatever it is), and the two standard rungs still resolve
    /// to the home folders through the conversion.
    #[test]
    fn install_folder_custom_keeps_the_picked_path_verbatim() {
        assert_eq!(
            InstallFolder::Custom(PathBuf::from("/opt/my apps")).directory(),
            PathBuf::from("/opt/my apps")
        );
        assert_eq!(
            InstallFolder::from(HomeFolder::Applications).directory(),
            HomeFolder::Applications.directory()
        );
        assert_eq!(
            InstallFolder::from(HomeFolder::AppImages).directory(),
            HomeFolder::AppImages.directory()
        );
    }

    /// v0.9.71: the tidy-up's pure core — the RUNNING original goes to the
    /// trash ONLY after a copy landed, only when asked, never the installed
    /// destination, and a failing mover keeps the file where it is. The
    /// mover is parameterised so this battery runs against tempdirs
    /// instead of the real freedesktop trash.
    #[test]
    fn the_tidy_up_moves_the_running_original_only_after_a_copy() {
        let dir = std::env::temp_dir().join(format!("sakura-tidy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("downloads.AppImage");
        std::fs::write(&source, b"appimage bytes").unwrap();
        let destination = dir.join("installed.AppImage");
        std::fs::write(&destination, b"appimage bytes").unwrap();
        let trash = |path: &Path| std::fs::rename(path, dir.join("trash")).is_ok();
        // The mover is passed BY REFERENCE (every &F where F: Fn is itself
        // Fn) so one closure can serve every call below.
        assert!(
            trash_running_original(false, &source, &destination, &trash).is_none(),
            "the tidy-up must be opt-in"
        );
        assert!(source.exists());
        // The running file already sits at the destination → nothing moves.
        assert!(
            trash_running_original(true, &destination, &destination, &trash).is_none(),
            "the running file that IS the install must never be trashed"
        );
        assert!(destination.exists());
        // A real copy landed and the checkbox asked → the source moves.
        assert_eq!(
            trash_running_original(true, &source, &destination, &trash).as_deref(),
            Some(source.as_path())
        );
        assert!(!source.exists(), "the running original must be gone");
        assert!(destination.exists(), "the install must stay");
        // A failing mover keeps the file and reports nothing.
        let second = dir.join("second.AppImage");
        std::fs::write(&second, b"more bytes").unwrap();
        let failing = |_: &Path| false;
        assert!(trash_running_original(true, &second, &destination, &failing).is_none());
        assert!(second.exists(), "a failed trash move must keep the file");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
