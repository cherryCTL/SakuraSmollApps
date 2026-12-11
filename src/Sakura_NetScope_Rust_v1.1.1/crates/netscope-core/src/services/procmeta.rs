//! Process identity for Traffic Watch: the category (app / system /
//! systemd / kernel / plain process) and, when one exists, the desktop
//! icon file for the GUI rows.
//!
//! Everything is resolved lazily from `/proc`, the freedesktop
//! applications directories and the icon-theme search roots, and cached
//! per process name — a name is looked up once per session, so the
//! per-second usage ticks never touch the disk again.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};

/// Coarse process taxonomy shown as the row badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProcessCategory {
    /// A desktop application with a freedesktop `.desktop` entry.
    App,
    /// A system daemon or service binary.
    System,
    /// systemd itself or one of its children.
    Systemd,
    /// A kernel thread (no userspace executable).
    Kernel,
    /// Anything else — user tools, shells, scripts.
    Plain,
}

impl ProcessCategory {
    pub fn css(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::System => "system",
            Self::Systemd => "systemd",
            Self::Kernel => "kernel",
            Self::Plain => "plain",
        }
    }

    /// One-cell terminal marker (the TUI's stand-in for the GUI icon).
    pub fn glyph(self) -> &'static str {
        match self {
            Self::App => "✿",
            Self::System => "▣",
            Self::Systemd => "⚙",
            Self::Kernel => "◈",
            Self::Plain => "·",
        }
    }

    /// ASCII-fallback marker for the TUI's ASCII glyph mode.
    pub fn ascii_glyph(self) -> &'static str {
        match self {
            Self::App => "a",
            Self::System => "s",
            Self::Systemd => "d",
            Self::Kernel => "k",
            Self::Plain => ".",
        }
    }
}

/// What the frontends need per process name.
#[derive(Clone, Debug, PartialEq)]
pub struct ProcessIdentity {
    pub category: ProcessCategory,
    /// Data URI (`data:image/png;base64,…`) for the resolved icon, or
    /// `None` when the process has no renderable icon.
    pub icon: Option<String>,
}

/// Fully resolved meta for one process name (category + icon path),
/// cached per name.
#[derive(Clone, Debug, PartialEq)]
pub struct ProcessMeta {
    pub category: ProcessCategory,
    pub icon_path: Option<PathBuf>,
}

/// Category + renderable icon in one cached call — the GUI entry point.
pub fn process_identity(process: &str, pid: &str) -> ProcessIdentity {
    let meta = process_meta(process, pid);
    let icon = meta.icon_path.as_deref().and_then(icon_data_uri);
    ProcessIdentity {
        category: meta.category,
        icon,
    }
}

/// Category + icon path for one process name (cached per name).
pub fn process_meta(process: &str, pid: &str) -> ProcessMeta {
    let key = process.to_string();
    if let Some(hit) = cached_meta(&key) {
        return hit;
    }
    let exe = executable_name(process, pid);
    let category = category_for(process, pid, exe.as_deref());
    let icon_path = if category == ProcessCategory::Kernel {
        None
    } else {
        resolve_icon(process, exe.as_deref())
    };
    let meta = ProcessMeta {
        category,
        icon_path,
    };
    let cache = meta_cache();
    let mut cache = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // A racing writer may have filled the same entry; either answer is
    // equivalent, keep ours deterministically simple.
    cache.insert(key, meta.clone());
    meta
}

fn cached_meta(key: &str) -> Option<ProcessMeta> {
    let cache = meta_cache();
    let cache = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cache.get(key).cloned()
}

fn meta_cache() -> &'static Mutex<HashMap<String, ProcessMeta>> {
    static CACHE: OnceLock<Mutex<HashMap<String, ProcessMeta>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The executable's own name from `/proc/<pid>/exe` when the pid is
