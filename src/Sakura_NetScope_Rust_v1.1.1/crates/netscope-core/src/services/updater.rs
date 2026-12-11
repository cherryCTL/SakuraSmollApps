//! Self-update flow (v0.9.63).
//!
//! Field report: «سیستم اپدیت — الان اپ وقتی اجرا میشه برای اولین بار باید چک
//! کنه ببینه کدوم نسخه اس خودش؛ بعدش چک کنه ببینه قبلا نسخه‌ای قدیمی نصب شده
//! با دکمه‌ی install؛ اگه نصب شده بود یدونه pop up درست کنه با دوتا علامت تیک
//! و ضربدر و توش بپرسه ایا اپدیت بشه یا نه؛ اگه نوشته بود اره اپ جدید رو
//! جایگذین قبلی کنه توی جایی که نصب شده بعد فایل .desktop از اول بسازه باز؛
//! سیستم اپدیته دیگه باید خودشو دقیق اپدیت کنه؛ اپ قبلی هم میتونه پاک کنه
//! مستقیم بزاره توی پوشه‌ی trash» — پنج گام:
//!
//! 1. **نسخه‌ی خودش** — the app reads its OWN build version (`CARGO_PKG_VERSION`,
//!    the one canonical product SemVer) and the AppImage it is running from
//!    (`$APPIMAGE`); without a running AppImage there is nothing to update WITH,
//!    so no plan is offered (a portable run of the exact same version never
//!    pops anything either — only strictly OLDER installed copies do).
//! 2. **کشفِ نصبِ قدیمی** — every installed AppImage the Install button can
//!    have created is discovered: the `~/Applications` / `~/AppImages` folder
//!    copies (the cleaner's exact filter — `.appimage` extension, the
//!    AppID `netscope` in the stem; v1.1.1: the AppID alone, never the
//!    family word), the `Exec=` target of the user-local
//!    `sakura-netscope.desktop` entry (an install without the copy option),
//!    and the target inside the `~/.local/bin/sakura-netscope` PATH wrapper.
//!    Each file's version is parsed from its NAME (`SakuraNetScope-0.9.61-…`
//!    → `0.9.61`); the running file itself is excluded.
//! 3. **pop-upِ تیک و ضربدر** — when the newest installed copy is strictly
//!    older, the GUI's UpdateDialog asks one question with two icon buttons
//!    (✓ update / ✗ decline). Declining only hides it for this run.
//! 4. **جایگذینیِ دقیق** — `perform_update` copies the RUNNING AppImage into
//!    the old install's directory under its canonical versioned name
//!    (`SakuraNetScope-<version>-<arch>.AppImage`, so the NEXT update can
//!    parse the version again), makes it executable, rebuilds the .desktop
//!    entry from scratch for the new file, and refreshes the desktop shortcut
//!    and the PATH wrapper wherever they exist.
//! 5. **سطل زباله** — every older copy is moved to the freedesktop trash
//!    (`gio trash` when the tool exists, otherwise the spec's own
//!    `~/.local/share/Trash/files` + `.trashinfo` pair), never silently
//!    destroyed. A copy whose trash move fails simply stays — the next run
//!    offers the update again, which is honest rather than nagging.
//!
//! Everything is strictly inside `$HOME`, best-effort, and Linux-only (the
//! product ships exactly one Linux artifact — the AppImage).
//!
//! v0.9.65 — the desktop shortcut's own delete-and-rebuild (a field report:
//! «دسکتاپ شورتکاتی که میسازه توی پوشه‌ی desktop میزاره؛ اون رو پاک نمی‌کنه از
//! اول بسازه موقع اپدیت — این باعث میشه شورتکاتِ دسکتاپِ اپ دیگه کار نکنه بعدِ
//! اپدیت؛ باید بیاد اون رو هم تشخیص بده، پاک کنه و دوباره برای نسخه‌ی جدید
//! بسازه»). The v0.9.63 flow only COPIED the fresh entry over the one path
//! `desktop_shortcut_path()` guessed; a shortcut that sat somewhere else (a
//! localized or renamed Desktop, a stale file still pointing at the
//! just-trashed old copy) was never touched and died pointing at nothing.
//! Now `discover_desktop_shortcuts` finds EVERY desktop launcher the Install
//! flow can have left — both the XDG desktop folder and `~/Desktop`, matched
//! by the product's own name OR by a `Exec=` line that names the product,
//! so even a DEAD shortcut (its target already trashed) is found — and the
//! update REMOVES each one and rebuilds it from scratch for the new file
//! (0o755, plus the best-effort `gio` trust bit the desktops that gate
//! launchers expect). The discovery never touches a foreign `.desktop`.

use std::path::{Path, PathBuf};

use crate::platform::desktop_entry::{
    self, HomeFolder, desktop_entry_path, desktop_icon_path, desktop_shortcut_path,
    path_command_contents, path_command_path,
};

/// v0.9.63: this build's own product version — the same canonical SemVer the
/// About screen, the launcher `--version` line and the release artifacts
/// carry. Every "is the installed copy older?" comparison reads it.
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// v0.9.63: the update the popup offers. Built by [`find_update_plan`] and
/// executed by [`perform_update`]; the GUI dialog renders it verbatim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdatePlan {
    /// Version of the newest older copy (shown in the popup's question).
    pub old_version: String,
    /// This build's version (shown in the popup's question).
    pub new_version: String,
    /// Directory the new file lands in — the OLD install's own directory, so
    /// the replacement happens exactly where the previous version lived.
    pub install_dir: PathBuf,
    /// Canonical file name for the new copy (`SakuraNetScope-<ver>-<arch>
    /// .AppImage`) — the name carries the version so the NEXT update can
    /// parse it back out of the file name.
    pub new_file_name: String,
    /// Every strictly older installed copy, newest first — ALL of them are
    /// trashed by the update, so no stale older copy survives to re-trigger
    /// the popup on the next run.
    pub older_copies: Vec<PathBuf>,
}

impl UpdatePlan {
    /// Where the new build lands: the old install's directory + the
    /// canonical versioned file name.
    pub fn destination(&self) -> PathBuf {
        self.install_dir.join(&self.new_file_name)
    }
}

/// v0.9.63: what one update run actually did, for notes and tests.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpdateReport {
    /// Where the new build now lives (the plan's destination).
    pub new_path: PathBuf,
    /// Whether the running AppImage had to be copied in (false when the
    /// running file already sat exactly at the destination).
    pub copied: bool,
    /// Older copies moved to the trash.
    pub trashed: Vec<PathBuf>,
    /// Older copies that could not be trashed (they stay on disk).
    pub trash_failed: Vec<PathBuf>,
    /// Whether the .desktop entry was (re)written for the new file.
    pub entry_refreshed: bool,
    /// Whether the desktop shortcut was refreshed (it must pre-exist).
    pub shortcut_refreshed: bool,
    /// Whether the `~/.local/bin/sakura-netscope` wrapper was refreshed
    /// (it must pre-exist).
    pub path_command_refreshed: bool,
    /// v0.9.74: whether the RUNNING copy the update was offered FROM also
    /// went to the trash after the new build landed — the update popup's
    /// twin of the install dialog's `trash_source` checkbox (the field
    /// report: "وقتی میزنی update باید کپی کرد اون نسخه ای که الان اجرا
    /// میشه رو پاک کنه"). False whenever no real copy happened (the
    /// running file already sat at the destination) or the walk had
    /// already trashed that same file as an older copy.
    pub source_trashed: bool,
}

