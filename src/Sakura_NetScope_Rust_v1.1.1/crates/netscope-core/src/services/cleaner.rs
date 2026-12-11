//! Uninstaller / cleanup backend (v0.4.3).
//!
//! Discovers every piece of user-machine state Sakura NetScope creates:
//!
//! * `~/.config/SakuraSuit/sakura_netscope`  — settings, providers, speed-test
//!   lists, SSH history, terminal tasks, encrypted key vault
//! * `~/.local/share/SakuraSuit/sakura_netscope` — logs and data
//! * `~/.cache/SakuraSuit/sakura_netscope` — caches
//! * the SakuraSuit parent folders themselves (whole-suite removal)
//! * the user-local desktop entry + hicolor icon created by the Linux
//!   desktop integration (`~/.local/share/applications/sakura-netscope.desktop`)
//! * v0.5.3: the desktop shortcut and the AppImage copy created by the
//!   About-page Install flow (`~/Desktop/…`, `~/Applications/…` or
//!   `~/AppImages/…`) — uninstall reverses exactly what install created
//! * the application file itself (the AppImage when running from one, else the
//!   current executable — on Linux a running binary can be unlinked safely)
//!
//! Everything is strictly best-effort and scoped to user-owned paths: the
//! cleaner never touches system directories and never needs elevated rights.

use std::path::{Path, PathBuf};

/// One removable item shown as a checkbox on the Uninstall page.
#[derive(Clone, Debug, PartialEq)]
pub struct CleanupItem {
    /// Stable id used by the UI and the removal call ("settings", "cache", …).
    pub id: String,
    /// Path (or path group) the item covers — shown next to the checkbox.
    pub paths: Vec<PathBuf>,
    /// Whether at least one path currently exists on this machine.
    pub exists: bool,
    /// Total size on disk across all paths (0 when missing).
    pub size_bytes: u64,
}

/// Stable item ids, in the order the Uninstall page renders them.
pub const ITEM_SETTINGS: &str = "settings";
pub const ITEM_DATA: &str = "data";
pub const ITEM_CACHE: &str = "cache";
pub const ITEM_SUITE: &str = "suite";
pub const ITEM_LAUNCHER: &str = "launcher";
pub const ITEM_ICON: &str = "icon";
/// v0.5.3: the desktop shortcut from the Install flow.
pub const ITEM_DESKTOP_SHORTCUT: &str = "desktop-shortcut";
/// v0.5.3: the AppImage copy in ~/Applications or ~/AppImages.
pub const ITEM_HOME_COPY: &str = "home-copy";
/// v0.9.22: the `sakura-netscope` terminal command in ~/.local/bin.
pub const ITEM_PATH_COMMAND: &str = "path-command";
pub const ITEM_BINARY: &str = "binary";

/// The app file the "binary" item removes: the AppImage when launched from
/// one, otherwise the current executable.
fn application_file() -> Option<PathBuf> {
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        let path = PathBuf::from(appimage);
        if path.is_file() {
            return Some(path);
        }
    }
    // v0.9.67: product_exe — under the bundled runtime loader
    // /proc/self/exe names the LOADER, not this binary.
    crate::platform::rtld::product_exe()
        .is_file()
        .then_some(crate::platform::rtld::product_exe())
}