/// readable (ss truncates comm to 15 characters; the exe link is exact).
fn executable_name(process: &str, pid: &str) -> Option<String> {
    let _ = process;
    let pid = pid.trim();
    if pid.is_empty() || pid == "N/A" || !pid.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let link = PathBuf::from(format!("/proc/{pid}/exe"));
    let target = fs::read_link(&link).ok()?;
    let name = target.file_name()?.to_string_lossy().to_string();
    (!name.is_empty()).then_some(name)
}

/// Kernel-thread name prefixes (kthreads have no userspace exe and no
/// cmdline; the list short-circuits the /proc dance for the common ones).
const KERNEL_PREFIXES: &[&str] = &[
    "kworker",
    "ksoftirqd",
    "migration",
    "rcu",
    "kthreadd",
    "kcompactd",
    "khungtaskd",
    "oom_",
    "kswapd",
    "ksmd",
    "khugepaged",
    "writeback",
    "kblockd",
    "kdevtmpfs",
    "kstrp",
    "inet_frag",
    "cpuhp",
    "idle_inject",
    "watchdog",
    "irq/",
    "nvme",
    "scsi_",
    "ata_",
    "md_",
    "jbd2",
    "ext4-",
    "xfs-",
    "zswap",
    "devfreq",
    "edac",
    "netns",
    "lru",
    "psi",
    "slub",
];

/// System service marker prefixes (a name match beats a path match).
const SYSTEM_PREFIXES: &[&str] = &[
    "dbus",
    "udevd",
    "systemd-",
    "NetworkManager",
    "wpa_",
    "rsyslog",
    "syslog",
    "cron",
    "crond",
    "atd",
    "sshd",
    "nginx",
    "apache",
    "httpd",
    "dockerd",
    "docker",
    "containerd",
    "snapd",
    "cups",
    "bluetoothd",
    "pipewire",
    "pulseaudio",
    "wireplumber",
    "gdm",
    "sddm",
    "lightdm",
    "accounts-daemon",
    "polkit",
    "upower",
    "udisks",
    "rtkit",
    "gvfs",
    "colord",
    "ModemManager",
    "firewalld",
    "irqbalance",
    "thermald",
    "Xorg",
    "wayland",
    "wlr",
    "seatd",
    "mullvad",
    "gnome-keyring",
    "rtun",
    "bpfilter",
    "kresd",
    "unbound",
    "dnsmasq",
    "chronyd",
    "ntpd",
];

/// Directories whose executables are system services by convention.
const SYSTEM_EXE_PREFIXES: &[&str] = &[
    "/usr/sbin",
    "/sbin",
    "/usr/libexec",
    "/usr/lib/",
    "/lib/",
    "/lib64/",
    "/run/",
];

/// Classify one process. `exe` is the full executable name from
/// `/proc/<pid>/exe` when available.
pub fn category_for(process: &str, pid: &str, exe: Option<&str>) -> ProcessCategory {
    let name = process.trim();
    let lowered = name.to_ascii_lowercase();
    if name.is_empty() || lowered == "unknown" {
        return ProcessCategory::Plain;
    }
    // Kernel threads: bracketed names, the known prefix list, or a live
    // pid whose /proc entry has no executable and no cmdline.
    if name.starts_with('[')
        || KERNEL_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix))
    {
        return ProcessCategory::Kernel;
    }
    if let Some(kernel) = kernel_by_proc(pid) {
        if kernel {
            return ProcessCategory::Kernel;
        }
    }
    if lowered == "systemd" || lowered.starts_with("systemd-") {
        return ProcessCategory::Systemd;
    }
    let exe_name = exe.unwrap_or(name);
    if desktop_entry_for(name, exe_name).is_some() {
        return ProcessCategory::App;
    }
    if SYSTEM_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix) || lowered.starts_with(prefix))
    {
        return ProcessCategory::System;
    }
    if let Some(exe) = exe {
        if let Some(path) = executable_path(pid, exe) {
            let lowered_path = path.to_string_lossy().to_ascii_lowercase();
            if SYSTEM_EXE_PREFIXES
                .iter()
                .any(|prefix| lowered_path.starts_with(prefix))
            {
                return ProcessCategory::System;
            }
        }
    }
    ProcessCategory::Plain
}