/// v0.9.63: the AppImage this process is running from — the update's source
/// file. `None` for every non-AppImage run (bare binaries, dev runs, other
/// platforms), which is exactly when no update can be offered.
pub fn running_app_image() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .filter(|path| path.is_file())
}

/// v0.9.63: the startup check. Reads this build's own version, discovers
/// every installed AppImage the Install flow can have created, and offers a
/// plan when at least one is strictly older than this build. Cheap (two
/// directory scans plus two small file reads) and side-effect free.
pub fn find_update_plan() -> Option<UpdatePlan> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let source = running_app_image()?;
    let candidates = collect_installed_copies(&source);
    plan_from_candidates(candidates, CURRENT_VERSION)
}

/// v0.9.63: run the plan. Copies the running AppImage into the old install's
/// directory under its canonical versioned name (executable), moves EVERY
/// older copy to the freedesktop trash, rebuilds the .desktop entry from
/// scratch for the new file, and refreshes the desktop shortcut and PATH
/// wrapper wherever they exist. Nothing is written outside `$HOME`.
pub fn perform_update(plan: &UpdatePlan) -> Result<UpdateReport, String> {
    let source = running_app_image()
        .ok_or_else(|| "the self-update needs the AppImage build".to_string())?;
    let mut report = perform_update_with(&UpdateTargets::user_local(), &source, plan)?;
    // v0.9.74: the field report's own ask — once the new build has landed
    // and a REAL copy happened, the RUNNING original goes to the trash
    // exactly like the install dialog's checked box: "باید کپی کرد اون
    // نسخه ای که الان اجرا میشه رو پاک کنه". The guards mirror the
    // install flow's: never the destination itself, never a file the
    // walk already trashed, and a failed move stays silent (the file
    // stays on disk; the note only reports success).
    trash_source_after_update(&mut report, &source, trash_file);
    Ok(report)
}

/// v0.9.70: run the plan with an EXPLICIT source file — the remote update's
/// own path. The GitHub flow downloads the newer AppImage itself, so the
/// "new build" is no longer the file this process runs from but the freshly
/// downloaded one; everything else (the destination, the trash sweep, the
/// entry/shortcut/wrapper rebuild) is exactly the v0.9.63 flow. The source
/// here is a disposable temp download — it is REMOVED by the caller, never
/// trashed, so the running-file step stays exclusive to the LOCAL flow.
pub fn perform_update_from(source: &Path, plan: &UpdatePlan) -> Result<UpdateReport, String> {
    if !cfg!(target_os = "linux") {
        return Err("the self-update flow is Linux-only".to_string());
    }
    perform_update_with(&UpdateTargets::user_local(), source, plan)
}

/// v0.9.70: is there ANY install of this product on this machine? The three
/// About-button faces read it: nothing installed → `Install`; something →
/// `Installed` (and the button checks GitHub for an update). "Something"
/// is whatever the Install flow can leave behind — the user-local .desktop
/// entry, a product AppImage in `~/Applications` or `~/AppImages` (the
/// running file counts when it lives there — running the installed copy IS
/// being installed), or the `~/.local/bin` PATH wrapper.
pub fn is_installed() -> bool {
    if !cfg!(target_os = "linux") {
        return false;
    }
    is_installed_in(
        desktop_entry_path().as_deref(),
        &[
            HomeFolder::Applications.directory(),
            HomeFolder::AppImages.directory(),
        ],
        path_command_path().as_deref(),
    )
}

/// The pure core of [`is_installed`], parameterised by the paths so the
/// in-file battery can run it against tempdirs.
fn is_installed_in(entry: Option<&Path>, folders: &[PathBuf], command: Option<&Path>) -> bool {
    if entry.is_some_and(|path| path.is_file()) {
        return true;
    }
    if command.is_some_and(|path| path.is_file()) {
        return true;
    }
    folders.iter().any(|folder| {
        std::fs::read_dir(folder)
            .map(|entries| entries.flatten().any(|entry| is_sakura_appimage(&entry.path())))
            .unwrap_or(false)
    })
}

/// v0.9.70: the update plan for a REMOTE version — where the downloaded
/// release lands and which installed copies it replaces. Unlike the startup
/// check, the running file itself is a perfectly good "older copy" here
/// (the update's source is the downloaded file, not this process), so the
/// candidate walk includes it. When nothing on disk is older than the
/// target (an entry-only install whose target moved, a wrapper pointing
/// at a deleted file), the plan defaults to a FRESH install into
/// `~/Applications` — the downloaded update still gets a home, the entry
/// still gets rebuilt, and nothing is trashed.
pub fn remote_update_plan(target_version: &str) -> UpdatePlan {
    let candidates = collect_installed_copies_internal(None);
    plan_from_candidates(candidates, target_version)
        .unwrap_or_else(|| default_remote_plan(target_version, HomeFolder::Applications.directory()))
}

/// v0.9.71: every installed AppImage copy this product knows about — the
/// two home folders, the `.desktop` entry's `Exec=` target and the PATH
/// wrapper's target (a CUSTOM install folder, chosen with the system file
/// picker, rides the entry/wrapper). The Uninstall page's discovery and
/// the remote plan's walk share this ONE list, so whatever the install
/// flow can create, the uninstall page can clean and the update can
/// replace.
pub fn discover_installed_copies() -> Vec<PathBuf> {
    collect_installed_copies_internal(None)
}

/// v0.9.70: the fresh-install fallback plan (parameterised by the install
/// dir so the in-file battery can aim it at a tempdir).
fn default_remote_plan(target_version: &str, install_dir: PathBuf) -> UpdatePlan {
    UpdatePlan {
        old_version: CURRENT_VERSION.to_string(),
        new_version: target_version.to_string(),
        install_dir,
        new_file_name: canonical_file_name(target_version),
        older_copies: Vec::new(),
    }
}

/// One installed-copy candidate discovery pass: the Install flow's two home
/// folders, the .desktop entry's `Exec=` target and the PATH wrapper's
/// target — deduped and without the running file itself.
fn collect_installed_copies(source: &Path) -> Vec<PathBuf> {
    collect_installed_copies_internal(Some(source))
}

/// v0.9.70: the discovery's own core. `exclude` is the startup check's
/// running file (an update FROM the running build never targets it); `None`
/// — the remote plan's walk — keeps every candidate, running file included.
fn collect_installed_copies_internal(exclude: Option<&Path>) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    // 1. The home-folder copies (the cleaner's exact filter).
    for folder in [HomeFolder::Applications, HomeFolder::AppImages] {
        if let Ok(entries) = std::fs::read_dir(folder.directory()) {
            for entry in entries.flatten() {
                let path = entry.path();
                if is_sakura_appimage(&path) {
                    found.push(path);
                }
            }
        }
    }
    // 2. The user-local .desktop entry's launch target — an install that
    //    ticked only the entry checkbox points wherever the AppImage ran.
    if let Some(target) = entry_exec_target() {
        if is_sakura_appimage(&target) {
            found.push(target);
        }
    }
    // 3. The PATH wrapper's quoted target.
    if let Some(target) = path_command_target() {
        if is_sakura_appimage(&target) {
            found.push(target);
        }
    }

    // Dedupe by canonical path and drop the excluded file (if any).
    dedupe_excluding(found, exclude)
}

/// v0.9.70: canonical dedupe with an optional exclusion — the pure core of
/// the discovery's last step. The startup walk excludes the RUNNING file
/// (an update FROM the running build never targets it); the remote walk
/// passes `None` and keeps everything.
fn dedupe_excluding(found: Vec<PathBuf>, exclude: Option<&Path>) -> Vec<PathBuf> {
    let exclude_canonical =
        exclude.map(|path| path.canonicalize().unwrap_or_else(|_| path.to_path_buf()));
    let mut unique: Vec<PathBuf> = Vec::new();
    for path in found {
        let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
        if Some(&canonical) == exclude_canonical.as_ref() || unique.contains(&canonical) {
            continue;
        }
        unique.push(canonical);
    }
    unique
}

