//! v0.2.0: the Sound island's engine — the app's event sounds speak
//! through the FREEDSKTOP SOUND THEME, exactly the way the reference
//! product line built it (NetScope v0.9.77→v0.9.79, ported to the
//! Starter as shared family infrastructure).
//!
//! The system-catalog design carried over verbatim:
//!
//! 1. **The catalog** — the app SCANS the system's installed sound
//!    themes (`$XDG_DATA_HOME/sounds`, every `$XDG_DATA_DIRS/sounds`) and
//!    knows every sound file that actually exists, by name.
//! 2. **File playback** — a resolved catalog entry plays through
//!    `canberra-gtk-play -f <file>`, which BYPASSES the theme-lookup
//!    miss entirely: if the file is on disk, it sounds. The event-id
//!    (`-i`) path survives only as the no-catalog legacy fallback.
//! 3. **Per-event bindings + per-event volume** — every event can be
//!    bound to ANY catalog sound or (the «کاستوم» pick) an absolute path
//!    to the user's own audio file, and carries its own volume on top of
//!    the master slider. Missing bindings resolve through a fallback
//!    chain (the spec id → generic theme sounds → the first available
//!    file), so a sound ALWAYS plays when the desktop has any theme.
//!
//! The player is still `canberra-gtk-play` — the libcanberra CLI that
//! speaks to the desktop's own audio stack — so the app NEVER bundles or
//! synthesises audio: it asks the system's themes, at the system's own
//! volume conventions, and degrades to silence when the desktop has no
//! theme player installed.
//!
//! The event registry is the STARTER's own shared set — the moments every
//! Sakura product has (the click family, the update family, the
//! notification). A product with its own completions (a fetch, a test…)
//! adds its variants to [`SoundEvent`], its ids/keys/names and the
//! ALL_EVENTS row order, and the whole engine follows.
//!
//! Everything here spawns DETACHED with nulled stdio — playback is
//! fire-and-forget, a missing player or a failed spawn never surfaces in
//! the UI, and no call ever blocks the render loop. The catalog itself is
//! scanned once per process (an `Arc` cache; [`refresh_sound_catalog`]
//! rebuilds it when the customize page re-opens).

use crate::i18n::Texts;
use crate::model::Settings;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};

/// The XDG sound-theme player (libcanberra's CLI). The one true way to
/// ask the desktop's theme for an event sound without bundling audio.
pub const PLAYER_PROGRAM: &str = "canberra-gtk-play";
/// The desktop-notification bridge (`libnotify`'s CLI).
pub const NOTIFY_PROGRAM: &str = "notify-send";

/// One soundable moment in the app. The ids are the freedesktop Sound
/// Naming Specification's own names (including its historical
/// `completion-sucess` spelling — that is how the spec and every theme
/// spells it, so that is what we must ask for).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundEvent {
    /// Any button/link/option press.
    Click,
    /// A toggle switched ON (its own, distinct theme id).
    ToggleOn,
    /// A toggle switched OFF.
    ToggleOff,
    /// The scheduled check found a newer release (`software-update-available`).
    UpdateAvailable,
    /// An update finished installing (`complete-copy` — the files moved).
    UpdateInstalled,
    /// The notification bridge's own sound — what plays beside a
    /// notify-send toast when the bridge is on. Its binding and volume are
    /// choosable like every other event («صدا برای نوتفیکیشن»).
    Notify,
}

/// Every customizable event, in the customize page's row order — the
/// reference's own importance ladder: the notification first, then the
/// moments the user actually waits for (the update family), and the click
/// family last (it ships OFF).
pub const ALL_EVENTS: [SoundEvent; 6] = [
    SoundEvent::Notify,
    SoundEvent::UpdateAvailable,
    SoundEvent::UpdateInstalled,
    SoundEvent::Click,
    SoundEvent::ToggleOn,
    SoundEvent::ToggleOff,
];