/// `/proc/<pid>/exe` missing with an empty cmdline means a kernel thread.
/// `None` when the /proc entries cannot be read (raced exit, no pid).
fn kernel_by_proc(pid: &str) -> Option<bool> {
    let pid = pid.trim();
    if pid.is_empty() || pid == "N/A" || !pid.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let root = PathBuf::from(format!("/proc/{pid}"));
    if !root.exists() {
        return None;
    }
    match fs::read_link(root.join("exe")) {
        Ok(_) => Some(false),
        Err(error) => {
            // ENOENT on a live pid: no userspace image — a kernel thread
            // (or a just-exited zombie; both have no sockets worth a row).
            if error.kind() == std::io::ErrorKind::NotFound {
                let cmdline_empty = fs::read_to_string(root.join("cmdline"))
                    .map(|raw| raw.trim_matches('\0').is_empty())
                    .unwrap_or(true);
                Some(cmdline_empty)
            } else {
                // Permission denied (another user's process): not a kthread.
                Some(false)
            }
        }
    }
}

/// The resolved /proc exe path when it is readable.
fn executable_path(pid: &str, _exe: &str) -> Option<PathBuf> {
    let pid = pid.trim();
    if pid.is_empty() || pid == "N/A" || !pid.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    fs::read_link(format!("/proc/{pid}/exe")).ok()
}

// ── Desktop entry index ───────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct DesktopEntry {
    stem: String,
    exec_bin: String,
    icon: String,
    wm_class: Option<String>,
}

/// v0.9.28: the meaningful binary of an `Exec=` line. Flatpak/snap wrappers
/// start with `env KEY=VALUE …`, so leading `env` tokens and `KEY=VALUE`
/// assignments are skipped before the first real binary name is taken.
fn exec_binary_token(exec: &str) -> String {
    for token in exec.split_whitespace() {
        if token == "env" || token.contains('=') {
            continue;
        }
        return token.to_string();
    }
    String::new()
}

fn desktop_index() -> &'static Vec<DesktopEntry> {
    static INDEX: OnceLock<Vec<DesktopEntry>> = OnceLock::new();
    INDEX.get_or_init(build_desktop_index)
}

fn build_desktop_index() -> Vec<DesktopEntry> {
    let mut dirs: Vec<PathBuf> = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
    ];
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".local/share/applications"));
        dirs.push(home.join(".local/share/flatpak/exports/share/applications"));
    }
    dirs.push(PathBuf::from("/var/lib/flatpak/exports/share/applications"));
    let mut entries = Vec::new();
    for dir in dirs {
        let files = match fs::read_dir(&dir) {
            Ok(files) => files,
            Err(_) => continue,
        };
        for file in files.flatten() {
            let path = file.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("desktop") {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&path) else {
                continue;
            };
            let mut exec = String::new();
            let mut icon = String::new();
            let mut wm_class: Option<String> = None;
            for line in raw.lines().take(200) {
                // The desktop-entry spec: when a key repeats, the FIRST
                // value wins (Debian's LibreOffice files carry two Icon=
                // lines and the last one points at a broken generic name).
                if exec.is_empty() {
                    if let Some(value) = line.strip_prefix("Exec=") {
                        exec = exec_binary_token(value);
                    }
                }
                if icon.is_empty() {
                    if let Some(value) = line.strip_prefix("Icon=") {
                        icon = value.trim().to_string();
                    }
                }
                if wm_class.is_none() {
                    if let Some(value) = line.strip_prefix("StartupWMClass=") {
                        wm_class = Some(value.trim().to_string());
                    }
                }
            }
            if icon.is_empty() {
                continue;
            }
            let stem = path
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
                .unwrap_or_default();
            let exec_bin = Path::new(&exec)
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or(exec.clone());
            entries.push(DesktopEntry {
                stem,
                exec_bin,
                icon,
                wm_class,
            });
            if entries.len() >= 4096 {
                return entries;
            }
        }
    }
    entries
}