/// The cleaner's home-copy filter: an AppImage file whose stem carries
/// THIS product's own AppID (§23.10), case-insensitively — `netscope`.
/// v0.9.108: `pub(crate)` — the cleaner's own backup gate rides the SAME
/// filter, so "backup this version" cuts exactly the product's own
/// AppImage files and never a loose TUI/GUI binary.
/// v1.1.1: the AppID alone, never the family word — the sibling app's
/// report («به جای اینکه کپی خود اپ رو پاک کنه کپی اپ netscope رو پاک
/// میکنه که احمقانه اس», filed against the Starter, and this filter is its
/// mirror here): the filter used to accept a stem naming ANY Sakura
/// product (`sakura`), so this app's Uninstall page could offer a
/// SIBLING product's AppImage (`SakuraStarter-…AppImage`) as its own
/// "delete copy" item, and an update's trash sweep could take a
/// sibling's copy down with it — exactly what could delete the Starter's
/// installed copy from a NetScope update. The family word names the
/// family, never this product; ownership is the AppID or it is nothing.
pub(crate) fn is_sakura_appimage(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("appimage"))
        && path.file_stem().is_some_and(|stem| {
            let name = stem.to_string_lossy().to_lowercase();
            name.contains(crate::APP_ID)
        })
}

/// The `Exec=` target of the user-local `sakura-netscope.desktop` entry.
/// Our own entries write the bare path (no field codes), so the whole value
/// is the executable; a first-token fallback covers values with arguments.
fn entry_exec_target() -> Option<PathBuf> {
    let entry = desktop_entry_path()?;
    let contents = std::fs::read_to_string(entry).ok()?;
    let exec_line = contents
        .lines()
        .find(|line| line.trim().starts_with("Exec="))?;
    let raw = exec_line.trim().strip_prefix("Exec=")?.trim();
    let path = PathBuf::from(raw.replace("\\;", ";"));
    if path.is_file() {
        return Some(path);
    }
    let first = PathBuf::from(raw.split_whitespace().next()?);
    first.is_file().then_some(first)
}

/// The quoted target inside the `~/.local/bin/sakura-netscope` wrapper
/// (`exec "<target>" --tui "$@"`).
fn path_command_target() -> Option<PathBuf> {
    let command = path_command_path()?;
    let contents = std::fs::read_to_string(command).ok()?;
    let exec_line = contents
        .lines()
        .find(|line| line.starts_with("exec \""))?;
    let rest = exec_line.strip_prefix("exec \"")?;
    let target = rest.split('"').next()?;
    let path = PathBuf::from(target);
    path.is_file().then_some(path)
}

/// Pure core of the startup check: from a set of candidate files, build the
/// plan when at least one is a strictly OLDER version of this product.
/// Files whose name carries no version are skipped (there is no honest way
/// to call them older), and so are same-or-newer copies.
fn plan_from_candidates(candidates: Vec<PathBuf>, current: &str) -> Option<UpdatePlan> {
    // (sort key, version, path) for every candidate with an older version.
    let mut older: Vec<(Vec<u64>, String, PathBuf)> = candidates
        .into_iter()
        .filter_map(|path| {
            let stem = path.file_stem()?.to_string_lossy().to_string();
            let version = parse_version_from_stem(&stem)?;
            is_older_than(&version, current).then_some((version_key(&version), version, path))
        })
        .collect();
    if older.is_empty() {
        return None;
    }
    // Newest first; equal versions fall back to the path for determinism.
    older.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.2.cmp(&b.2)));
    let mut candidates = older.into_iter();
    let Some((_, old_version, newest_path)) = candidates.next() else {
        return None;
    };
    let older_copies: Vec<PathBuf> = Some(newest_path.clone())
        .into_iter()
        .chain(candidates.map(|(_, _, path)| path))
        .collect();
    let install_dir = newest_path
        .parent()
        .map(|parent| parent.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    Some(UpdatePlan {
        old_version,
        new_version: current.to_string(),
        install_dir,
        new_file_name: canonical_file_name(current),
        older_copies,
    })
}

/// Parse a product version out of a file name stem: the FIRST run of
/// `digits.digits(.digits)` (`SakuraNetScope-0.9.61-x86_64` → `0.9.61`,
/// `v0.10.2` → `0.10.2`). Plain digit runs without a dot (`x86_64`,
/// `v0961`) never match, so architecture and date-style names stay
/// unversioned.
pub fn parse_version_from_stem(stem: &str) -> Option<String> {
    let bytes = stem.as_bytes();
    let is_digit = |byte: u8| byte.is_ascii_digit();
    let mut start = 0;
    while start < bytes.len() {
        if !is_digit(bytes[start]) {
            start += 1;
            continue;
        }
        // Consume the leading digit run.
        let mut end = start;
        while end < bytes.len() && is_digit(bytes[end]) {
            end += 1;
        }
        // Consume up to two `.digits` groups after it.
        let mut cursor = end;
        let mut matched = end;
        for _ in 0..2 {
            if cursor + 1 < bytes.len() && bytes[cursor] == b'.' && is_digit(bytes[cursor + 1]) {
                cursor += 1;
                while cursor < bytes.len() && is_digit(bytes[cursor]) {
                    cursor += 1;
                }
                matched = cursor;
            } else {
                break;
            }
        }
        if matched > end {
            // start/matched sit on ASCII characters, so they are char
            // boundaries and the slice is safe.
            return Some(stem[start..matched].to_string());
        }
        start = end;
    }
    None
}

/// Numeric comparison key for a parsed version (`0.9.61` → [0, 9, 61]).
/// v1.1.0: `pub(crate)` — the release check's shared-repository walk
/// (§23.12) compares every candidate of ours with the same key, so the
/// NEWEST of ours decides rather than the list order.
pub(crate) fn version_key(version: &str) -> Vec<u64> {
    version
        .split('.')
        .map(|part| part.parse::<u64>().unwrap_or(0))
        .collect()
}

/// Numeric, not lexicographic: `0.9.9` is older than `0.9.10`, and `0.10.0`
/// is NEWER than `0.9.62`.
pub fn is_older_than(candidate: &str, reference: &str) -> bool {
    version_key(candidate) < version_key(reference)
}

/// The canonical AppImage file name for one version — the build script's
/// artifact name (`SakuraNetScope-0.9.63-x86_64.AppImage`), so a file the
/// update leaves behind can be dated again by its name alone.
fn canonical_file_name(version: &str) -> String {
    format!(
        "SakuraNetScope-{}-{}.AppImage",
        version,
        std::env::consts::ARCH
    )
}

/// v0.9.63: the desktop integration one update run touches — the entry it
/// rebuilds, the icon the entry references, the SHORTCUTS it rebuilds when
/// they exist (v0.9.65: every discovered one, see
/// `discover_desktop_shortcuts`), the PATH wrapper it refreshes when it
/// exists, the trash root older copies go to, and whether the trash move
/// may use `gio` (the real flow) or must run the spec fallback only (the
/// in-file battery, against tempdirs).
struct UpdateTargets {
    entry: PathBuf,
    icon: PathBuf,
    shortcuts: Vec<PathBuf>,
    command: Option<PathBuf>,
    trash_root: PathBuf,
    allow_gio: bool,
}