/// Enumerate every cleanup item with existence + size. Cheap directory walks
/// (these folders hold kilobytes of TOML/logs), safe to call on the UI thread.
pub fn discover_cleanup_items() -> Vec<CleanupItem> {
    let paths = crate::persistence::AppPaths::discover();
    let mut items = Vec::new();

    push_item(&mut items, ITEM_SETTINGS, vec![paths.config_dir.clone()]);
    push_item(&mut items, ITEM_DATA, vec![paths.data_dir.clone()]);
    push_item(&mut items, ITEM_CACHE, vec![paths.cache_dir.clone()]);

    // The whole-suite folders: the SakuraSuit roots themselves (config, data
    // and cache). Removing them takes sibling suite apps' data too, which is
    // exactly what a full uninstall wants — the checkbox labels say so.
    let suite_roots: Vec<PathBuf> = [dirs::config_dir(), dirs::data_dir(), dirs::cache_dir()]
        .into_iter()
        .flatten()
        .map(|root| root.join("SakuraSuit"))
        .collect();
    let suite_roots = dedupe_paths(suite_roots);
    push_item(&mut items, ITEM_SUITE, suite_roots);

    // Linux desktop integration files (see platform::desktop_entry).
    #[cfg(target_os = "linux")]
    {
        if let Some(entry) = crate::platform::desktop_entry_path() {
            push_item(&mut items, ITEM_LAUNCHER, vec![entry]);
        }
        if let Some(icon) = crate::platform::desktop_icon_path() {
            push_item(&mut items, ITEM_ICON, vec![icon]);
        }
        // v0.5.3: what the About-page Install flow can create — the desktop
        // shortcut and the AppImage copy in ~/Applications / ~/AppImages.
        // Only listed when they actually exist, so a portable run shows
        // nothing new.
        if let Some(shortcut) = crate::platform::desktop_entry::desktop_shortcut_path() {
            if shortcut.exists() {
                push_item(&mut items, ITEM_DESKTOP_SHORTCUT, vec![shortcut]);
            } else {
                items.push(CleanupItem {
                    id: ITEM_DESKTOP_SHORTCUT.to_string(),
                    paths: Vec::new(),
                    exists: false,
                    size_bytes: 0,
                });
            }
        }
        // v0.5.3→v0.9.71: what the About-page Install flow can create — the
        // desktop shortcut and the AppImage copy. v0.9.71: the copy walk is
        // the updater's ONE discovery, so a copy that landed in a CUSTOM
        // folder (the file picker's choice, pointed at by the entry or the
        // PATH wrapper) is listed here too — only listed when it exists, so
        // a portable run still shows nothing new.
        let home_copies = crate::services::updater::discover_installed_copies();
        if home_copies.is_empty() {
            items.push(CleanupItem {
                id: ITEM_HOME_COPY.to_string(),
                paths: Vec::new(),
                exists: false,
                size_bytes: 0,
            });
        } else {
            push_item(&mut items, ITEM_HOME_COPY, home_copies);
        }
        // v0.9.22: the Add-to-PATH wrapper from the Install flow — listed
        // only when it actually exists, so a portable run shows nothing new.
        {
            let command = crate::platform::desktop_entry::path_command_path();
            let listed = command.filter(|path| path.exists());
            match listed {
                Some(path) => push_item(&mut items, ITEM_PATH_COMMAND, vec![path]),
                None => items.push(CleanupItem {
                    id: ITEM_PATH_COMMAND.to_string(),
                    paths: Vec::new(),
                    exists: false,
                    size_bytes: 0,
                }),
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        items.push(CleanupItem {
            id: ITEM_LAUNCHER.to_string(),
            paths: Vec::new(),
            exists: false,
            size_bytes: 0,
        });
        items.push(CleanupItem {
            id: ITEM_ICON.to_string(),
            paths: Vec::new(),
            exists: false,
            size_bytes: 0,
        });
        items.push(CleanupItem {
            id: ITEM_DESKTOP_SHORTCUT.to_string(),
            paths: Vec::new(),
            exists: false,
            size_bytes: 0,
        });
        items.push(CleanupItem {
            id: ITEM_HOME_COPY.to_string(),
            paths: Vec::new(),
            exists: false,
            size_bytes: 0,
        });
        items.push(CleanupItem {
            id: ITEM_PATH_COMMAND.to_string(),
            paths: Vec::new(),
            exists: false,
            size_bytes: 0,
        });
    }

    if let Some(app_file) = application_file() {
        push_item(&mut items, ITEM_BINARY, vec![app_file]);
    } else {
        items.push(CleanupItem {
            id: ITEM_BINARY.to_string(),
            paths: Vec::new(),
            exists: false,
            size_bytes: 0,
        });
    }

    items
}

/// Append one item with existence + size computed from its paths.
fn push_item(items: &mut Vec<CleanupItem>, id: &str, paths: Vec<PathBuf>) {
    let exists = paths.iter().any(|path| path.exists());
    let size_bytes = paths.iter().map(|path| path_size(path)).sum();
    items.push(CleanupItem {
        id: id.to_string(),
        paths,
        exists,
        size_bytes,
    });
}

/// Remove the selected items. Returns the ids that were fully removed
/// (every path gone afterwards). Errors on individual paths are tolerated —
/// a locked Windows executable simply stays and is reported as not removed.
pub async fn remove_cleanup_items(ids: &[String]) -> Vec<String> {
    let wanted: Vec<String> = ids.to_vec();
    let removed = tokio::task::spawn_blocking(move || remove_blocking(&wanted))
        .await
        .unwrap_or_default();
    removed
}

/// v0.9.80: the BACKUP run — the report's own option («توی همون صفحه ی حذف
/// یدونه گذینه بزار به اسم backup this version و به صورت دیفالت هم تیکشو
/// خاموش کن … این گذینه میاد اپی که نصب شده رو کات میکنه میزاره توی
/// /Desktop به جای حذف کردن فایلش یه جورایی برای تست»). v0.9.108: the
/// cut is for the APPIMAGE ALONE (the field report: «کد backup this
/// version میاد هم appimage رو بک اپ میگیره هم یه نسخه از tui و gui
/// — فقط appimage رو باید بک اپ بگیره») — every selected AppImage file
/// (the home/install-folder copies and the running AppImage itself) is
/// CUT to the user's Desktop instead of deleted; a LOOSE binary (a
/// running TUI or GUI build, the dev tree's own executable) is removed
/// exactly like any other selected item and never lands on the Desktop.
/// Returns the removed ids plus the paths that landed on the Desktop.
pub async fn remove_cleanup_items_with_backup(
    ids: &[String],
    backup: bool,
) -> (Vec<String>, Vec<PathBuf>) {
    let wanted: Vec<String> = ids.to_vec();
    let outcome = tokio::task::spawn_blocking(move || remove_with_backup_blocking(&wanted, backup))
        .await
        .unwrap_or_default();
    outcome
}

/// v0.9.108: which FILE the backup option cuts — the AppImage alone. The
/// gate tests the path itself (the updater's own Sakura AppImage filter),
/// so the running AppImage and every installed AppImage copy ride to the
/// Desktop while a loose `sakura-netscope`/`-gui`/`-tui` binary deletes
/// like any other item («فقط appimage رو باید بک اپ بگیره»).
fn is_backup_file(path: &Path) -> bool {
    crate::services::updater::is_sakura_appimage(path)
}

/// v0.9.96: which cleanup ids constitute the INSTALL FOOTPRINT — everything
/// whose presence says "this program is installed on this machine" (the
/// updater's own `is_installed` reads exactly these: the home-folder copies,
/// the .desktop entry, the PATH wrapper, the icon, the shortcut, the binary).
/// Removing any of them is dismantling the install, not tidying data.
fn is_install_footprint_item(id: &str) -> bool {
    matches!(
        id,
        ITEM_HOME_COPY
            | ITEM_BINARY
            | ITEM_LAUNCHER
            | ITEM_ICON
            | ITEM_DESKTOP_SHORTCUT
            | ITEM_PATH_COMMAND
    )
}

/// v0.9.96: the pure decision — the first-run gates re-arm when the run
/// dismantled the install footprint AND nothing installed survives it (a
/// remaining entry, wrapper or copy keeps the gates armed as they were;
/// a data-only clean — settings, cache, logs — never touches them).
fn should_rearm_setup_gates(footprint_removed: bool, installed_now: bool) -> bool {
    footprint_removed && !installed_now
}

/// v0.9.96: re-arm BOTH first-run gates — the field report: «وقتی حذف
/// میکنی دیگه setup نشون نمیده انگار هنوز فایل هایی هست از این برنامه
/// توی جایی که کانفیگ هاشو سیو میکنه». The GUI/launcher gate is the
/// requirements setup record (`setup.toml`); the TUI boot gate is the
/// `tui_setup_answered` marker inside `settings.toml`. An uninstall that
/// removed the install footprint deletes the record and clears the marker,
/// so the NEXT run of any surviving copy offers the Setup gate again
/// exactly like a first run. Parameterised by the paths so the in-file
/// battery runs against tempdirs; a settings file that is already gone
/// (removed with its own item) simply leaves nothing to clear.
fn rearm_setup_gates_at(record: &Path, paths: &crate::persistence::AppPaths) {
    let _ = std::fs::remove_file(record);
    if let Ok(mut settings) = paths.load_settings() {
        if settings.tui_setup_answered {
            settings.tui_setup_answered = false;
            let _ = paths.save_settings(&settings);
        }
    }
}

/// v0.9.96: the real-path wrapper the removal runs call — the updater's
/// own discovery answers "is anything still installed?", and only a fully
/// dismantled install re-arms the gates.
fn rearm_setup_gates_if_uninstalled(footprint_removed: bool) {
    if should_rearm_setup_gates(footprint_removed, crate::services::updater::is_installed()) {
        rearm_setup_gates_at(
            &crate::services::requirements::setup_record_path(),
            &crate::persistence::AppPaths::discover(),
        );
    }
}

fn remove_with_backup_blocking(ids: &[String], backup: bool) -> (Vec<String>, Vec<PathBuf>) {
    let mut removed = Vec::new();
    let mut backed_up: Vec<PathBuf> = Vec::new();
    // v0.9.96: did this run dismantle the install footprint (an item that
    // existed on disk and is now gone)? Only that — never a plain data
    // clean — can re-arm the first-run gates below.
    let mut footprint_removed = false;
    for id in ids {
        let item = discover_cleanup_items()
            .into_iter()
            .find(|item| &item.id == id);
        let Some(item) = item else { continue };
        let mut all_gone = true;
        for path in &item.paths {
            if !path.exists() {
                continue;
            }
            // v0.9.108: the backup cut applies to the AppImage FILES only;
            // everything else (a loose binary, settings, cache, entries…)
            // is removed exactly as before.
            if backup && is_backup_file(path) {
                match move_to_desktop(path) {
                    Ok(destination) => backed_up.push(destination),
                    Err(_) => all_gone = false,
                }
            } else if remove_path(path).is_err() {
                all_gone = false;
            }
        }
        if all_gone {
            if item.exists && is_install_footprint_item(id) {
                footprint_removed = true;
            }
            removed.push(id.clone());
        }
    }
    // v0.9.96: an uninstall that took the install footprint down re-arms
    // the first-run gates (when nothing installed survives the run).
    rearm_setup_gates_if_uninstalled(footprint_removed);
    (removed, backed_up)
}

/// v0.9.80: CUT one file into a destination folder, keeping its own
/// name (a same-named file is never overwritten — the copy parks beside
/// it with a counter; a cross-device move falls back to copy-then-
/// delete). A directory is never cut: the backup option is for the app
/// FILE (a failed move simply reports the item as not removed — the
/// file stays where it was, nothing is lost).
fn cut_file_into(path: &Path, desktop: &Path) -> std::io::Result<PathBuf> {
    let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
        return Err(std::io::Error::other("the backup path carries no file name"));
    };
    // Park beside any same-named file: "name (2).ext", "name (3).ext", …
    let mut destination = desktop.join(file_name);
    let mut counter = 2u32;
    while destination.exists() {
        let stem = Path::new(file_name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or(file_name);
        let extension = Path::new(file_name)
            .extension()
            .and_then(|extension| extension.to_str());
        let candidate = match extension {
            Some(extension) => format!("{stem} ({counter}).{extension}"),
            None => format!("{stem} ({counter})"),
        };
        destination = desktop.join(candidate);
        counter += 1;
    }
    // A plain rename covers the usual same-filesystem cut; a cross-device
    // Desktop (EXDEV) falls back to copy-then-delete — either way the file
    // LANDS and leaves its old home, exactly what the report asked
    // («کات میکنه»).
    if std::fs::rename(path, &destination).is_err() {
        std::fs::copy(path, &destination)?;
        std::fs::remove_file(path)?;
    }
    Ok(destination)
}

/// v0.9.80: the backup cut's own destination — the user's Desktop (see
/// platform::desktop_directory).
fn move_to_desktop(path: &Path) -> std::io::Result<PathBuf> {
    let Some(desktop) = crate::platform::desktop_directory() else {
        return Err(std::io::Error::other("the user's Desktop directory is unknown"));
    };
    std::fs::create_dir_all(&desktop)?;
    cut_file_into(path, &desktop)
}

fn remove_blocking(ids: &[String]) -> Vec<String> {
    let mut removed = Vec::new();
    // v0.9.96: the same install-footprint watch the backup run keeps.
    let mut footprint_removed = false;
    for id in ids {
        let item = discover_cleanup_items()
            .into_iter()
            .find(|item| &item.id == id);
        let Some(item) = item else { continue };
        let mut all_gone = true;
        for path in &item.paths {
            if !path.exists() {
                continue;
            }
            if remove_path(path).is_err() {
                all_gone = false;
            }
        }
        if all_gone {
            if item.exists && is_install_footprint_item(id) {
                footprint_removed = true;
            }
            removed.push(id.clone());
        }
    }
    // v0.9.96: an uninstall that took the install footprint down re-arms
    // the first-run gates (when nothing installed survives the run).
    rearm_setup_gates_if_uninstalled(footprint_removed);
    removed
}

/// Remove one path; a path that is already gone counts as removed
/// (idempotent — NotFound is success, everything else is an error).
fn remove_path(path: &Path) -> std::io::Result<()> {
    if path.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }
}

/// Total size of one path (file bytes, or a recursive directory walk).
fn path_size(path: &Path) -> u64 {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if metadata.is_file() {
        return metadata.len();
    }
    if !metadata.is_dir() {
        return 0;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        total += path_size(&entry.path());
    }
    total
}

/// Collapse paths that appear twice (e.g. identical config/data roots).
fn dedupe_paths(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut seen: Vec<PathBuf> = Vec::new();
    for path in paths {
        if !seen.contains(&path) {
            seen.push(path);
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_covers_every_documented_item() {
        let items = discover_cleanup_items();
        let ids: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
        for expected in [
            ITEM_SETTINGS,
            ITEM_DATA,
            ITEM_CACHE,
            ITEM_SUITE,
            ITEM_LAUNCHER,
            ITEM_ICON,
            ITEM_DESKTOP_SHORTCUT,
            ITEM_HOME_COPY,
            ITEM_PATH_COMMAND,
            ITEM_BINARY,
        ] {
            assert!(ids.contains(&expected), "missing cleanup item {expected}");
        }
        // Ids stay unique — the UI keys its checkboxes on them.
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len());
    }

    #[test]
    fn removal_with_no_selection_is_a_noop_inside_a_runtime() {
        // remove_cleanup_items rides tokio's blocking pool; with an empty
        // selection it must simply report "nothing removed".
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let removed = runtime.block_on(remove_cleanup_items(&[]));
        assert!(removed.is_empty());
    }

    #[test]
    fn remove_path_deletes_files_and_directories() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("nested").join("settings.toml");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, b"schema_version = 3\n").unwrap();
        assert!(remove_path(&file).is_ok());
        assert!(!file.exists());
        assert!(remove_path(dir.path()).is_ok());
        assert!(!dir.path().exists());
        // Removing a missing path is fine (idempotent).
        assert!(remove_path(&file).is_ok());
    }

    #[test]
    fn path_size_counts_directories_recursively() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.txt"), vec![0u8; 512]).unwrap();
        let nested = dir.path().join("deep");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("b.txt"), vec![0u8; 128]).unwrap();
        assert_eq!(path_size(dir.path()), 640);
    }

    /// v0.9.80: the backup cut — a file rides to the destination folder,
    /// a same-named file is never overwritten (the counter parks beside
    /// it), and the app-file items alone are cut (never a directory).
    #[test]
    fn the_backup_cut_moves_files_without_overwriting() {
        let home = tempfile::tempdir().unwrap();
        // The fake "installed app" plus a same-named squatter in the cut's
        // destination (the production path resolves the user's real
        // Desktop; the battery drives the pure core at a tempdir).
        let target_dir = home.path().join("cut");
        std::fs::create_dir_all(&target_dir).unwrap();
        let app = home.path().join("SakuraNetScope-0.9.80-x86_64.AppImage");
        std::fs::write(&app, b"binary-bytes").unwrap();
        let squatter = target_dir.join("SakuraNetScope-0.9.80-x86_64.AppImage");
        std::fs::write(&squatter, b"old").unwrap();
        let destination = cut_file_into(&app, &target_dir).unwrap();
        assert!(!app.exists(), "the original file was not cut away");
        assert!(destination.exists());
        assert!(squatter.exists(), "a same-named file was overwritten");
        assert_eq!(
            destination.file_name().and_then(|n| n.to_str()).unwrap(),
            "SakuraNetScope-0.9.80-x86_64 (2).AppImage"
        );

        // v0.9.108: the backup gate tests the FILE, not the item id — an
        // AppImage (whatever folder it lives in, the running one included)
        // is cut, while a loose TUI/GUI/launcher binary deletes like any
        // other item and never lands on the Desktop.
        let appimage = home.path().join("SakuraNetScope-0.9.108-x86_64.AppImage");
        std::fs::write(&appimage, b"appimage-bytes").unwrap();
        assert!(is_backup_file(&appimage));
        for loose in ["sakura-netscope", "sakura-netscope-gui", "sakura-netscope-tui"] {
            let binary = home.path().join(loose);
            std::fs::write(&binary, b"elf-bytes").unwrap();
            assert!(!is_backup_file(&binary), "{loose} must not be backed up");
        }
        // A non-Sakura AppImage is never rescued either.
        let stranger = home.path().join("SomeOtherApp-1.0.AppImage");
        std::fs::write(&stranger, b"stranger").unwrap();
        assert!(!is_backup_file(&stranger));
    }

    /// The backup run against a runtime: an empty selection with the
    /// backup ON is still a plain no-op, and the plain remove path (the
    /// TUI's own caller) keeps answering its old shape.
    #[test]
    fn the_backup_run_and_the_plain_run_both_answer_their_shapes() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let (removed, backed_up) =
            runtime.block_on(remove_cleanup_items_with_backup(&[], true));
        assert!(removed.is_empty());
        assert!(backed_up.is_empty());
        let plain = runtime.block_on(remove_cleanup_items(&[]));
        assert!(plain.is_empty());
    }

    /// v0.9.96: the install-footprint membership — the app-file items and
    /// the integration items (entry, icon, shortcut, PATH wrapper) all
    /// count; the DATA items (settings, data, cache, the suite roots)
    /// never do, so a data-only clean can never re-arm the first-run
    /// gates.
    #[test]
    fn the_install_footprint_covers_the_integration_items_only() {
        for id in [
            ITEM_HOME_COPY,
            ITEM_BINARY,
            ITEM_LAUNCHER,
            ITEM_ICON,
            ITEM_DESKTOP_SHORTCUT,
            ITEM_PATH_COMMAND,
        ] {
            assert!(is_install_footprint_item(id), "{id} is footprint");
        }
        for id in [ITEM_SETTINGS, ITEM_DATA, ITEM_CACHE, ITEM_SUITE] {
            assert!(
                !is_install_footprint_item(id),
                "{id} is data, never footprint"
            );
        }
    }

    /// v0.9.96: the pure decision — the gates re-arm ONLY when the run
    /// dismantled the footprint AND nothing installed survives it. A
    /// remaining entry/wrapper/copy keeps them armed; a data-only clean
    /// never touches them.
    #[test]
    fn the_gates_rearm_only_for_a_fully_dismantled_install() {
        assert!(should_rearm_setup_gates(true, false));
        assert!(!should_rearm_setup_gates(true, true), "still installed");
        assert!(!should_rearm_setup_gates(false, false), "a data-only clean");
        assert!(!should_rearm_setup_gates(false, true));
    }

    /// v0.9.96: the re-arm itself (against a tempdir): the requirements
    /// setup record is deleted, the answered TUI gate marker inside the
    /// settings is cleared, and a settings file that never carried the
    /// marker is left byte-identical (no pointless rewrite).
    #[test]
    fn the_rearm_deletes_the_record_and_clears_the_gate_marker() {
        let dir = tempfile::tempdir().unwrap();
        let paths = crate::persistence::AppPaths {
            config_dir: dir.path().to_path_buf(),
            data_dir: dir.path().to_path_buf(),
            cache_dir: dir.path().to_path_buf(),
            settings_file: dir.path().join("settings.toml"),
            providers_file: dir.path().join("providers.conf"),
            speedtest_file: dir.path().join("speedtest.conf"),
            install_manifest: dir.path().join("manifest.toml"),
            log_file: dir.path().join("log"),
        };
        // An answered machine: the marker set, the setup record present.
        let mut answered = crate::model::Settings::default();
        answered.tui_setup_answered = true;
        paths.save_settings(&answered).unwrap();
        let record = dir.path().join("setup.toml");
        std::fs::write(&record, "schema_version = 1\ncompleted = true\n").unwrap();
        rearm_setup_gates_at(&record, &paths);
        assert!(!record.exists(), "the setup record is gone");
        assert!(
            !paths.load_settings().unwrap().tui_setup_answered,
            "the TUI gate marker is cleared"
        );
        // A never-answered machine: nothing to clear, and the settings
        // file is not rewritten (the marker never existed).
        let mut fresh = crate::model::Settings::default();
        fresh.tui_setup_answered = false;
        paths.save_settings(&fresh).unwrap();
        let before = std::fs::read_to_string(paths.settings_file.clone()).unwrap();
        rearm_setup_gates_at(&record, &paths);
        let after = std::fs::read_to_string(paths.settings_file.clone()).unwrap();
        assert_eq!(before, after, "a fresh settings file is not rewritten");
    }
}