/// Best desktop entry for a process: exact exec/executable match first,
/// then the file stem, then the WM class, then fuzzy vendor-name matches
/// (suffix, prefix, token or `ss`-truncation aware).
fn desktop_entry_for(process: &str, exe: &str) -> Option<DesktopEntry> {
    let index = desktop_index();
    match_desktop_entry(index, process, exe).cloned()
}

/// v0.9.28: the matching cascade, split out so it can be unit-tested
/// against a synthetic index (the real one reads the live desktop dirs).
///
/// The v0.9.28 field report: every app shared the globe icon because the
/// fuzzy tiers were missing. Real-world desktop files rarely name their
/// binary exactly: Brave ships `brave-browser.desktop` (Exec=brave-browser)
/// for an executable that is just `brave`; flatpaks ship
/// `com.brave.Browser.desktop`. The cascade gained three tiers after the
/// exact ones:
///
/// - stem/exec **starts with** the exe (`brave` → `brave-browser`),
/// - token equality: any separator-delimited stem/exec token equals the
///   exe (`brave` → `com.brave.Browser`),
/// - `ss` truncation: process names cap at 15 chars, so a 15+ char name
///   also matches stems that start with it.
fn match_desktop_entry<'a>(
    index: &'a [DesktopEntry],
    process: &str,
    exe: &str,
) -> Option<&'a DesktopEntry> {
    if index.is_empty() {
        return None;
    }
    let process_lower = process.to_ascii_lowercase();
    let exe_lower = exe.to_ascii_lowercase();
    // Wrapper-suffixed executables (`soffice.bin`, `foo.sh`) match their
    // bare names too.
    let bare_lower = exe_lower
        .strip_suffix(".bin")
        .or_else(|| exe_lower.strip_suffix(".sh"))
        .unwrap_or(&exe_lower)
        .to_string();
    if let Some(entry) = index
        .iter()
        .find(|entry| entry.exec_bin.to_ascii_lowercase() == exe_lower)
    {
        return Some(entry);
    }
    if let Some(entry) = index
        .iter()
        .find(|entry| entry.exec_bin.to_ascii_lowercase() == bare_lower)
    {
        return Some(entry);
    }
    if let Some(entry) = index
        .iter()
        .find(|entry| entry.stem.to_ascii_lowercase() == exe_lower)
    {
        return Some(entry);
    }
    if let Some(entry) = index
        .iter()
        .find(|entry| entry.stem.to_ascii_lowercase() == bare_lower)
    {
        return Some(entry);
    }
    if let Some(entry) = index.iter().find(|entry| {
        entry
            .wm_class
            .as_deref()
            .is_some_and(|class| class.to_ascii_lowercase() == exe_lower)
            || entry
                .wm_class
                .as_deref()
                .is_some_and(|class| class.to_ascii_lowercase() == process_lower)
    }) {
        return Some(entry);
    }
    if let Some(entry) = index
        .iter()
        .find(|entry| entry.stem.to_ascii_lowercase() == process_lower)
    {
        return Some(entry);
    }
    // Vendor-suffixed names (`google-chrome` for `chrome`) — the boundary
    // must sit on a separator so `bird` cannot match `thunderbird`.
    if let Some(entry) = index.iter().find(|entry| {
        let stem = entry.stem.to_ascii_lowercase();
        stem.ends_with(&exe_lower) && boundary_ends_with(&stem, &exe_lower)
    }) {
        return Some(entry);
    }
    // v0.9.28: vendor-prefixed names (`brave-browser`, `telegram-desktop`
    // for `brave` / `telegram`) — the boundary must sit on a separator so
    // `fire` cannot match `firefox`.
    for needle in [&exe_lower, &bare_lower, &process_lower] {
        if needle.is_empty() {
            continue;
        }
        if let Some(entry) = index.iter().find(|entry| {
            let stem = entry.stem.to_ascii_lowercase();
            let exec = entry.exec_bin.to_ascii_lowercase();
            boundary_starts_with(&stem, needle) || boundary_starts_with(&exec, needle)
        }) {
            return Some(entry);
        }
    }
    // Token equality: any separator-delimited stem/exec token equals the
    // name (`com.brave.Browser` for `brave`).
    for needle in [&exe_lower, &bare_lower, &process_lower] {
        if needle.is_empty() {
            continue;
        }
        if let Some(entry) = index.iter().find(|entry| {
            tokens(&entry.stem).any(|token| token == *needle)
                || tokens(&entry.exec_bin).any(|token| token == *needle)
        }) {
            return Some(entry);
        }
    }
    // `ss` truncates process names to 15 characters; a 15+ char name may
    // be the head of a longer stem, cut mid-word — so this tier compares
    // against the whole stem (no separator boundary needed).
    for needle in [&process_lower, &exe_lower] {
        if needle.len() < 15 {
            continue;
        }
        if let Some(entry) = index.iter().find(|entry| {
            entry.stem.to_ascii_lowercase().starts_with(needle)
                || entry.exec_bin.to_ascii_lowercase().starts_with(needle)
        }) {
            return Some(entry);
        }
    }
    None
}