impl UpdateTargets {
    fn user_local() -> Self {
        Self {
            entry: desktop_entry_path().unwrap_or_else(|| PathBuf::from(".")),
            icon: desktop_icon_path().unwrap_or_else(|| PathBuf::from(".")),
            shortcuts: discover_desktop_shortcuts(),
            command: path_command_path(),
            trash_root: dirs::home_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".local")
                .join("share")
                .join("Trash"),
            allow_gio: true,
        }
    }
}

/// v0.9.65: every desktop shortcut the Install flow can have left behind —
/// the XDG desktop folder's own `.desktop` launchers plus `~/Desktop`'s,
/// deduped. A shortcut is OURS when its file name names the product OR its
/// `Exec=` line names the product (even when the target file is long gone —
/// exactly the dead shortcut a previous run left pointing at the trashed
/// old copy). A foreign `.desktop` on the same desktop is never touched.
fn discover_desktop_shortcuts() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(shortcut) = desktop_shortcut_path() {
        if let Some(parent) = shortcut.parent() {
            roots.push(parent.to_path_buf());
        }
    }
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join("Desktop"));
    }
    discover_desktop_shortcuts_in(&roots)
}

/// The discovery's pure core: every OURS `.desktop` file directly inside
/// the given folders, canonicalized and deduped. Parameterised by the roots
/// so the in-file battery can run it against tempdirs.
fn discover_desktop_shortcuts_in(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let is_desktop = path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("desktop"));
            if !is_desktop || !shortcut_is_ours(&path) {
                continue;
            }
            let canonical = path.canonicalize().unwrap_or_else(|_| path.clone());
            if !found.contains(&canonical) {
                found.push(canonical);
            }
        }
    }
    found
}

/// Is this `.desktop` launcher the product's own? The file name decides
/// first (`sakura-netscope.desktop`, a renamed `launcher.desktop`, …); a
/// renamed-away file still names the product inside its `Exec=` line —
/// and that match works even when the target path no longer resolves,
/// which is exactly the dead-shortcut case the report describes.
/// v1.1.1: the AppID alone, never the family word — a sibling product's
/// launcher (`sakura-starter.desktop`, its Exec pointing at a
/// `SakuraStarter-…AppImage`) used to pass the family-word test, and a
/// run of THIS app would have deleted it and rebuilt it as ours. The
/// stem must carry the AppID, and the contents rescue must name the
/// product's own file or slug — a sibling's name never does.
fn shortcut_is_ours(path: &Path) -> bool {
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if stem.contains(crate::APP_ID) {
        return true;
    }
    let Ok(contents) = std::fs::read_to_string(path) else {
        return false;
    };
    let lower = contents.to_lowercase();
    lower.contains("sakuranetscope") || lower.contains("sakura-netscope")
}

fn perform_update_with(
    targets: &UpdateTargets,
    source: &Path,
    plan: &UpdatePlan,
) -> Result<UpdateReport, String> {
    if !cfg!(target_os = "linux") {
        return Err("the self-update flow is Linux-only".to_string());
    }
    let destination = plan.destination();
    let mut report = UpdateReport {
        new_path: destination.clone(),
        ..UpdateReport::default()
    };

    // 1. The new build lands EXACTLY where the old one was installed, under
    //    its canonical versioned name. When the running AppImage already
    //    sits at the destination (the user runs it from the install folder)
    //    the copy is skipped — the file is already the right bytes in the
    //    right place. An existing same-name file is overwritten: the
    //    running build is the authority.
    if !same_file(&source, &destination) {
        if let Some(parent) = destination.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::copy(&source, &destination)
            .map_err(|error| format!("copying the new build failed: {error}"))?;
        mark_executable(&destination);
        report.copied = true;
    }

    // 2. Every strictly older copy goes to the trash — never the source and
    //    never the destination.
    for old in &plan.older_copies {
        if same_file(old, &destination) || same_file(old, &source) || !old.exists() {
            continue;
        }
        if trash_into(&targets.trash_root, old, targets.allow_gio) {
            report.trashed.push(old.clone());
        } else {
            report.trash_failed.push(old.clone());
        }
    }

    // 3. The .desktop entry is rebuilt FROM SCRATCH for the new file (the
    //    icon file is refreshed from the same embedded artwork first, and
    //    the entry references it by absolute path).
    report.entry_refreshed = desktop_entry::write_entry_files_at(
        &targets.entry,
        &targets.icon,
        // v0.9.67: the Exec line for the new AppImage FILE — the bare path
        // (its own AppRun performs the bundled-loader dance).
        &destination.display().to_string(),
    )
    .is_some();

    // 4. v0.9.65: EVERY discovered desktop shortcut is REMOVED and rebuilt
    //    from scratch for the new file — never the one path a guess could
    //    name, and never a stale launcher left behind (a field report: "the
    //    desktop shortcut in the Desktop folder stops working after the
    //    update — it should detect that one too, delete it and build it
    //    again for the new version"). The rebuild is the fresh entry
    //    itself (Exec → the new destination, the refreshed icon), 0o755,
    //    plus the best-effort trust bit for the desktops that gate
    //    launchers behind one. A shortcut the run could not rebuild simply
    //    stays — the done note reports what actually happened.
    for shortcut in &targets.shortcuts {
        if shortcut == &targets.entry {
            continue;
        }
        let _ = std::fs::remove_file(shortcut);
        let icon = targets.icon.is_file().then_some(targets.icon.as_path());
        // v0.9.67: `desktop_entry_contents` takes the full Exec command
        // line; the update destination is an AppImage FILE, whose own
        // AppRun performs the bundled-loader dance — the bare path is the
        // correct line for it.
        if std::fs::write(
            shortcut,
            desktop_entry::desktop_entry_contents(&destination.display().to_string(), icon),
        )
        .is_ok()
        {
            mark_executable(shortcut);
            desktop_entry::mark_desktop_trusted(shortcut);
            report.shortcut_refreshed = true;
        }
    }

    // 5. The PATH wrapper follows — same rule: refresh, never create.
    if let Some(command) = targets.command.as_ref().filter(|path| path.exists()) {
        let contents = path_command_contents(&destination);
        if std::fs::write(command, contents).is_ok() {
            mark_executable(command);
            report.path_command_refreshed = true;
        }
    }

    Ok(report)
}

/// v0.9.63: move one file to the user's freedesktop trash
/// (`~/.local/share/Trash`). Prefers `gio trash` (the canonical tool that
/// also notifies the file managers), falls back to the trash spec's own
/// `files/` + `info/<name>.trashinfo` pair. Best-effort: `false` means the
/// file stayed where it was.
pub fn trash_file(path: &Path) -> bool {
    let Some(home) = dirs::home_dir() else {
        return false;
    };
    trash_into(&home.join(".local").join("share").join("Trash"), path, true)
}

/// v0.9.74: the LOCAL update's post-copy step — the running original goes
/// to the trash once the new build has landed somewhere else. Pure enough
/// for the in-file battery: the mover is a parameter, so the tests record
/// calls instead of touching any real trash. The guards:
///   • `report.copied` — running the file straight from the install folder
///     (source == destination) cleaned nothing and needs no cleanup;
///   • a source the walk ALREADY trashed (or failed to trash) as an older
///     copy is never moved twice;
///   • a failed move is silent: the file simply stays, and the note only
///     reports the success it earned.
fn trash_source_after_update(
    report: &mut UpdateReport,
    source: &Path,
    mover: impl Fn(&Path) -> bool,
) {
    if !report.copied || !source.is_file() {
        return;
    }
    if same_file(source, &report.new_path) {
        return;
    }
    let already_handled = report
        .trashed
        .iter()
        .chain(report.trash_failed.iter())
        .any(|path| same_file(path, source));
    if already_handled {
        return;
    }
    if mover(source) {
        report.source_trashed = true;
    }
}

