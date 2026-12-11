#![allow(non_snake_case)]
// v0.9.107: the Windows GUI subsystem — without this a release
// sakura-netscope-gui.exe on Windows opens with a stray console window
// glued to the borderless Sakura window. Debug builds keep the console
// (panics and tracing stay readable during development); every other
// platform ignores the attribute.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Sakura NetScope — Dioxus Desktop GUI frontend (Blueprint §§4–10).
//!
//! This binary renders the two-column Sidebar/Island shell only. All product
//! logic comes from `sakura-netscope-core`. The launcher (`sakura-netscope`)
//! normally starts it; running it directly is equivalent to `--gui`.

// Shared core contracts are re-exported at the crate root so the frontend's
// `crate::model`, `crate::services`, … paths stay identical to the
// pre-split single-crate layout. The GUI never forks these modules.
pub use sakura_netscope_core::{
    i18n, model, pages, persistence, platform, search, services, shortcuts, theme,
};

mod app;
mod gui_assets;
mod ui;

use dioxus::prelude::*;

fn main() {
    // Internal child modes (SSH terminal / privileged service actions) are
    // handled before any UI initialises; they are plain-text, TTY-attached.
    let args: Vec<String> = std::env::args().skip(1).collect();
    match sakura_netscope_core::childmode::run_if_internal(&args) {
        Ok(true) => return,
        Ok(false) => {}
        Err(error) => {
            eprintln!("Sakura NetScope: {error:#}");
            std::process::exit(2);
        }
    }
    // v0.7.0 (Blueprint 4.1.0 §21.9): the GUI bootstrap Requirements screen
    // the launcher dispatches when there is no controlling TTY and the GUI
    // runtime passes. Every other flag belongs to the launcher.
    let requirements_mode = args.iter().any(|arg| arg == "--requirements");
    if !args.is_empty() && !requirements_mode {
        eprintln!(
            "Sakura NetScope GUI: unknown option '{}'. Use the launcher (sakura-netscope) for --gui/--tui and non-interactive commands; try --help there.",
            args[0]
        );
        std::process::exit(2);
    }

    // Configure GTK before its first display/window initialisation. In a Wayland
    // session this prefers native Wayland and retains X11 as a fallback; explicit
    // user GDK_BACKEND settings are never overridden.
    platform::configure_display_backend();

    // v0.8.0: the window identity adapter. GTK3 derives the Wayland `app_id`
    // and the X11 `WM_CLASS` instance from `g_get_prgname()` (verified against
    // gdkwindow-wayland.c in gtk-3-24: `app_id = g_get_prgname ()`), which
    // otherwise defaults to the executable name. Setting it to the canonical
    // product identity makes docks and taskbars group the GUI window under
    // `sakura-netscope.desktop` (StartupWMClass match) — the same icon the
    // terminal-spawned TUI window now carries through its own class flags.
    #[cfg(target_os = "linux")]
    glib::set_prgname(Some(platform::APP_WINDOW_IDENTITY));

    // Read appearance/window preferences before GTK creates the first native window.
    let paths = persistence::AppPaths::discover();
    // First run honours the system locale (a Persian system starts in Persian).
    let mut settings = paths
        .load_settings()
        .unwrap_or_else(|_| model::Settings::default_for_system());

    // v0.9.7 (Blueprint 4.2.0 §21.10): interface switches are restarts —
    // there is no pending handoff record to consume. A fresh start always
    // opens the home screen; theme, appearance and language arrive through
    // the shared settings file.

    // v0.9.81: the proxy-prefix bridge — an older config that only has the
    // bare `proxy_url` (the retired compose grid or the TUI's own field)
    // imports as one "Default" prefix, and a saved default prefix always
    // mirrors its endpoint back into `proxy_url` (the dashboard's
    // NetScope-proxy rows, the monitoring tests and the speed-test proxy
    // all read that one field). The import persists immediately so the
    // chips survive the next launch.
    if settings.import_bare_proxy_url_as_prefix() {
        settings.apply_default_proxy_prefix();
        let _ = paths.save_settings(&settings);
    } else {
        settings.apply_default_proxy_prefix();
    }

    settings.validate();
    // v0.4.3: "system" mode follows the desktop's light/dark preference, so
    // even the very first frame (window background) already matches it.
    let system_preference = platform::system_preferred_appearance();
    let appearance = theme::resolve_appearance_mode(&settings.appearance, system_preference);
    let tokens = theme::resolve_theme(&settings.theme, appearance);
    let background = parse_hex_rgb(&tokens.canvas).unwrap_or((27, 25, 38));
    // v0.4.0: the native window title follows the UI language so the taskbar
    // entry reads Persian on a Persian interface.
    let window_title = match i18n::Language::from_code(&settings.language) {
        i18n::Language::Fa => i18n::texts(i18n::Language::Fa).window_title,
        i18n::Language::En => i18n::texts(i18n::Language::En).window_title,
    };

    // v0.9.34: the chrome is always the built-in Sakura one — the window
    // stays borderless on the platforms that can provide Sakura's own
    // controls and borderless resizing (Settings::validate forces the
    // same policy onto every loaded config); everywhere else the native
    // frame is kept.
    let decorations = settings.use_native_title_bars
        || !sakura_netscope_core::platform::custom_window_controls_supported();

    // Application icon (v0.9.12): ONE icon — `assets/icon.png` (embedded at
    // build time by the core script, or a portable copy next to the
    // executable) — for the window, the taskbar, the desktop entry and the
    // AppImage alike. It is set once here and never swaps with the
    // light/dark mode.
    let app_icon = gui_assets::load_app_icon();

    // v0.5.3: nothing is written to the desktop environment automatically.
    // The .desktop entry / icon / desktop shortcut / AppImage copy all live
    // behind the explicit Install button on the About page, and the Uninstall
    // page reverses exactly what was created there.

    let window = dioxus::desktop::tao::window::WindowBuilder::new()
        .with_title(window_title)
        .with_inner_size(dioxus::desktop::tao::dpi::LogicalSize::new(1240.0, 820.0))
        // Keep the minimum small enough for laptop tiling and short work areas.
        .with_min_inner_size(dioxus::desktop::tao::dpi::LogicalSize::new(700.0, 460.0))
        .with_resizable(true)
        .with_decorations(decorations)
        // v0.9.9: the window starts HIDDEN. The GTK window used to flash its
        // default white surface for ~250 ms before the WebView rendered the
        // themed canvas. The `RevealWindow` component (app/mod.rs) — mounted
        // by both startup roots — shows the window once the first themed
        // frame has been painted, so the app appears already styled.
        .with_visible(false);
    let window = match app_icon {
        Some(icon) => window.with_window_icon(Some(icon)),
        None => window,
    };

    let config = dioxus::desktop::Config::new()
        // Framework-generated Window/Edit/Help menus are never part of Sakura UI.
        .with_menu(None)
        .with_window(window)
        .with_background_color((background.0, background.1, background.2, 255))
        // Dioxus 0.7.10's default workaround forces GDK_BACKEND=x11 on Linux
        // Wayland sessions. Disable that workaround so our Wayland-first GTK
        // preference (and any explicit user backend choice) remains effective.
        .with_disable_dma_buf_on_wayland(false);

    // §21.9: the bootstrap Requirements screen mounts instead of the product
    // shell; completing it transitions into the ordinary application.
    let root = if requirements_mode {
        app::RequirementsRoot as fn() -> Element
    } else {
        app::App as fn() -> Element
    };
    LaunchBuilder::new().with_cfg(config).launch(root);
}

fn parse_hex_rgb(value: &str) -> Option<(u8, u8, u8)> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    Some((
        u8::from_str_radix(&hex[0..2], 16).ok()?,
        u8::from_str_radix(&hex[2..4], 16).ok()?,
        u8::from_str_radix(&hex[4..6], 16).ok()?,
    ))
}