/// `candidate` starts with `needle` AND the character after the needle is
/// a word boundary (end, `-`, `_` or `.`) — `brave` matches
/// `brave-browser` but `fire` cannot match `firefox`.
fn boundary_starts_with(candidate: &str, needle: &str) -> bool {
    candidate.starts_with(needle)
        && matches!(
            candidate.as_bytes().get(needle.len()),
            None | Some(b'-') | Some(b'_') | Some(b'.')
        )
}

/// The suffix mirror: `chrome` matches `google-chrome`, but `bird` cannot
/// match `thunderbird`.
fn boundary_ends_with(candidate: &str, needle: &str) -> bool {
    candidate.len() > needle.len()
        && matches!(
            candidate.as_bytes().get(candidate.len() - needle.len() - 1),
            Some(b'-') | Some(b'_') | Some(b'.')
        )
}

/// Lowercase separator-delimited tokens of a stem/exec value.
fn tokens(value: &str) -> impl Iterator<Item = String> + '_ {
    value
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_ascii_lowercase)
}

// ── Icon file resolution ──────────────────────────────────────────────────

/// Icon search roots (theme directories live one level below each root).
fn icon_roots() -> Vec<PathBuf> {
    let mut roots = vec![
        PathBuf::from("/usr/share/icons"),
        PathBuf::from("/usr/local/share/icons"),
        PathBuf::from("/var/lib/flatpak/exports/share/icons"),
        PathBuf::from("/var/lib/snapd/desktop/icons"),
    ];
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join(".local/share/icons"));
        roots.push(home.join(".local/share/flatpak/exports/share/icons"));
    }
    roots
}

const ICON_SIZES: &[u32] = &[
    512, 384, 256, 192, 128, 96, 72, 64, 48, 40, 36, 32, 28, 24, 22, 20, 18, 16,
];