/// The trash move itself, parameterised by the trash root. `use_gio` lets
/// the in-file battery run the spec fallback only, against tempdirs — the
/// real flow always allows the tool first.
fn trash_into(trash_root: &Path, path: &Path, use_gio: bool) -> bool {
    // gio first — the desktop's own trash implementation.
    if use_gio && crate::platform::command_exists("gio") {
        use std::process::{Command, Stdio};
        let status = Command::new("gio")
            .arg("trash")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if let Ok(status) = status {
            if status.success() {
                return true;
            }
        }
    }
    // Manual spec move: a unique name under files/, then the .trashinfo.
    let files = trash_root.join("files");
    let info = trash_root.join("info");
    if std::fs::create_dir_all(&files).is_err() || std::fs::create_dir_all(&info).is_err() {
        return false;
    }
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".to_string());
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".to_string());
    let extension = path
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();
    let mut candidate = files.join(&file_name);
    // gio's own naming: the first duplicate is `<stem>.2<ext>`.
    let mut counter = 1usize;
    while candidate.exists() {
        counter += 1;
        if counter > 999 {
            return false;
        }
        candidate = files.join(format!("{stem}.{counter}{extension}"));
    }
    // Resolve BEFORE the move — afterwards the path is gone.
    let original = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let deletion_date = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    let moved = std::fs::rename(path, &candidate).or_else(|_| {
        // Cross-device trash: copy then delete.
        std::fs::copy(path, &candidate).map(|_| ()).and_then(|_| {
            std::fs::remove_file(path)
        })
    });
    if moved.is_err() {
        return false;
    }
    let info_name = format!(
        "{}.trashinfo",
        candidate.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default()
    );
    let _ = std::fs::write(info.join(info_name), trash_info_contents(&original, &deletion_date));
    true
}

/// The `.trashinfo` sidecar per the freedesktop trash spec: the original
/// absolute path and the local deletion date.
fn trash_info_contents(original: &Path, deletion_date: &str) -> String {
    format!(
        "[Trash Info]\nPath={}\nDeletionDate={}\n",
        original.display(),
        deletion_date
    )
}

