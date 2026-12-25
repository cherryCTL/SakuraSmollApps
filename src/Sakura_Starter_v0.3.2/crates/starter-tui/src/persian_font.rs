//! The Persian kitty font installer (v0.9.19).
//!
//! One Settings action installs everything the Persian TUI needs in kitty,
//! from inside the running AppImage — the Vazirmatn TTFs and the
//! kitty-persian.conf symbol_map are embedded in this binary at build time
//! (see build.rs), so no download and no extracted release folder are
//! involved.
//!
//! What the installer does, exactly once and idempotently:
//!
//! 1. `~/.local/share/fonts/Vazirmatn-*.ttf` — writes the bundled fonts
//!    (only when a file's bytes actually differ — a re-run never churns).
//! 2. `fc-cache -f` — refreshes the fontconfig cache (best-effort; a
//!    missing fc-cache is reported, not fatal).
//! 3. `~/.config/kitty/sakura-persian.conf` — our own stable copy of the
//!    symbol_map, so the include never points into the AppImage's
//!    ephemeral mount point.
//! 4. `~/.config/kitty/kitty.conf` — APPENDS one `include` line pointing
//!    at (3). The user's kitty.conf is never rewritten: the file is opened
//!    in append mode, and the line is added only when no line already
//!    references our conf (no duplicates on re-run).
//!
//! v0.9.20: the installer runs OFF the event loop (spawn_blocking, see
//! `CoreMsg::RunPersianFontInstall`) and finishes with a best-effort
//! `kitty @ load-config` ([`reload_kitty_config`]) so a running kitty can
//! pick the fonts up without a restart.

/// The generated embedded pack (fonts + conf). Gated by the build cfg —
/// without the cfg the whole installer reports [`PackState::Unavailable`].
#[cfg(embedded_persian_kitty_pack)]
mod pack {
    include!(concat!(env!("OUT_DIR"), "/persian_pack_assets.rs"));
}

/// Where the installer writes inside a home directory.
pub struct InstallPaths {
    pub fonts_dir: std::path::PathBuf,
    pub kitty_dir: std::path::PathBuf,
}

impl InstallPaths {
    /// The conventional user locations: `~/.local/share/fonts` and
    /// `~/.config/kitty`.
    pub fn for_home(home: &std::path::Path) -> Self {
        Self {
            fonts_dir: home.join(".local/share/fonts"),
            kitty_dir: home.join(".config/kitty"),
        }
    }

    /// Our own stable conf copy (never inside the AppImage mount).
    pub fn persian_conf(&self) -> std::path::PathBuf {
        self.kitty_dir.join("sakura-persian.conf")
    }

    /// The user's kitty.conf.
    pub fn kitty_conf(&self) -> std::path::PathBuf {
        self.kitty_dir.join("kitty.conf")
    }
}

/// The include line appended to kitty.conf — `~` because kitty expands it
/// in include paths, keeping the line valid for any username.
pub const INCLUDE_LINE: &str = "include ~/.config/kitty/sakura-persian.conf";

/// Whether the embedded pack is present in this build.
pub fn pack_available() -> bool {
    cfg!(embedded_persian_kitty_pack)
}

/// Whether one line of a config file already references our conf — used to
/// avoid duplicate include lines. Matched on the path suffix so a hand-edited
/// absolute variant (`/home/x/.config/kitty/sakura-persian.conf`) is still
/// recognized.
pub fn includes_persian_conf(line: &str) -> bool {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("include") {
        if rest.trim_start().starts_with('~') || rest.trim_start().starts_with('/') {
            return rest.contains("sakura-persian.conf");
        }
    }
    false
}

/// The outcome of one install run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InstallReport {
    pub fonts_written: usize,
    pub fonts_unchanged: usize,
    pub fc_cache_ran: bool,
    /// fc-cache was missing or failed — the fonts landed but the cache
    /// refresh did not run.
    pub fc_cache_failed: bool,
    /// The include line was appended to kitty.conf (false when it was
    /// already there).
    pub include_added: bool,
}