impl SoundEvent {
    /// The XDG sound-theme event id (Sound Naming Specification).
    pub fn event_id(self) -> &'static str {
        match self {
            Self::Click => "button-pressed",
            Self::ToggleOn => "button-toggle-on",
            Self::ToggleOff => "button-toggle-off",
            Self::UpdateInstalled => "complete-copy",
            Self::UpdateAvailable => "software-update-available",
            Self::Notify => "message-new-instant",
        }
    }

    /// The settings-map key — both `sound_event_sounds` and
    /// `sound_event_volumes` address events through these stable keys.
    pub fn event_key(self) -> &'static str {
        match self {
            Self::Click => "click",
            Self::ToggleOn => "toggle-on",
            Self::ToggleOff => "toggle-off",
            Self::UpdateInstalled => "update-installed",
            Self::UpdateAvailable => "update-available",
            Self::Notify => "notify",
        }
    }

    /// The event description libcanberra carries (accessibility/event
    /// metadata — it identifies the app's role in the sound, it is not
    /// rendered UI copy).
    pub fn description(self) -> &'static str {
        match self {
            Self::Click => "a control was pressed",
            Self::ToggleOn => "a switch turned on",
            Self::ToggleOff => "a switch turned off",
            Self::UpdateInstalled => "the update finished installing",
            Self::UpdateAvailable => "a newer release was found",
            Self::Notify => "a desktop notification was posted",
        }
    }

    /// The localized row name the customize page shows.
    pub fn localized_name(self, t: &Texts) -> &'static str {
        match self {
            Self::Click => t.sound_event_click,
            Self::ToggleOn => t.sound_event_toggle_on,
            Self::ToggleOff => t.sound_event_toggle_off,
            Self::UpdateInstalled => t.sound_event_update_installed,
            Self::UpdateAvailable => t.sound_event_update_available,
            Self::Notify => t.sound_event_notify,
        }
    }

    /// Click-family events answer to the island's CLICK switch alone.
    pub fn is_click(self) -> bool {
        matches!(self, Self::Click | Self::ToggleOn | Self::ToggleOff)
    }

    /// The notification event answers to the notify bridge's own
    /// switch — it is neither a click nor a plain completion.
    pub fn is_notify(self) -> bool {
        matches!(self, Self::Notify)
    }

    /// Completion events answer to the island's COMPLETION switch (and
    /// the notify-send bridge).
    pub fn is_completion(self) -> bool {
        !self.is_click() && !self.is_notify()
    }
}

/// Is the system's theme player installed? The Sound island shows an
/// honest hint when it is not (a desktop without libcanberra simply
/// stays silent — nothing else breaks).
pub fn player_available() -> bool {
    crate::platform::command_exists(PLAYER_PROGRAM)
}

/// Is the desktop-notification bridge installed?
pub fn notifier_available() -> bool {
    crate::platform::command_exists(NOTIFY_PROGRAM)
}

// ── the system sound catalog ─────────────────────────────────────────────

/// One sound the system's installed themes actually carry: the event
/// NAME (the file's stem — the same string the theme's index would
/// resolve) and the absolute FILE path that answers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogEntry {
    pub name: String,
    pub path: PathBuf,
}

/// The audio extensions a freedesktop theme may ship (the spec's own
/// samples are .oga; every player stack accepts the rest).
const CATALOG_EXTENSIONS: &[&str] = &[
    "oga", "ogg", "wav", "flac", "opus", "mp3", "m4a", "aac", "snd", "au",
];

/// When a binding names a sound the catalog does not carry, these
/// generic, nearly-always-present theme sounds are tried in order
/// before the very first catalog entry takes over — a silent event can
/// never survive a non-empty catalog.
const GENERIC_FALLBACKS: &[&str] = &[
    "bell",
    "message",
    "message-new-instant",
    "dialog-information",
    "dialog-warning",
    "complete",
];

fn catalog_cache() -> &'static Mutex<Option<Arc<Vec<CatalogEntry>>>> {
    static CACHE: OnceLock<Mutex<Option<Arc<Vec<CatalogEntry>>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// The catalog snapshot, scanning the system once per process on first