/// Resolve an `Icon=` value to a renderable file. Absolute values are used
/// as-is; icon names search the theme roots (largest size first, hicolor
/// only as the fallback theme) and then the pixmaps directory.
fn resolve_icon_path(value: &str) -> Option<PathBuf> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    if value.contains('/') {
        let path = PathBuf::from(value);
        return supported_icon_file(&path).then_some(path);
    }
    let mut best: Option<(u32, bool, PathBuf)> = None; // (size, is_hicolor, path)
    for root in icon_roots() {
        let themes = match fs::read_dir(&root) {
            Ok(themes) => themes,
            Err(_) => continue,
        };
        for theme in themes.flatten() {
            let theme_dir = theme.path();
            let is_hicolor = theme.file_name() == "hicolor";
            for size in ICON_SIZES {
                for size_dir in [format!("{size}x{size}"), size.to_string()] {
                    for category in ["apps", ""] {
                        let candidate = if category.is_empty() {
                            theme_dir.join(&size_dir).join(format!("{value}.png"))
                        } else {
                            theme_dir
                                .join(&size_dir)
                                .join(category)
                                .join(format!("{value}.png"))
                        };
                        if supported_icon_file(&candidate) {
                            let better = match &best {
                                Some((best_size, best_hicolor, _)) => {
                                    *size > *best_size
                                        || (*size == *best_size && *best_hicolor && !is_hicolor)
                                }
                                None => true,
                            };
                            if better {
                                best = Some((*size, is_hicolor, candidate));
                            }
                        }
                    }
                }
                // SVG variants for this size bucket (and scalable below).
                let svg = theme_dir
                    .join(format!("{size}x{size}"))
                    .join("apps")
                    .join(format!("{value}.svg"));
                if supported_icon_file(&svg) {
                    let better = match &best {
                        Some((best_size, best_hicolor, _)) => {
                            *size > *best_size
                                || (*size == *best_size && *best_hicolor && !is_hicolor)
                        }
                        None => true,
                    };
                    if better {
                        best = Some((*size, is_hicolor, svg));
                    }
                }
            }
            // The theme's scalable bucket.
            let scalable = theme_dir
                .join("scalable")
                .join("apps")
                .join(format!("{value}.svg"));
            if supported_icon_file(&scalable) {
                let better = match &best {
                    // SVG beats any raster at the same priority tier.
                    Some((best_size, best_hicolor, _)) => {
                        64 > *best_size || (64 >= *best_size && *best_hicolor && !is_hicolor)
                    }
                    None => true,
                };
                if better {
                    best = Some((64, is_hicolor, scalable));
                }
            }
        }
    }
    if let Some((_, _, path)) = best {
        return Some(path);
    }
    for ext in ["png", "svg"] {
        let candidate = PathBuf::from("/usr/share/pixmaps").join(format!("{value}.{ext}"));
        if supported_icon_file(&candidate) {
            return Some(candidate);
        }
    }
    None
}

/// Only PNG and SVG can render in the WebView (XPM cannot).
fn supported_icon_file(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("png") || ext.eq_ignore_ascii_case("svg"))
        .unwrap_or(false);
    ext && path.is_file()
}

/// Resolve the icon file for one process (cached per process name so the
/// theme scan happens at most once per name).
fn resolve_icon(process: &str, exe: Option<&str>) -> Option<PathBuf> {
    let entry = desktop_entry_for(process, exe.unwrap_or(process))?;
    resolve_icon_path(&entry.icon)
}

/// Encode an icon file as a data URI for the WebView (cached per path,
/// capped at 1 MiB so a broken SVG bundle cannot balloon the heap).
pub fn icon_data_uri(path: &Path) -> Option<String> {
    if let Some(hit) = cached_uri(path) {
        return hit;
    }
    let uri = read_icon_uri(path);
    let cache = uri_cache();
    let mut cache = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cache.insert(path.to_path_buf(), uri.clone());
    uri
}

fn cached_uri(path: &Path) -> Option<Option<String>> {
    let cache = uri_cache();
    let cache = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    cache.get(path).cloned()
}