impl InstallReport {
    /// Everything the user asked for is in place.
    pub fn fully_installed(&self) -> bool {
        (self.fonts_written + self.fonts_unchanged) > 0 && (self.include_added || self.already_installed())
    }

    /// The include line already existed before this run.
    pub fn already_installed(&self) -> bool {
        self.fonts_unchanged > 0 && !self.include_added && self.fonts_written == 0
    }
}

/// Whether the Persian pack is already fully installed for this home:
/// every bundled font byte-identical on disk AND the include line present
/// in kitty.conf.
pub fn installed(home: &std::path::Path) -> bool {
    #[cfg(embedded_persian_kitty_pack)]
    {
        let paths = InstallPaths::for_home(home);
        fonts_present(&paths) && kitty_include_present(&paths)
    }
    #[cfg(not(embedded_persian_kitty_pack))]
    {
        let _ = home;
        false
    }
}

/// Best-effort ask to a RUNNING kitty to reload its config — and with it
/// the fonts — so the freshly installed pack can activate without a
/// restart: `kitty @ load-config` is the remote-control twin of
/// ctrl+shift+f5. Remote control is off by default, so on most machines
/// this fails instantly and silently; the done-note then names the manual
/// path. Returns whether the command reported success.
pub fn reload_kitty_config() -> bool {
    std::process::Command::new("kitty")
        .arg("@")
        .arg("load-config")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// Every bundled font exists on disk with the same bytes.
#[cfg(embedded_persian_kitty_pack)]
fn fonts_present(paths: &InstallPaths) -> bool {
    for (name, bytes) in pack::PACK_FONTS {
        match std::fs::read(paths.fonts_dir.join(name)) {
            Ok(on_disk) if on_disk == *bytes => {}
            _ => return false,
        }
    }
    true
}

/// The include line is present in kitty.conf (a missing kitty.conf means
/// not installed — the installer creates it).
fn kitty_include_present(paths: &InstallPaths) -> bool {
    match std::fs::read_to_string(paths.kitty_conf()) {
        Ok(contents) => contents.lines().any(includes_persian_conf),
        Err(_) => false,
    }
}

/// Run the installer against a home directory. `run_fc_cache` spawns the
/// real `fc-cache -f` (the live path); tests pass `false` to stay hermetic.
pub fn install(home: &std::path::Path, run_fc_cache: bool) -> Result<InstallReport, String> {
    #[cfg(embedded_persian_kitty_pack)]
    {
        let paths = InstallPaths::for_home(home);
        let mut report = InstallReport::default();

        // 1. Fonts → ~/.local/share/fonts (skip identical files).
        std::fs::create_dir_all(&paths.fonts_dir)
            .map_err(|error| format!("creating {}: {error}", paths.fonts_dir.display()))?;
        for (name, bytes) in pack::PACK_FONTS {
            let target = paths.fonts_dir.join(name);
            match std::fs::read(&target) {
                Ok(existing) if existing == *bytes => {
                    report.fonts_unchanged += 1;
                    continue;
                }
                _ => {}
            }
            std::fs::write(&target, bytes)
                .map_err(|error| format!("writing {}: {error}", target.display()))?;
            report.fonts_written += 1;
        }

        // 2. fc-cache -f (best-effort).
        if run_fc_cache {
            match std::process::Command::new("fc-cache")
                .arg("-f")
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
            {
                Ok(status) if status.success() => report.fc_cache_ran = true,
                _ => report.fc_cache_failed = true,
            }
        }

        // 3. Our own stable conf copy.
        std::fs::create_dir_all(&paths.kitty_dir)
            .map_err(|error| format!("creating {}: {error}", paths.kitty_dir.display()))?;
        std::fs::write(paths.persian_conf(), pack::PACK_KITTY_CONF)
            .map_err(|error| format!("writing {}: {error}", paths.persian_conf().display()))?;

        // 4. Append the include line to kitty.conf — never rewrite, never
        //    duplicate.
        let existing = std::fs::read_to_string(paths.kitty_conf()).unwrap_or_default();
        if existing.lines().any(includes_persian_conf) {
            // Already wired; nothing to append.
        } else {
            let mut appended = String::new();
            if !existing.is_empty() && !existing.ends_with('\n') {
                appended.push('\n');
            }
            appended.push_str(INCLUDE_LINE);
            appended.push('\n');
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(paths.kitty_conf())
                .map_err(|error| format!("opening {}: {error}", paths.kitty_conf().display()))?;
            use std::io::Write;
            file.write_all(appended.as_bytes())
                .map_err(|error| format!("appending to {}: {error}", paths.kitty_conf().display()))?;
            report.include_added = true;
        }

        Ok(report)
    }
    #[cfg(not(embedded_persian_kitty_pack))]
    {
        let _ = (home, run_fc_cache);
        Err("no Persian font pack is bundled with this build".to_string())
    }
}

/// The outcome of one uninstall run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UninstallReport {
    /// Font files removed from ~/.local/share/fonts.
    pub fonts_removed: usize,
    /// Our sakura-persian.conf was deleted.
    pub conf_removed: bool,
    /// Our include line(s) were removed from kitty.conf.
    pub include_removed: bool,
    pub fc_cache_ran: bool,
    /// fc-cache was missing or failed.
    pub fc_cache_failed: bool,
}