/// use. Cheap afterwards (an `Arc` clone); see [`refresh_sound_catalog`]
/// for the explicit rebuild the customize page performs.
pub fn catalog_snapshot() -> Arc<Vec<CatalogEntry>> {
    let mut guard = catalog_cache()
        .lock()
        .expect("the sound catalog lock is only held for microseconds");
    if guard.is_none() {
        *guard = Some(Arc::new(scan_catalog()));
    }
    guard
        .as_ref()
        .expect("the catalog was just populated")
        .clone()
}

/// Rebuild the catalog cache (the customize page calls this when it
/// opens, so a freshly installed theme shows up without a restart).
/// Returns the number of sounds found.
pub fn refresh_sound_catalog() -> usize {
    let catalog = scan_catalog();
    let count = catalog.len();
    *catalog_cache()
        .lock()
        .expect("the sound catalog lock is only held for microseconds") = Some(Arc::new(catalog));
    count
}

/// The XDG sound roots, user-local FIRST so a user theme overrides the
/// system's files of the same name (exactly the theme `Inherits` order).
fn catalog_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            dirs::home_dir()
                .unwrap_or_else(PathBuf::new)
                .join(".local/share")
        });
    roots.push(data_home.join("sounds"));
    match std::env::var_os("XDG_DATA_DIRS") {
        Some(dirs) if !dirs.is_empty() => {
            for dir in std::env::split_paths(&dirs) {
                roots.push(dir.join("sounds"));
            }
        }
        _ => {
            roots.push(PathBuf::from("/usr/local/share/sounds"));
            roots.push(PathBuf::from("/usr/share/sounds"));
        }
    }
    roots.retain(|root| root.is_dir());
    roots.dedup();
    roots
}

/// Walk every installed theme's sample directories and collect one entry
/// per distinct sound NAME (first root wins — user themes shadow system
/// files). Sorted by name, ready for a dropdown.
fn scan_catalog() -> Vec<CatalogEntry> {
    let mut by_name: BTreeMap<String, PathBuf> = BTreeMap::new();
    for root in catalog_roots() {
        let Ok(themes) = std::fs::read_dir(&root) else {
            continue;
        };
        for theme in themes.flatten() {
            let theme_dir = theme.path();
            if !theme_dir.is_dir() {
                continue;
            }
            collect_theme_files(&theme_dir, &mut by_name);
        }
    }
    by_name
        .into_iter()
        .map(|(name, path)| CatalogEntry { name, path })
        .collect()
}

/// One theme's own files plus its sample subdirectories (`stereo/` and
/// whatever else the theme's index lists — walking them all needs no
/// index parsing and misses nothing on disk).
fn collect_theme_files(theme_dir: &Path, by_name: &mut BTreeMap<String, PathBuf>) {
    let Ok(entries) = std::fs::read_dir(theme_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        insert_catalog_file(&path, by_name);
    }
    let Ok(entries) = std::fs::read_dir(theme_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let subdir = entry.path();
        if !subdir.is_dir() {
            continue;
        }
        let Ok(files) = std::fs::read_dir(&subdir) else {
            continue;
        };
        for file in files.flatten() {
            let path = file.path();
            if path.is_file() {
                insert_catalog_file(&path, by_name);
            }
        }
    }
}

fn insert_catalog_file(path: &Path, by_name: &mut BTreeMap<String, PathBuf>) {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return;
    };
    if name.starts_with('.') {
        return;
    }
    let Some(extension) = path.extension().and_then(|e| e.to_str()) else {
        return;
    };
    if !CATALOG_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()) {
        return;
    }
    if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
        by_name
            .entry(stem.to_string())
            .or_insert_with(|| path.to_path_buf());
    }
}