/// Path equality through symlinks — two spellings of one file.
fn same_file(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    match (left.canonicalize(), right.canonicalize()) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

/// Make a file executable by the user (AppImage copy, wrapper, shortcut).
fn mark_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755));
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::desktop_entry::desktop_entry_contents;

    #[test]
    fn version_parsing_reads_the_first_dotted_run() {
        assert_eq!(
            parse_version_from_stem("SakuraNetScope-0.9.61-x86_64"),
            Some("0.9.61".to_string())
        );
        assert_eq!(
            parse_version_from_stem("sakuranetscope-0.9.5"),
            Some("0.9.5".to_string())
        );
        assert_eq!(
            parse_version_from_stem("Sakura NetScope v0.10.2"),
            Some("0.10.2".to_string())
        );
        // No dotted run → no version (x86_64 and v0961 never match).
        assert_eq!(parse_version_from_stem("SakuraNetScope"), None);
        assert_eq!(parse_version_from_stem("sakura-v0961-x86_64"), None);
        assert_eq!(parse_version_from_stem("appimage-1.2.3"), Some("1.2.3".to_string()));
    }

    #[test]
    fn versions_compare_numerically_not_lexicographically() {
        assert!(is_older_than("0.9.61", "0.9.62"));
        assert!(!is_older_than("0.9.62", "0.9.62"));
        assert!(is_older_than("0.9.9", "0.9.10"));
        assert!(is_older_than("0.9", "0.9.1"));
        assert!(!is_older_than("0.10.0", "0.9.62"));
        assert!(!is_older_than("0.9.63", "0.9.62"));
    }

    #[test]
    fn the_canonical_name_carries_the_version_for_the_next_update() {
        let name = canonical_file_name("0.9.63");
        assert!(name.starts_with("SakuraNetScope-0.9.63-"));
        assert!(name.ends_with(".AppImage"));
        // And it parses straight back out.
        let stem = name.trim_end_matches(".AppImage");
        assert_eq!(parse_version_from_stem(stem).as_deref(), Some("0.9.63"));
    }

    #[test]
    fn a_plan_targets_the_newest_older_copy_and_sweeps_every_older_one() {
        let dir = tempfile::tempdir().unwrap();
        let newest = dir.path().join("SakuraNetScope-0.9.61-x86_64.AppImage");
        let stale = dir.path().join("SakuraNetScope-0.9.55-x86_64.AppImage");
        let same = dir.path().join("SakuraNetScope-0.9.63-x86_64.AppImage");
        let mystery = dir.path().join("SakuraNetScope.AppImage");
        let plan =
            plan_from_candidates(vec![stale.clone(), same, mystery, newest.clone()], "0.9.63")
                .expect("two older copies must offer a plan");
        assert_eq!(plan.old_version, "0.9.61");
        assert_eq!(plan.new_version, "0.9.63");
        assert_eq!(plan.install_dir, dir.path());
        // Newest first, and the SAME-version and unversioned copies stay out.
        assert_eq!(plan.older_copies, vec![newest, stale]);
        assert_eq!(plan.destination(), dir.path().join(canonical_file_name("0.9.63")));
    }

    #[test]
    fn no_older_copy_means_no_plan() {
        let dir = tempfile::tempdir().unwrap();
        let same = dir.path().join("SakuraNetScope-0.9.63-x86_64.AppImage");
        let mystery = dir.path().join("SakuraNetScope.AppImage");
        assert!(plan_from_candidates(vec![same, mystery], "0.9.63").is_none());
        assert!(plan_from_candidates(Vec::new(), "0.9.63").is_none());
    }

    #[test]
    fn trash_moves_the_file_and_writes_the_freedesktop_info() {
        let home = tempfile::tempdir().unwrap();
        let trash_root = home.path().join("Trash");
        let file = home.path().join("old.appimage");
        std::fs::write(&file, b"old build").unwrap();
        assert!(trash_into(&trash_root, &file, false));
        assert!(!file.exists());
        let stored = trash_root.join("files").join("old.appimage");
        assert!(stored.is_file());
        let info = std::fs::read_to_string(trash_root.join("info").join("old.appimage.trashinfo"))
            .unwrap();
        assert!(info.starts_with("[Trash Info]"));
        assert!(info.contains(&format!("Path={}", file.display())));
        assert!(info.contains("DeletionDate="));
    }

    #[test]
    fn trashing_the_same_name_twice_does_not_collide() {
        let home = tempfile::tempdir().unwrap();
        let trash_root = home.path().join("Trash");
        let first = home.path().join("a").join("old.appimage");
        let second = home.path().join("b").join("old.appimage");
        for path in [&first, &second] {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"build").unwrap();
        }
        assert!(trash_into(&trash_root, &first, false));
        assert!(trash_into(&trash_root, &second, false));
        assert!(trash_root.join("files").join("old.appimage").is_file());
        assert!(trash_root.join("files").join("old.2.appimage").is_file());
        assert!(trash_root.join("info").join("old.2.appimage.trashinfo").is_file());
    }

    #[test]
    fn the_update_replaces_the_old_install_and_rebuilds_every_integration() {
        let world = tempfile::tempdir().unwrap();

        // The portable NEW AppImage the user downloaded and ran.
        let source = world.path().join("SakuraNetScope-0.9.63-x86_64.AppImage");
        std::fs::write(&source, b"new build").unwrap();

        // The installed OLD copies (an Install-flow copy plus a stale one).
        let install_dir = world.path().join("Applications");
        std::fs::create_dir_all(&install_dir).unwrap();
        let old = install_dir.join("SakuraNetScope-0.9.61-x86_64.AppImage");
        let stale = install_dir.join("SakuraNetScope-0.9.55-x86_64.AppImage");
        std::fs::write(&old, b"old build").unwrap();
        std::fs::write(&stale, b"stale build").unwrap();

        // The integration the Install flow left behind: entry + icon +
        // shortcut + PATH wrapper, all pointing at the OLD file.
        let entry = world.path().join("entry").join("sakura-netscope.desktop");
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
        std::fs::write(&entry, desktop_entry_contents(&old.display().to_string(), None)).unwrap();
        let icon = world.path().join("entry").join("icon.png");
        std::fs::write(&icon, b"old icon").unwrap();
        let shortcut = world.path().join("Desktop").join("sakura-netscope.desktop");
        std::fs::create_dir_all(shortcut.parent().unwrap()).unwrap();
        std::fs::copy(&entry, &shortcut).unwrap();
        let command = world.path().join("bin").join("sakura-netscope");
        std::fs::create_dir_all(command.parent().unwrap()).unwrap();
        std::fs::write(&command, path_command_contents(&old)).unwrap();

        // The update runs against this world, not the user's real desktop.
        // v0.9.65: the shortcuts field is the DISCOVERY's own list — built
        // here with the real core (`discover_desktop_shortcuts_in`) against
        // the world's Desktop folder, exactly as the real flow builds it.
        let targets = UpdateTargets {
            entry: entry.clone(),
            icon: icon.clone(),
            shortcuts: discover_desktop_shortcuts_in(&[world
                .path()
                .join("Desktop")]),
            command: Some(command.clone()),
            trash_root: world.path().join("Trash"),
            allow_gio: false,
        };
        let plan = plan_from_candidates(vec![old.clone(), stale.clone()], "0.9.63").unwrap();
        let report = perform_update_with(&targets, &source, &plan).expect("the update must run");

        // The new build is in place, executable, with the new bytes.
        let destination = install_dir.join(canonical_file_name("0.9.63"));
        assert_eq!(report.new_path, destination);
        assert!(report.copied);
        assert!(destination.is_file());
        assert_eq!(std::fs::read(&destination).unwrap(), b"new build");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&destination).unwrap().permissions().mode();
            assert_eq!(mode & 0o111, 0o111, "the new AppImage must be executable");
        }

        // The older copies are gone from the install folder and sit in the trash.
        assert!(!old.exists());
        assert!(!stale.exists());
        assert!(targets.trash_root.join("files").join(old.file_name().unwrap()).is_file());
        assert!(targets.trash_root.join("files").join(stale.file_name().unwrap()).is_file());
        assert_eq!(report.trashed.len(), 2);
        assert!(report.trash_failed.is_empty());

        // The entry was rebuilt FROM SCRATCH for the new file.
        let entry_text = std::fs::read_to_string(&entry).unwrap();
        assert!(entry_text.contains(&format!("Exec={}", destination.display())));
        assert!(entry_text.contains(&format!("Icon={}", icon.display())));
        assert!(!entry_text.contains("0.9.61"));
        assert!(report.entry_refreshed);

        // The shortcut and the PATH wrapper follow the new file.
        let shortcut_text = std::fs::read_to_string(&shortcut).unwrap();
        assert_eq!(shortcut_text, entry_text);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&shortcut).unwrap().permissions().mode();
            assert_eq!(mode & 0o111, 0o111, "the rebuilt shortcut must be executable");
        }
        let command_text = std::fs::read_to_string(&command).unwrap();
        assert!(command_text.contains(&format!("\"{}\"", destination.display())));
        assert!(report.shortcut_refreshed);
        assert!(report.path_command_refreshed);
    }

    /// v0.9.65 — the field report's own scenario: a desktop shortcut that a
    /// previous run left pointing at the OLD (now trashed) copy is
    /// DISCOVERED (even renamed, even with its target long gone), REMOVED
    /// and REBUILT fresh for the new file — while a foreign `.desktop` on
    /// the very same desktop is never touched.
    #[test]
    fn a_stale_desktop_shortcut_is_discovered_deleted_and_rebuilt() {
        let world = tempfile::tempdir().unwrap();
        let source = world.path().join("SakuraNetScope-0.9.65-x86_64.AppImage");
        std::fs::write(&source, b"new build").unwrap();
        let install_dir = world.path().join("Applications");
        std::fs::create_dir_all(&install_dir).unwrap();
        let old = install_dir.join("SakuraNetScope-0.9.61-x86_64.AppImage");
        std::fs::write(&old, b"old build").unwrap();

        // The desktop folder: our canonical shortcut (still pointing at the
        // OLD file), a RENAMED one whose target no longer even exists, and a
        // foreign launcher that must survive untouched.
        let desktop = world.path().join("Desktop");
        std::fs::create_dir_all(&desktop).unwrap();
        let ours = desktop.join("sakura-netscope.desktop");
        std::fs::write(&ours, desktop_entry_contents(&old.display().to_string(), None)).unwrap();
        let renamed = desktop.join("net monitor.desktop");
        std::fs::write(
            &renamed,
            format!(
                "[Desktop Entry]\nType=Application\nName=Net Monitor\nExec={}/gone/SakuraNetScope-0.9.55-x86_64.AppImage\n",
                world.path().display()
            ),
        )
        .unwrap();
        let foreign = desktop.join("other-app.desktop");
        std::fs::write(
            &foreign,
            "[Desktop Entry]\nType=Application\nName=Other\nExec=/usr/bin/other\n",
        )
        .unwrap();

        // The discovery: BOTH ours (by name) and the renamed stale one (its
        // Exec names the product, dead target and all) — never the foreign.
        let discovered = discover_desktop_shortcuts_in(&[desktop.clone()]);
        assert_eq!(discovered.len(), 2, "both launchers: {discovered:?}");
        assert!(discovered.contains(&ours.canonicalize().unwrap()));
        assert!(discovered.contains(&renamed.canonicalize().unwrap()));
        assert!(!discovered.contains(&foreign));

        // The update rebuilds every discovered shortcut from scratch.
        let entry = world.path().join("entry").join("sakura-netscope.desktop");
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
        let icon = world.path().join("entry").join("icon.png");
        std::fs::write(&icon, b"icon").unwrap();
        let targets = UpdateTargets {
            entry,
            icon,
            shortcuts: discovered,
            command: None,
            trash_root: world.path().join("Trash"),
            allow_gio: false,
        };
        let plan = plan_from_candidates(vec![old.clone()], "0.9.65").unwrap();
        let report = perform_update_with(&targets, &source, &plan).unwrap();

        let destination = install_dir.join(canonical_file_name("0.9.65"));
        // Both launchers were deleted and rebuilt — the fresh content, the
        // new Exec target, the executable bit.
        for launcher in [&ours, &renamed] {
            let text = std::fs::read_to_string(launcher).unwrap();
            assert!(
                text.contains(&format!("Exec={}", destination.display())),
                "the rebuilt launcher {launcher:?} still points elsewhere"
            );
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = std::fs::metadata(launcher).unwrap().permissions().mode();
                assert_eq!(mode & 0o111, 0o111, "{launcher:?} must be executable");
            }
        }
        assert!(report.shortcut_refreshed);
        // The foreign launcher survived untouched.
        let foreign_text = std::fs::read_to_string(&foreign).unwrap();
        assert!(foreign_text.contains("/usr/bin/other"));
    }

    #[test]
    fn the_update_never_invents_a_shortcut_or_command() {
        let world = tempfile::tempdir().unwrap();
        let source = world.path().join("SakuraNetScope-0.9.63-x86_64.AppImage");
        std::fs::write(&source, b"new build").unwrap();
        let install_dir = world.path().join("Applications");
        std::fs::create_dir_all(&install_dir).unwrap();
        let old = install_dir.join("SakuraNetScope-0.9.61-x86_64.AppImage");
        std::fs::write(&old, b"old build").unwrap();

        // Neither a shortcut nor a PATH command exists.
        let targets = UpdateTargets {
            entry: world.path().join("entry").join("sakura-netscope.desktop"),
            icon: world.path().join("entry").join("icon.png"),
            shortcuts: Vec::new(),
            command: None,
            trash_root: world.path().join("Trash"),
            allow_gio: false,
        };
        let plan = plan_from_candidates(vec![old.clone()], "0.9.63").unwrap();
        let report = perform_update_with(&targets, &source, &plan).unwrap();
        assert!(!report.shortcut_refreshed);
        assert!(!report.path_command_refreshed);
        assert!(!old.exists(), "the older copy still goes to the trash");
    }

    /// v0.9.70 — the remote walk keeps the very file the startup walk drops:
    /// an update WHOSE SOURCE IS THE DOWNLOAD can replace the copy this
    /// process is running from.
    #[test]
    fn the_remote_walk_keeps_the_running_file_the_startup_walk_drops() {
        let world = tempfile::tempdir().unwrap();
        let running = world.path().join("SakuraNetScope-0.9.68-x86_64.AppImage");
        let other = world.path().join("SakuraNetScope-0.9.67-x86_64.AppImage");
        std::fs::write(&running, b"run").unwrap();
        std::fs::write(&other, b"old").unwrap();
        // The startup walk excludes the running file…
        let startup = dedupe_excluding(vec![running.clone(), other.clone()], Some(&running));
        assert_eq!(startup, vec![other.clone()]);
        // …the remote walk (exclude = None) keeps it, and still dedupes.
        let remote = dedupe_excluding(
            vec![running.clone(), other.clone(), other.clone()],
            None,
        );
        assert_eq!(remote, vec![running, other]);
    }

    /// v0.9.70 — `is_installed`: every integration the Install flow can
    /// leave behind counts on its own; a foreign AppImage never does.
    #[test]
    fn is_installed_reads_entry_wrapper_and_home_copies() {
        let world = tempfile::tempdir().unwrap();
        let entry = world.path().join("entry.desktop");
        let command = world.path().join("bin").join("sakura-netscope");
        let apps = world.path().join("Applications");
        std::fs::create_dir_all(&apps).unwrap();
        let copy = apps.join("SakuraNetScope-0.9.68-x86_64.AppImage");

        // Nothing exists yet.
        assert!(!is_installed_in(None, &[apps.clone()], None));
        // An entry alone counts.
        std::fs::write(&entry, b"e").unwrap();
        assert!(is_installed_in(Some(&entry), &[apps.clone()], None));
        std::fs::remove_file(&entry).unwrap();
        // A wrapper alone counts.
        assert!(!is_installed_in(None, &[apps.clone()], Some(&command)));
        std::fs::create_dir_all(command.parent().unwrap()).unwrap();
        std::fs::write(&command, b"c").unwrap();
        assert!(is_installed_in(None, &[apps.clone()], Some(&command)));
        std::fs::remove_file(&command).unwrap();
        // A home copy alone counts.
        assert!(!is_installed_in(None, &[apps.clone()], None));
        std::fs::write(&copy, b"a").unwrap();
        assert!(is_installed_in(None, &[apps.clone()], None));
        // A foreign AppImage in the same folder does NOT.
        std::fs::remove_file(&copy).unwrap();
        std::fs::write(apps.join("other.AppImage"), b"x").unwrap();
        assert!(!is_installed_in(None, &[apps], None));
    }

    /// v1.1.1 — the ownership regression (the sibling app's report: «اون
    /// گذینه به جای اینکه کپی خود اپ رو پاک کنه کپی اپ netscope رو پاک
    /// میکنه که احمقانه اس»; this filter is that bug's mirror): a SIBLING
    /// Sakura product's AppImage is never ours. The Uninstall page's
    /// "delete copy" item, the install footprint and the update's trash
    /// sweep all ride this filter — before v1.1.1 a NetScope update could
    /// take the STARTER's installed copy down with it.
    #[test]
    fn a_sibling_products_appimage_is_never_ours() {
        let world = tempfile::tempdir().unwrap();
        let apps = world.path().join("Applications");
        std::fs::create_dir_all(&apps).unwrap();
        // The sibling's file, as its own app installs it.
        let sibling = apps.join("SakuraStarter-0.3.2-x86_64.AppImage");
        std::fs::write(&sibling, b"sibling build").unwrap();
        // A file named by the family word alone.
        let family_named = apps.join("Sakura-1.0.0-x86_64.AppImage");
        std::fs::write(&family_named, b"mystery").unwrap();
        // Our own copy, the delivered native naming included.
        let own = apps.join("SakuraNetScope-1.1.1-x86_64-native.AppImage");
        std::fs::write(&own, b"own build").unwrap();

        assert!(is_sakura_appimage(&own));
        assert!(
            !is_sakura_appimage(&sibling),
            "a sibling product's AppImage is never ours"
        );
        assert!(
            !is_sakura_appimage(&family_named),
            "the family word alone never owns a file"
        );
        // The install footprint walk rides the same filter: with our copy
        // gone, the sibling's presence alone never says "installed".
        std::fs::remove_file(&own).unwrap();
        assert!(!is_installed_in(None, &[apps.clone()], None));
        std::fs::write(&own, b"own build").unwrap();
        assert!(is_installed_in(None, &[apps], None));
    }

    /// v1.1.1 — the shortcut ownership regression: a sibling product's
    /// desktop launcher is never claimed (never deleted-and-rebuilt by an
    /// update of ours); ours — renamed, or dead and pointing at a trashed
    /// file — still is.
    #[test]
    fn a_sibling_products_shortcut_is_never_ours() {
        let world = tempfile::tempdir().unwrap();
        let desk = world.path().join("Desktop");
        std::fs::create_dir_all(&desk).unwrap();
        // The sibling's launcher: its name and its Exec both name the
        // sibling — the old family-word test claimed exactly this file.
        let sibling = desk.join("sakura-starter.desktop");
        std::fs::write(
            &sibling,
            "[Desktop Entry]\nExec=/home/cherry/Applications/SakuraStarter-0.3.2-x86_64.AppImage\n",
        )
        .unwrap();
        // Ours under the product name.
        let named = desk.join("sakura-netscope.desktop");
        std::fs::write(
            &named,
            "[Desktop Entry]\nExec=/home/cherry/Applications/SakuraNetScope-1.1.1-x86_64-native.AppImage\n",
        )
        .unwrap();
        // Ours renamed away — the Exec line still names the product (the
        // dead-shortcut rescue: the target need not even exist).
        let renamed = desk.join("launcher.desktop");
        std::fs::write(
            &renamed,
            "[Desktop Entry]\nExec=/home/cherry/Applications/SakuraNetScope-1.1.1-x86_64-native.AppImage\n",
        )
        .unwrap();

        assert!(!shortcut_is_ours(&sibling));
        assert!(shortcut_is_ours(&named));
        assert!(shortcut_is_ours(&renamed));
        // The walk agrees: only our two launchers are discovered, the
        // sibling's never rides an update of ours.
        let found = discover_desktop_shortcuts_in(&[desk]);
        assert_eq!(found.len(), 2, "the sibling's launcher is never discovered");
        assert!(found.contains(&named.canonicalize().unwrap()));
        assert!(found.contains(&renamed.canonicalize().unwrap()));
    }

    /// v0.9.70 — when nothing on disk is older than the target version, the
    /// remote plan defaults to a FRESH install into ~/Applications: the
    /// downloaded update still gets a home and nothing is trashed.
    #[test]
    fn the_remote_plan_defaults_to_a_fresh_install_when_nothing_is_older() {
        let world = tempfile::tempdir().unwrap();
        let plan = default_remote_plan("0.9.70", world.path().to_path_buf());
        assert_eq!(plan.old_version, CURRENT_VERSION);
        assert_eq!(plan.new_version, "0.9.70");
        assert_eq!(plan.install_dir, world.path());
        assert!(plan.older_copies.is_empty());
        assert_eq!(
            plan.destination(),
            world.path().join(canonical_file_name("0.9.70"))
        );
    }

    /// v0.9.70 — `perform_update_from`: the source is the DOWNLOADED file,
    /// not the running one, and the old install is still replaced and
    /// trashed exactly like the local flow.
    #[test]
    fn perform_update_from_uses_the_downloaded_file_not_the_running_one() {
        let world = tempfile::tempdir().unwrap();
        // The DOWNLOADED new build (the update's source).
        let downloaded = world.path().join("download").join("SakuraNetScope-0.9.70-x86_64.AppImage");
        std::fs::create_dir_all(downloaded.parent().unwrap()).unwrap();
        std::fs::write(&downloaded, b"downloaded build").unwrap();
        // The installed OLD copy.
        let install_dir = world.path().join("Applications");
        std::fs::create_dir_all(&install_dir).unwrap();
        let old = install_dir.join("SakuraNetScope-0.9.68-x86_64.AppImage");
        std::fs::write(&old, b"old build").unwrap();
        let entry = world.path().join("entry").join("sakura-netscope.desktop");
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();
        let icon = world.path().join("entry").join("icon.png");
        std::fs::write(&icon, b"i").unwrap();

        let targets = UpdateTargets {
            entry: entry.clone(),
            icon,
            shortcuts: Vec::new(),
            command: None,
            trash_root: world.path().join("Trash"),
            allow_gio: false,
        };
        let plan = plan_from_candidates(vec![old.clone()], "0.9.70").unwrap();
        let report = perform_update_with(&targets, &downloaded, &plan).unwrap();

        let destination = install_dir.join(canonical_file_name("0.9.70"));
        assert_eq!(std::fs::read(&destination).unwrap(), b"downloaded build");
        assert!(!old.exists(), "the old copy went to the trash");
        assert!(report.copied);
        assert_eq!(report.trashed, vec![old]);
        // The entry was rebuilt for the downloaded build's destination.
        let entry_text = std::fs::read_to_string(&entry).unwrap();
        assert!(entry_text.contains(&format!("Exec={}", destination.display())));
    }

    /// v0.9.74 — the field report's own scenario: the user runs the NEW
    /// AppImage from the Downloads folder, presses ✓ on the update popup,
    /// and after the copy lands the RUNNING original follows the old
    /// copies into the trash ("وقتی میزنی update باید کپی کرد اون نسخه ای
    /// که الان اجرا میشه رو پاک کنه").
    #[test]
    fn the_local_update_trashes_the_running_original_after_the_copy() {
        let world = tempfile::tempdir().unwrap();
        // The running NEW build, from the Downloads folder.
        let source = world.path().join("Downloads").join("SakuraNetScope-0.9.74-x86_64.AppImage");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, b"running build").unwrap();
        // The installed OLD copy.
        let install_dir = world.path().join("Applications");
        std::fs::create_dir_all(&install_dir).unwrap();
        let old = install_dir.join("SakuraNetScope-0.9.72-x86_64.AppImage");
        std::fs::write(&old, b"old build").unwrap();
        let entry = world.path().join("entry").join("sakura-netscope.desktop");
        std::fs::create_dir_all(entry.parent().unwrap()).unwrap();

        let targets = UpdateTargets {
            entry,
            icon: world.path().join("entry").join("icon.png"),
            shortcuts: Vec::new(),
            command: None,
            trash_root: world.path().join("Trash"),
            allow_gio: false,
        };
        let plan = plan_from_candidates(vec![old.clone()], "0.9.74").unwrap();
        let mut report = perform_update_with(&targets, &source, &plan).unwrap();
        assert!(report.copied);
        assert!(!report.source_trashed, "the walk itself never sets it");

        // The post-copy step runs with a RECORDING mover.
        let moved: std::sync::Mutex<Vec<std::path::PathBuf>> = std::sync::Mutex::new(Vec::new());
        let recorder = |path: &std::path::Path| {
            moved.lock().unwrap().push(path.to_path_buf());
            true
        };
        trash_source_after_update(&mut report, &source, recorder);

        assert!(report.source_trashed);
        assert_eq!(moved.lock().unwrap().as_slice(), [source.clone()]);
    }

    /// v0.9.74 — running the new build straight from the install folder
    /// needed no copy, so there is nothing to trash; and a source the walk
    /// already trashed as an older copy is never moved a second time.
    #[test]
    fn no_copy_or_already_trashed_sources_never_move() {
        let world = tempfile::tempdir().unwrap();
        let source = world.path().join("Downloads").join("new.AppImage");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, b"new").unwrap();
        let destination = world.path().join("Applications").join("new.AppImage");

        // No copy happened (source == destination): the mover never runs.
        let mut no_copy = UpdateReport {
            new_path: destination.clone(),
            copied: false,
            trashed: Vec::new(),
            trash_failed: Vec::new(),
            entry_refreshed: true,
            shortcut_refreshed: false,
            path_command_refreshed: false,
            source_trashed: false,
        };
        let calls = std::sync::Mutex::new(0usize);
        let recorder = |_: &std::path::Path| {
            *calls.lock().unwrap() += 1;
            true
        };
        trash_source_after_update(&mut no_copy, &source, recorder);
        assert!(!no_copy.source_trashed);
        assert_eq!(*calls.lock().unwrap(), 0);

        // The walk already trashed this very file: no second move.
        let mut already = UpdateReport {
            new_path: destination,
            copied: true,
            trashed: vec![source.clone()],
            trash_failed: Vec::new(),
            entry_refreshed: true,
            shortcut_refreshed: false,
            path_command_refreshed: false,
            source_trashed: false,
        };
        trash_source_after_update(&mut already, &source, recorder);
        assert!(!already.source_trashed);
        assert_eq!(*calls.lock().unwrap(), 0);
    }

    /// v0.9.74 — a mover that cannot move (trash unavailable) stays silent:
    /// `source_trashed` keeps its false, nothing panics, nothing reports.
    #[test]
    fn a_failed_trash_move_stays_silent() {
        let world = tempfile::tempdir().unwrap();
        let source = world.path().join("Downloads").join("new.AppImage");
        std::fs::create_dir_all(source.parent().unwrap()).unwrap();
        std::fs::write(&source, b"new").unwrap();
        let mut report = UpdateReport {
            new_path: world.path().join("Applications").join("new.AppImage"),
            copied: true,
            trashed: Vec::new(),
            trash_failed: Vec::new(),
            entry_refreshed: true,
            shortcut_refreshed: false,
            path_command_refreshed: false,
            source_trashed: false,
        };
        trash_source_after_update(&mut report, &source, |_: &std::path::Path| false);
        assert!(!report.source_trashed);
    }
}