/// v0.9.21: the toggle's other half — remove everything the installer put
/// in place, exactly and only that:
///
/// 1. the bundled font FILES (by name — anything else the user keeps in
///    `~/.local/share/fonts` is untouched, including a Vazirmatn they
///    installed themselves under a different name);
/// 2. our own `~/.config/kitty/sakura-persian.conf`;
/// 3. our include line(s) from kitty.conf — the one rewrite this app
///    ever does to the user's config: the file is re-written with every
///    line byte-identical except ours, and only when ours is present;
/// 4. `fc-cache -f` (best-effort).
///
/// Idempotent: a re-run reports nothing removed and leaves nothing behind.
pub fn uninstall(home: &std::path::Path, run_fc_cache: bool) -> Result<UninstallReport, String> {
    #[cfg(embedded_persian_kitty_pack)]
    {
        let paths = InstallPaths::for_home(home);
        let mut report = UninstallReport::default();

        // 1. The bundled font files.
        for (name, _) in pack::PACK_FONTS {
            let target = paths.fonts_dir.join(name);
            match std::fs::remove_file(&target) {
                Ok(()) => report.fonts_removed += 1,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("removing {}: {error}", target.display()))
                }
            }
        }

        // 2. Our stable conf copy.
        match std::fs::remove_file(paths.persian_conf()) {
            Ok(()) => report.conf_removed = true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!("removing {}: {error}", paths.persian_conf().display()))
            }
        }

        // 3. Our include lines out of kitty.conf — a filtered rewrite
        //    that keeps every other line byte-identical.
        let existing = std::fs::read_to_string(paths.kitty_conf()).unwrap_or_default();
        if existing.lines().any(includes_persian_conf) {
            let had_trailing_newline = existing.ends_with('\n');
            let mut filtered = String::with_capacity(existing.len());
            for line in existing.lines() {
                if includes_persian_conf(line) {
                    continue;
                }
                filtered.push_str(line);
                filtered.push('\n');
            }
            if !had_trailing_newline && filtered.ends_with('\n') {
                // The original had no final newline; keep it that way.
                filtered.pop();
            }
            std::fs::write(paths.kitty_conf(), filtered)
                .map_err(|error| format!("rewriting {}: {error}", paths.kitty_conf().display()))?;
            report.include_removed = true;
        }

        // 4. fc-cache -f (best-effort).
        if run_fc_cache {
            match std::process::Command::new("fc-cache")
                .arg("-f")
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
            {
                Ok(status) if status.success() => report.fc_cache_ran = true,
                _ => report.fc_cache_failed = true,
            }
        }

        Ok(report)
    }
    #[cfg(not(embedded_persian_kitty_pack))]
    {
        let _ = (home, run_fc_cache);
        Err("no Persian font pack is bundled with this build".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_home(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "sakura-persian-font-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp home");
        dir
    }

    #[test]
    fn include_line_detector() {
        assert!(includes_persian_conf(INCLUDE_LINE));
        assert!(includes_persian_conf("  include ~/.config/kitty/sakura-persian.conf  "));
        assert!(includes_persian_conf(
            "include /home/ali/.config/kitty/sakura-persian.conf"
        ));
        assert!(!includes_persian_conf("include other.conf"));
        assert!(!includes_persian_conf("# include ~/.config/kitty/sakura-persian.conf"));
        assert!(!includes_persian_conf("map ctrl+c copy"));
    }

    #[cfg(embedded_persian_kitty_pack)]
    #[test]
    fn install_is_idempotent_and_never_duplicates_the_include() {
        let home = temp_home("idempotent");

        // First run: fonts written, include appended.
        let first = install(&home, false).expect("first install");
        assert!(first.fonts_written > 0, "the bundled fonts land on disk");
        assert!(first.include_added, "the include line is appended");
        assert!(first.fc_cache_ran == false && first.fc_cache_failed == false);

        // kitty.conf keeps the appended line and nothing else was touched.
        let conf = std::fs::read_to_string(InstallPaths::for_home(&home).kitty_conf())
            .expect("kitty.conf exists");
        assert_eq!(conf.lines().filter(|l| includes_persian_conf(l)).count(), 1);
        assert!(conf.lines().any(|l| l.trim() == INCLUDE_LINE));

        // Second run: nothing rewritten, no duplicate include.
        let second = install(&home, false).expect("second install");
        assert_eq!(second.fonts_written, 0);
        assert_eq!(second.fonts_unchanged, first.fonts_written);
        assert!(!second.include_added);
        let conf_again =
            std::fs::read_to_string(InstallPaths::for_home(&home).kitty_conf()).unwrap();
        assert_eq!(conf, conf_again, "kitty.conf is byte-identical after re-run");
        assert!(installed(&home), "the installed() probe agrees");

        let _ = std::fs::remove_dir_all(&home);
    }

    #[cfg(embedded_persian_kitty_pack)]
    #[test]
    fn install_appends_without_rewriting_an_existing_kitty_conf() {
        let home = temp_home("append");
        let paths = InstallPaths::for_home(&home);
        std::fs::create_dir_all(&paths.kitty_dir).expect("kitty dir");
        // The user's own config — must survive untouched, byte for byte.
        let user_config = "font_size 11.0\n# my custom line\nenable_audio_bell no\n";
        std::fs::write(paths.kitty_conf(), user_config).expect("seed kitty.conf");

        let report = install(&home, false).expect("install over existing conf");
        assert!(report.include_added);
        let after = std::fs::read_to_string(paths.kitty_conf()).unwrap();
        assert!(
            after.starts_with(user_config),
            "the user's config leads, untouched"
        );
        assert_eq!(after.lines().count(), user_config.lines().count() + 1);
        assert_eq!(
            after.lines().last().map(str::trim),
            Some(INCLUDE_LINE.trim())
        );

        let _ = std::fs::remove_dir_all(&home);
    }

    #[cfg(embedded_persian_kitty_pack)]
    #[test]
    fn a_hand_edited_absolute_include_is_recognized_not_duplicated() {
        let home = temp_home("absolute");
        let paths = InstallPaths::for_home(&home);
        std::fs::create_dir_all(&paths.kitty_dir).expect("kitty dir");
        let absolute = format!(
            "include {}/.config/kitty/sakura-persian.conf",
            home.display()
        );
        std::fs::write(paths.kitty_conf(), format!("font_size 12.0\n{absolute}\n")).unwrap();

        let report = install(&home, false).expect("install with manual include");
        assert!(!report.include_added, "no second include line is appended");
        let after = std::fs::read_to_string(paths.kitty_conf()).unwrap();
        assert_eq!(after.lines().filter(|l| includes_persian_conf(l)).count(), 1);

        let _ = std::fs::remove_dir_all(&home);
    }

    #[cfg(not(embedded_persian_kitty_pack))]
    #[test]
    fn without_the_pack_the_installer_reports_unavailable() {
        assert!(!pack_available());
        let home = temp_home("no-pack");
        assert!(install(&home, false).is_err());
        let _ = std::fs::remove_dir_all(&home);
    }

    #[cfg(embedded_persian_kitty_pack)]
    #[test]
    fn uninstall_removes_exactly_what_the_installer_added() {
        let home = temp_home("uninstall");
        install(&home, false).expect("install");

        // A font the USER put next to ours, and a config line of their
        // own — both must survive the uninstall untouched.
        let paths = InstallPaths::for_home(&home);
        let user_font = paths.fonts_dir.join("MyOwnFont-Regular.ttf");
        std::fs::write(&user_font, b"user font bytes").expect("seed user font");
        let user_config = "font_size 11.0\n# my custom line\nenable_audio_bell no\n";
        std::fs::write(paths.kitty_conf(), format!("{user_config}{INCLUDE_LINE}\n"))
            .expect("seed kitty.conf with our include");

        let report = uninstall(&home, false).expect("uninstall");
        assert_eq!(report.fonts_removed, pack::PACK_FONTS.len());
        assert!(report.conf_removed);
        assert!(report.include_removed);
        assert!(!installed(&home), "the probe agrees it is gone");

        // The user's font survived.
        assert_eq!(std::fs::read(&user_font).unwrap(), b"user font bytes");
        // kitty.conf is byte-identical to the user's own three lines.
        let after = std::fs::read_to_string(paths.kitty_conf()).unwrap();
        assert_eq!(after, user_config);
        // Our conf copy is gone.
        assert!(!paths.persian_conf().exists());

        let _ = std::fs::remove_dir_all(&home);
    }

    #[cfg(embedded_persian_kitty_pack)]
    #[test]
    fn uninstall_is_idempotent_and_never_touches_a_clean_config() {
        let home = temp_home("uninstall-clean");
        // Nothing installed: the uninstall reports nothing and creates
        // nothing (no kitty.conf materialises).
        let report = uninstall(&home, false).expect("clean uninstall");
        assert_eq!(report.fonts_removed, 0);
        assert!(!report.conf_removed);
        assert!(!report.include_removed);
        assert!(!InstallPaths::for_home(&home).kitty_conf().exists());

        // A config that never carried our line stays byte-identical.
        let paths = InstallPaths::for_home(&home);
        std::fs::create_dir_all(&paths.kitty_dir).expect("kitty dir");
        let user_config = "font_size 12.0\n";
        std::fs::write(paths.kitty_conf(), user_config).expect("seed");
        let report = uninstall(&home, false).expect("second clean uninstall");
        assert!(!report.include_removed);
        assert_eq!(std::fs::read_to_string(paths.kitty_conf()).unwrap(), user_config);

        let _ = std::fs::remove_dir_all(&home);
    }

    #[cfg(embedded_persian_kitty_pack)]
    #[test]
    fn uninstall_preserves_a_config_without_a_trailing_newline() {
        let home = temp_home("uninstall-no-newline");
        let paths = InstallPaths::for_home(&home);
        std::fs::create_dir_all(&paths.kitty_dir).expect("kitty dir");
        // Our include is the LAST line and the file has no final newline.
        let user_config = "font_size 11.0\nenable_audio_bell no";
        std::fs::write(paths.kitty_conf(), format!("{user_config}\n{INCLUDE_LINE}")).unwrap();

        let report = uninstall(&home, false).expect("uninstall");
        assert!(report.include_removed);
        assert_eq!(
            std::fs::read_to_string(paths.kitty_conf()).unwrap(),
            user_config,
            "the user's lines survive byte-identical, no newline added"
        );

        let _ = std::fs::remove_dir_all(&home);
    }
}