/// The binding name an event currently resolves to: the user's stored
/// binding, else the spec's own id — and when the catalog exists but the
/// name is not on disk, the fallback chain (spec id → generic sounds →
/// first entry) guarantees a playable file.
pub fn effective_binding_name(event: SoundEvent, settings: &Settings) -> String {
    let stored = settings
        .sound_event_sounds
        .get(event.event_key())
        .cloned()
        .unwrap_or_else(|| event.event_id().to_string());
    let catalog = catalog_snapshot();
    if catalog.is_empty() {
        // No theme files anywhere: the legacy event-id path is the only
        // voice left; report the stored name untouched.
        return stored;
    }
    if catalog.iter().any(|entry| entry.name == stored) {
        return stored;
    }
    let default_binding = event.event_id();
    if catalog.iter().any(|entry| entry.name == default_binding) {
        return default_binding.to_string();
    }
    for candidate in GENERIC_FALLBACKS {
        if catalog.iter().any(|entry| entry.name == *candidate) {
            return (*candidate).to_string();
        }
    }
    catalog
        .first()
        .map(|entry| entry.name.clone())
        .unwrap_or(stored)
}

/// The event's own CUSTOM FILE — the «کاستوم» pick, stored as an
/// absolute path in `sound_event_sounds`. A custom file outranks the
/// whole catalog chain: it plays verbatim (`-f <path>`), the theme
/// lookup never touches it, and it survives restarts.
pub fn custom_file_binding(event: SoundEvent, settings: &Settings) -> Option<PathBuf> {
    let stored = settings.sound_event_sounds.get(event.event_key())?;
    let path = PathBuf::from(stored);
    (path.is_absolute() && path.is_file()).then_some(path)
}

/// The effective volume percent for one event — the master slider
/// scaled by the event's own volume (missing = 100). 0 anywhere on the
/// chain mutes the event outright.
pub fn effective_volume_percent(event: SoundEvent, settings: &Settings) -> u64 {
    let master = settings.sound_volume_percent.min(100);
    let per_event = settings
        .sound_event_volumes
        .get(event.event_key())
        .copied()
        .unwrap_or(100)
        .min(100);
    master * per_event / 100
}

/// Percent → sample volume in dB: 0 is a hard mute (`None`, nothing
/// spawns), 100 is the theme's own level (0.0 dB, unattenuated), and the
/// range between attenuates linearly down to −30 dB at 1 %. libcanberra
/// takes the volume as a floating-point dB value (canberra-gtk-play's
/// own `-V`).
fn volume_db(percent: u64) -> Option<f64> {
    match percent {
        0 => None,
        100 => Some(0.0),
        other => Some(-30.0 * (100 - other.clamp(0, 100)) as f64 / 100.0),
    }
}

/// Play one event through the system sound theme, gated by the island's
/// category switches (click events by `sound_click_enabled`, completions
/// by `sound_completion_enabled`, the notification sound by the notify
/// bridge's own switch).
pub fn play(event: SoundEvent, settings: &Settings) {
    let enabled = if event.is_click() {
        settings.sound_click_enabled
    } else if event.is_notify() {
        settings.sound_notify_enabled
    } else {
        settings.sound_completion_enabled
    };
    if !enabled {
        return;
    }
    force_play(event, settings);
}