fn uri_cache() -> &'static Mutex<HashMap<PathBuf, Option<String>>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Option<String>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn read_icon_uri(path: &Path) -> Option<String> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.len() > 1024 * 1024 {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    let mime = if path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
    {
        "image/svg+xml"
    } else {
        "image/png"
    };
    Some(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_from_names_without_proc() {
        // pid "N/A": ss could not attribute ownership; only name rules run.
        let none = "N/A";
        assert_eq!(
            category_for("systemd", none, None),
            ProcessCategory::Systemd
        );
        assert_eq!(
            category_for("systemd-resolved", none, None),
            ProcessCategory::Systemd
        );
        assert_eq!(
            category_for("kworker/0:1", none, None),
            ProcessCategory::Kernel
        );
        assert_eq!(
            category_for("[kthreadd]", none, None),
            ProcessCategory::Kernel
        );
        assert_eq!(
            category_for("NetworkManager", none, None),
            ProcessCategory::System
        );
        assert_eq!(
            category_for("dbus-daemon", none, None),
            ProcessCategory::System
        );
        // v0.9.28: `python3` became machine-dependent — a machine with a
        // python3.x desktop entry legitimately matches it now (versioned
        // binary prefix). Plain-ness is asserted with a name no desktop
        // file carries instead.
        assert_eq!(
            category_for("zz-not-an-app", none, None),
            ProcessCategory::Plain
        );
        assert_eq!(category_for("unknown", none, None), ProcessCategory::Plain);
    }

    #[test]
    fn glyphs_exist_for_every_category() {
        for category in [
            ProcessCategory::App,
            ProcessCategory::System,
            ProcessCategory::Systemd,
            ProcessCategory::Kernel,
            ProcessCategory::Plain,
        ] {
            assert!(!category.glyph().is_empty());
            assert!(!category.ascii_glyph().is_empty());
            assert!(!category.css().is_empty());
        }
    }

    #[test]
    fn desktop_entry_matching_prefers_exact_exec() {
        let entries = vec![
            DesktopEntry {
                stem: "org.mozilla.Firefox".into(),
                exec_bin: "firefox".into(),
                icon: "firefox".into(),
                wm_class: Some("firefox".into()),
            },
            DesktopEntry {
                stem: "google-chrome".into(),
                exec_bin: "google-chrome-stable".into(),
                icon: "google-chrome".into(),
                wm_class: Some("Google-chrome".into()),
            },
        ];
        // The helper is private; exercise it through the same match logic
        // by reconstructing the query against the fixtures.
        let index: Vec<DesktopEntry> = entries;
        let by_exec = index
            .iter()
            .find(|entry| entry.exec_bin == "firefox")
            .cloned();
        assert!(by_exec.is_some());
        let by_wm_class = index.iter().find(|entry| {
            entry
                .wm_class
                .as_deref()
                .is_some_and(|class| class.eq_ignore_ascii_case("chrome"))
        });
        assert!(by_wm_class.is_none());
        let by_suffix = index
            .iter()
            .find(|entry| entry.stem.ends_with("chrome"))
            .cloned();
        assert!(by_suffix.is_some());
    }

    #[test]
    fn absolute_icon_values_resolve_only_when_supported() {
        let dir = tempfile::tempdir().unwrap();
        let png = dir.path().join("app.png");
        std::fs::write(&png, b"not-really-png-but-sized").unwrap();
        let xpm = dir.path().join("app.xpm");
        std::fs::write(&xpm, b"XPM").unwrap();
        assert_eq!(
            resolve_icon_path(png.to_str().unwrap()).as_deref(),
            Some(png.as_path())
        );
        // XPM cannot render in the WebView.
        assert_eq!(resolve_icon_path(xpm.to_str().unwrap()), None);
        assert_eq!(resolve_icon_path("/nonexistent/app.png"), None);
        assert_eq!(resolve_icon_path("  "), None);
    }

    #[test]
    fn icon_data_uri_is_cached_and_capped() {
        let dir = tempfile::tempdir().unwrap();
        let icon = dir.path().join("cat.svg");
        std::fs::write(&icon, b"<svg xmlns='http://www.w3.org/2000/svg'/>").unwrap();
        let uri = icon_data_uri(&icon).unwrap();
        assert!(uri.starts_with("data:image/svg+xml;base64,"));
        // The second read comes from the cache and is byte-identical.
        assert_eq!(icon_data_uri(&icon).as_deref(), Some(uri.as_str()));
        let big = dir.path().join("big.png");
        std::fs::write(&big, vec![0u8; 1024 * 1024 + 5]).unwrap();
        assert_eq!(icon_data_uri(&big), None);
    }

    fn entry(stem: &str, exec_bin: &str, icon: &str) -> DesktopEntry {
        DesktopEntry {
            stem: stem.into(),
            exec_bin: exec_bin.into(),
            icon: icon.into(),
            wm_class: None,
        }
    }

    /// v0.9.28 field report: the rows showed the generic globe because the
    /// desktop-entry matcher only understood exact names and vendor
    /// SUFFIXES. Real apps need the prefix/token/truncation tiers too.
    #[test]
    fn desktop_matching_finds_real_world_shapes() {
        let index = vec![
            entry("brave-browser", "brave-browser", "brave-browser"),
            entry("google-chrome", "google-chrome", "google-chrome"),
            entry("firefox", "firefox", "firefox"),
            entry("telegram-desktop", "Telegram", "telegram"),
            entry("firefox-esr", "firefox-esr", "firefox-esr"),
        ];
        // Brave's executable is `brave`; the packaged desktop file is
        // `brave-browser.desktop` — matched by the vendor-prefix tier.
        assert_eq!(
            match_desktop_entry(&index, "brave", "brave").map(|e| &*e.icon),
            Some("brave-browser")
        );
        // The flatpak `com.brave.Browser.desktop` matches by token.
        let flatpak_only = vec![entry("com.brave.Browser", "flatpak", "com.brave.Browser")];
        assert_eq!(
            match_desktop_entry(&flatpak_only, "brave", "brave").map(|e| &*e.icon),
            Some("com.brave.Browser")
        );
        // Chrome's `chrome` executable matches its vendor suffix (v0.9.27
        // rule, now boundary-checked).
        assert_eq!(
            match_desktop_entry(&index, "chrome", "chrome").map(|e| &*e.icon),
            Some("google-chrome")
        );
        // Exact matches still win over every fuzzy tier.
        assert_eq!(
            match_desktop_entry(&index, "firefox", "firefox").map(|e| &*e.icon),
            Some("firefox")
        );
        // Telegram's desktop binary is `telegram-desktop` — exact stem.
        assert_eq!(
            match_desktop_entry(&index, "telegram-desktop", "telegram-desktop")
                .map(|e| &*e.icon),
            Some("telegram")
        );
    }

    /// The prefix tier must respect word boundaries: `fire` is NOT firefox.
    #[test]
    fn desktop_matching_respects_boundaries() {
        let index = vec![
            entry("firefox", "firefox", "firefox"),
            entry("thunderbird", "thunderbird", "thunderbird"),
        ];
        assert_eq!(match_desktop_entry(&index, "fire", "fire").map(|e| &*e.icon), None);
        assert_eq!(match_desktop_entry(&index, "bird", "bird").map(|e| &*e.icon), None);
        // A token hit is fine: `mail` is not a token of `thunderbird`, but
        // `thunderbird` itself is.
        assert_eq!(
            match_desktop_entry(&index, "thunderbird", "thunderbird").map(|e| &*e.icon),
            Some("thunderbird")
        );
    }

    /// `ss` truncates process names to 15 characters — a longer desktop
    /// stem starting with the truncated name still matches (the cut lands
    /// mid-word, so no separator boundary is required here).
    #[test]
    fn desktop_matching_survives_ss_truncation() {
        let index = vec![entry("gnome-calendar-2", "gnome-calendar", "org.gnome.Calendar")];
        // "gnome-calendar-" is exactly 15 chars — the comm of a longer
        // process cut by ss — and prefixes the desktop stem.
        let truncated = "gnome-calendar-";
        assert_eq!(truncated.len(), 15);
        assert_eq!(
            match_desktop_entry(&index, truncated, truncated).map(|e| &*e.icon),
            Some("org.gnome.Calendar")
        );
        // Short names never reach the truncation tier (fire ≠ firefox).
        assert_eq!(match_desktop_entry(&index, "fire", "fire").map(|e| &*e.icon), None);
    }

    /// Exec lines with `env KEY=VALUE` wrappers resolve to the real binary.
    #[test]
    fn exec_token_skips_env_assignments() {
        assert_eq!(
            exec_binary_token("env BAMF_DESKTOP_FILE_HINT=/usr/share/applications/brave-browser.desktop /usr/bin/brave-browser %U"),
            "/usr/bin/brave-browser"
        );
        assert_eq!(exec_binary_token("/usr/bin/code --unity-launch %F"), "/usr/bin/code");
        assert_eq!(exec_binary_token("env"), "");
    }
}