/// Play one event ignoring the category switches — the island's own
/// "play a sample" button and the customize page's previews (an explicit
/// ask always sounds). Still honours the volume (master × per-event; 0
/// mutes even this). A resolved catalog entry plays through `-f <file>`
/// so a theme that lacks the event id still sounds; only a desktop with
/// NO theme files at all falls back to the classic `-i` event-id lookup.
pub fn force_play(event: SoundEvent, settings: &Settings) {
    if !player_available() {
        return;
    }
    let Some(volume) = volume_db(effective_volume_percent(event, settings)) else {
        return;
    };
    // A custom file binding (the customize page's «کاستوم» picker) plays
    // verbatim; only without one does the catalog chain resolve. The
    // catalog vouched for whatever it returns, so no theme-lookup miss
    // can silence it; a desktop with NO theme files at all falls back to
    // the classic `-i` event-id lookup.
    let resolved = custom_file_binding(event, settings).or_else(|| {
        let catalog = catalog_snapshot();
        let binding = effective_binding_name(event, settings);
        catalog
            .iter()
            .find(|entry| entry.name == binding)
            .map(|entry| entry.path.clone())
    });
    let mut command = Command::new(PLAYER_PROGRAM);
    match resolved {
        Some(file) => {
            // File playback — the catalog vouched for this file, so no
            // theme-lookup miss can silence it.
            command.arg("-f").arg(&file);
        }
        None => {
            // No theme files on disk: the legacy event-id request (silent
            // on incomplete themes, but the only voice a file-less
            // desktop could ever have).
            command
                .arg("-i")
                .arg(event.event_id())
                .arg("-d")
                .arg(format!("{}: {}", crate::APP_NAME, event.description()));
        }
    }
    if volume != 0.0 {
        command.arg("-V").arg(format!("{volume:.1}"));
    }
    let _ = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// Post one desktop notification through notify-send, gated by the
/// island's notification switch. `summary` names the app's moment, `body`
/// names the section that finished — both already localised by the caller.
pub fn notify(summary: &str, body: &str, settings: &Settings) {
    if !settings.sound_notify_enabled || !notifier_available() {
        return;
    }
    let _ = Command::new(NOTIFY_PROGRAM)
        .arg("-a")
        .arg(crate::APP_NAME)
        .arg(summary)
        .arg(body)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

/// A finished background job, the one-call form. With the notify bridge
/// OFF this is the plain shape: the completion sound (gated by the
/// completion switch). With the bridge ON the notification OWNS the
/// moment: one toast plus the NOTIFY event's own choosable sound — never
/// a stack of two sounds on one event.
pub fn announce_done(event: SoundEvent, summary: &str, body: &str, settings: &Settings) {
    if !event.is_completion() {
        return;
    }
    if settings.sound_notify_enabled {
        notify(summary, body, settings);
        play(SoundEvent::Notify, settings);
    } else {
        play(event, settings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_percent_maps_to_canberra_db() {
        assert_eq!(volume_db(0), None);
        assert_eq!(volume_db(100), Some(0.0));
        assert_eq!(volume_db(50), Some(-15.0));
        assert_eq!(volume_db(25), Some(-22.5));
        // Out-of-range values cannot panic the mapping.
        assert_eq!(volume_db(250), Some(0.0));
    }

    #[test]
    fn every_event_names_a_freedesktop_theme_id() {
        for event in ALL_EVENTS {
            let id = event.event_id();
            assert!(
                [
                    "button-pressed",
                    "button-toggle-on",
                    "button-toggle-off",
                    "complete-copy",
                    "software-update-available",
                    "message-new-instant"
                ]
                .contains(&id),
                "unknown theme id {id}"
            );
            assert!(!event.description().is_empty());
            assert!(!event.event_key().is_empty());
            assert_eq!(
                ALL_EVENTS
                    .iter()
                    .filter(|e| e.event_key() == event.event_key())
                    .count(),
                1
            );
        }
    }

    #[test]
    fn click_family_and_completion_family_partition_the_events() {
        for event in [
            SoundEvent::Click,
            SoundEvent::ToggleOn,
            SoundEvent::ToggleOff,
        ] {
            assert!(event.is_click());
            assert!(!event.is_completion());
            assert!(!event.is_notify());
        }
        for event in [SoundEvent::UpdateInstalled, SoundEvent::UpdateAvailable] {
            assert!(event.is_completion());
            assert!(!event.is_click());
            assert!(!event.is_notify());
        }
        // The notification event is its own family — the notify bridge's
        // switch, never the completion switch.
        assert!(SoundEvent::Notify.is_notify());
        assert!(!SoundEvent::Notify.is_completion());
        assert!(!SoundEvent::Notify.is_click());
    }

    #[test]
    fn play_respects_the_category_switches_by_inspection() {
        // play()/force_play() spawn real processes; the gating logic is
        // the pure prefix this test pins: the click/completion/notify
        // split and the mute-at-zero volume mapping above carry the
        // contract, and the contract batteries pin the source shape (the
        // switches are read, volume 0 returns before the spawn).
        let mut settings = Settings::default();
        // The click family ships OFF (the reference's own default); the
        // completions and the notify bridge stay ON.
        assert!(!settings.sound_click_enabled);
        assert!(settings.sound_completion_enabled);
        assert!(settings.sound_notify_enabled);
        settings.sound_volume_percent = 0;
        assert_eq!(volume_db(settings.sound_volume_percent), None);
    }

    #[test]
    fn custom_file_bindings_play_verbatim() {
        // The «کاستوم» pick — an absolute path to a real file is the
        // event's custom binding; a missing file or a bare catalog name
        // is not.
        let mut settings = Settings::default();
        assert_eq!(custom_file_binding(SoundEvent::Click, &settings), None);
        settings
            .sound_event_sounds
            .insert("click".to_string(), "bell".to_string());
        assert_eq!(custom_file_binding(SoundEvent::Click, &settings), None);
        let file = std::env::temp_dir().join("starter_v020_custom_sound.wav");
        std::fs::write(&file, b"v0.2.0 custom sound stub").expect("temp file");
        let stored = file.to_string_lossy().to_string();
        settings
            .sound_event_sounds
            .insert("click".to_string(), stored);
        assert_eq!(custom_file_binding(SoundEvent::Click, &settings), Some(file));
        // One event's custom file never leaks into another event.
        assert_eq!(custom_file_binding(SoundEvent::Notify, &settings), None);
        let _ = std::fs::remove_file(std::env::temp_dir().join("starter_v020_custom_sound.wav"));
    }

    #[test]
    fn per_event_volume_scales_the_master_slider() {
        let mut settings = Settings::default();
        settings.sound_volume_percent = 60;
        // Missing per-event volume means 100 — the master slider alone.
        assert_eq!(effective_volume_percent(SoundEvent::Click, &settings), 60);
        settings
            .sound_event_volumes
            .insert("click".to_string(), 50);
        assert_eq!(effective_volume_percent(SoundEvent::Click, &settings), 30);
        // A per-event zero is a hard mute for that one event.
        settings
            .sound_event_volumes
            .insert("click".to_string(), 0);
        assert_eq!(effective_volume_percent(SoundEvent::Click, &settings), 0);
        // Other events keep the master level untouched.
        assert_eq!(effective_volume_percent(SoundEvent::Notify, &settings), 60);
    }

    #[test]
    fn effective_binding_prefers_the_stored_choice_then_falls_back() {
        // The catalog on THIS machine may be empty (a CI container) or
        // full (a desktop) — both must resolve without panicking, and a
        // stored binding must always survive verbatim when the catalog
        // cannot vet it (the empty-catalog branch).
        let settings = Settings::default();
        let resolved = effective_binding_name(SoundEvent::UpdateAvailable, &settings);
        assert!(!resolved.is_empty());
        let mut bound = Settings::default();
        bound
            .sound_event_sounds
            .insert("update-available".to_string(), "some-theme-sound".to_string());
        let catalog = catalog_snapshot();
        if catalog.is_empty() {
            assert_eq!(
                effective_binding_name(SoundEvent::UpdateAvailable, &bound),
                "some-theme-sound"
            );
        } else {
            // A non-empty catalog always resolves to a name it carries.
            let name = effective_binding_name(SoundEvent::UpdateAvailable, &bound);
            assert!(
                catalog.iter().any(|entry| entry.name == name),
                "resolved {name} must exist in the catalog"
            );
        }
    }

    #[test]
    fn catalog_entries_carry_a_playable_extension() {
        for entry in catalog_snapshot().iter() {
            let extension = entry
                .path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();
            assert!(
                CATALOG_EXTENSIONS.contains(&extension.as_str()),
                "{} carries an unplayable extension",
                entry.path.display()
            );
            assert!(!entry.name.is_empty());
        }
    }
}
