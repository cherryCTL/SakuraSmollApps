//! GUI frontend contract tests — source-structure regression locks for the
//! Dioxus shell (hosted in the Core test suite so they run without linking
//! the Dioxus/WebView runtime; the shared Core contracts live in
//! family_contracts.rs).

const CORE_SEARCH: &str = include_str!("../src/search.rs");
const CORE_CHILDMODE: &str = include_str!("../src/childmode.rs");
const CORE_BUILD: &str = include_str!("../build.rs");
const GUI_ASSETS: &str = include_str!("../../netscope-gui/src/gui_assets.rs");

#[cfg(target_os = "linux")]
#[test]
fn linux_desktop_startup_prefers_wayland_and_keeps_x11_fallback() {
    let main_source = include_str!("../../netscope-gui/src/main.rs");
    let platform_source = include_str!("../../netscope-core/src/platform/mod.rs");
    assert!(main_source.contains("platform::configure_display_backend()"));
    assert!(
        main_source
            .find("platform::configure_display_backend()")
            .unwrap()
            < main_source.find("LaunchBuilder").unwrap()
    );
    assert!(main_source.contains("with_disable_dma_buf_on_wayland(false)"));
    assert!(platform_source.contains("wayland,x11"));
    assert!(!main_source.contains("set_var(\"GDK_BACKEND\", \"x11\""));
    assert!(sakura_netscope_core::platform::preferred_gdk_backend_override(None, true).is_some());
    assert_eq!(
        sakura_netscope_core::platform::preferred_gdk_backend_override(Some("x11"), true),
        None
    );
}
#[test]
fn appearance_colour_scheme_is_owned_by_the_central_theme_snapshot() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    assert!(app_source.contains("--color-scheme:{}"));
    assert!(css_source.contains("color-scheme: var(--color-scheme, dark)"));
}
#[test]
fn wide_shell_uses_navigation_for_page_identity_and_compact_shell_uses_toolbar_title() {
    let css = include_str!("../../../assets/main.css");
    assert!(css.contains(".top-toolbar { display: none;"));
    assert!(css.contains("@media (max-width: 880px) {\n  .top-toolbar { display: flex; }"));
    assert!(css.contains(".page-toolbar-title { display: none;"));
    assert!(
        css.contains(".custom-window-controls-enabled .page-toolbar-title { display: block; }")
    );
    assert!(!css.contains(
        ".custom-window-controls-enabled .nav-item.active span:not(.nav-glyph) { display: none; }"
    ));
    assert!(css.contains(".nav-item { justify-content: flex-start; text-align: start; }"));
}

#[test]
fn global_shortcut_dispatcher_uses_webview_capture_and_respects_editable_fields() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    assert!(app_source.contains("document::eval("));
    assert!(app_source.contains("window.addEventListener(\"keydown\""));
    assert!(app_source.contains("target.closest(editableSelector)"));
    assert!(app_source.contains("event.isComposing"));
    assert!(app_source.contains("reservedEditingKeys"));
    assert!(app_source.contains("binding.textInputAllowed"));
    assert!(!app_source.contains("onkeydown: on_global_keydown"));
    // v0.4.2: only Ctrl+F belongs to the Search overlay; Settings uses Ctrl+,
    let registry = sakura_netscope_core::shortcuts::app_shortcuts();
    assert!(
        registry
            .iter()
            .any(|binding| binding.id == "open-search" && binding.browser_code == "KeyF")
    );
    assert!(
        !registry.iter().any(|binding| binding.action
            == sakura_netscope_core::shortcuts::ShortcutAction::OpenSearch
            && binding.browser_code == "KeyS"),
        "Ctrl+S must no longer open the Search overlay"
    );
    assert!(
        registry
            .iter()
            .any(|binding| binding.id == "open-settings" && binding.browser_code == "Comma")
    );
}

#[test]
fn theme_and_appearance_use_named_mode_controls_and_themed_dropdowns() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let appearance_start = pages_source.find("fn AppearanceSettings(").unwrap();
    let appearance_end = pages_source[appearance_start..]
        .find("fn MonitoringSettings")
        .unwrap()
        + appearance_start;
    let appearance_source = &pages_source[appearance_start..appearance_end];
    assert!(appearance_source.contains("label { \"{t.theme_label}\" }"));
    assert!(appearance_source.contains("label { \"{t.mode_label}\" }"));
    // v0.3.5: the UI language selector lives in the same island as the fonts.
    assert!(appearance_source.contains("label { \"{t.language_label}\" }"));
    // Native <select> popups ignore the active theme on WebKitGTK, so every
    // dropdown — including these two — must render through SakuraSelect.
    assert!(appearance_source.contains("SakuraSelect {"));
    assert!(!appearance_source.contains("select-input"));
    assert!(css_source.contains(".sakura-select-trigger"));
    assert!(css_source.contains(".sakura-select-option.active"));
}

#[test]
fn dioxus_default_menu_bar_is_explicitly_disabled() {
    let main_source = include_str!("../../netscope-gui/src/main.rs");
    assert!(main_source.contains(".with_menu(None)"));
}

/// Contract test for the v0.3.2 desktop-test fixes: linear quality bars,
/// hidden-while-running refresh, single-row settings, no installer, no
/// banner, deduplicated region titles and the fully removed rainbow controls.
#[test]
fn v032_desktop_fixes_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let css_source = include_str!("../../../assets/main.css");
    let services_source = include_str!("../../netscope-core/src/services/mod.rs");

    let cli_source = include_str!("../../netscope-core/src/cli.rs");
    // Linear quality bar instead of the dot trail.
    assert!(components_source.contains("quality-track"));
    assert!(components_source.contains("quality-fill"));
    assert!(css_source.contains(".quality-fill.ok"));
    assert!(!css_source.contains(".trail-dot"));

    // Refresh is rendered only while paused and is labelled from the i18n
    // catalogue (v0.3.5) — English still reads "Refresh".
    assert!(pages_source.contains("if snapshot.paused {"));
    assert!(pages_source.contains("label: t.refresh.to_string()"));
    assert!(!pages_source.contains("refresh now"));

    // No global theme-changed banner classes remain.
    assert!(!css_source.contains(".app-notice"));
    assert!(!css_source.contains(".toast-message"));

    // Settings categories occupy one row.
    assert!(css_source.contains(".settings-categories { display: flex; flex-wrap: nowrap"));

    // Install mode is gone from the service tree and the CLI.
    assert!(!services_source.contains("installer"));
    assert!(!cli_source.contains("--demo"));
    assert!(!cli_source.contains("--uninstall"));

    // Region island titles are deduplicated and use "local" wording.
    // v0.3.4: "International internet" was renamed to "International network";
    // v0.3.5 moved all titles into the i18n catalogue (English unchanged).
    assert!(pages_source.contains("title: t.international_network.to_string()"));
    assert!(pages_source.contains("title: t.local_network.to_string()"));
    assert!(
        sakura_netscope_core::i18n::texts(sakura_netscope_core::i18n::Language::En)
            .international_network
            .eq("International network")
    );
    assert!(!pages_source.contains("\"Inside network\""));
    assert!(!pages_source.contains("\"International internet\""));
    // The old duplicated summary blocks are gone from the dashboard islands:
    // the subtitle now lives in the island title, not inside region-summary.
    assert!(!pages_source.contains("small { \"International internet\" }"));
    assert!(!pages_source.contains("\"Domestic connectivity\""));

    // v0.3.3: the rainbow control mode is removed entirely — no keyframes,
    // no hue-rotate, no rainbow-controls class anywhere.
    assert!(!css_source.contains("rainbow-control"));
    assert!(!css_source.contains("hue-rotate"));
    assert!(!css_source.contains("rainbow-controls"));
    assert!(!pages_source.contains("rainbow_window_controls"));
}

#[test]
fn v034_desktop_fixes_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let main_source = include_str!("../../netscope-gui/src/main.rs");
    let shortcuts_source = include_str!("../../netscope-core/src/shortcuts.rs");
    let environment_source = include_str!("../../netscope-core/src/services/environment.rs");

    // Build-time icon embedding from assets/icon* (owned by the Core build
    // script since the multi-frontend split), with runtime fallback next to
    // the executable and the system default when neither exists.
    assert!(CORE_BUILD.contains("embedded_app_icon"));
    assert!(CORE_BUILD.contains("icon.png"));
    assert!(CORE_BUILD.contains("icon.ico"));
    assert!(main_source.contains("load_app_icon"));
    assert!(main_source.contains("with_window_icon"));

    // The dashboard metric-cards panel is gone; the paused indicator carries
    // the last-update stamp instead.
    assert!(!css_source.contains(".metrics-panel"));
    assert!(!css_source.contains(".metrics-grid"));
    assert!(pages_source.contains("paused_note(&t.ago(elapsed)"));
    assert!(
        sakura_netscope_core::i18n::texts(sakura_netscope_core::i18n::Language::En)
            .paused_prefix
            .contains("paused ~ last updated")
    );
    assert!(!pages_source.contains("\"LAST UPDATE\""));
    assert!(!pages_source.contains("\"UNREACHABLE\""));

    // Network environment island: grouped, with the sampled-at stamp in the
    // island heading. (v0.3.4 shipped three tile bands; v0.3.6 replaced them
    // with the four-column list asserted in v036_desktop_fixes_hold.)
    assert!(pages_source.contains("title: t.network_environment.to_string()"));
    assert!(pages_source.contains("{t.sampled_at} {sampled}"));

    // Keyboard shortcut registry carries the v0.3.4 additions. (v0.4.2 moved
    // the digit row onto sidebar items only and retired Ctrl+S.)
    for marker in [
        "pause-toggle",
        "refresh-data-f5",
        "refresh-data-ctrl",
        "navigate-page-{digit}",
        "open-diagnostics",
        "open-glossary",
        "open-shortcuts-page",
        "open-search",
        "escape",
        "list-up",
        "list-down",
        "open-selected",
        "copy-row-address",
        "open-row-menu",
        "open-row-menu-key",
    ] {
        assert!(shortcuts_source.contains(marker), "missing {marker}");
    }
    assert!(app_source.contains("speed_cancel"));
    assert!(app_source.contains("push_page_request"));

    // Environment detection improvements: physical-interface preference,
    // tunnel state, system-proxy endpoint and KDE proxy support.
    assert!(environment_source.contains("parse_default_route"));
    assert!(environment_source.contains("active_tunnel_interface"));
    assert!(environment_source.contains("read_kde_proxy"));
    assert!(environment_source.contains("system_proxy_endpoint"));
    assert!(environment_source.contains("vpn_state"));

    // v0.3.6 replaced the per-page filter boxes with the global Search
    // overlay; keyboard navigation itself stays.
    assert!(css_source.contains(".context-menu.keyboard"));
    assert!(css_source.contains(".provider-row.clickable.keyboard-selected"));
}

#[test]
fn v036_desktop_fixes_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let main_source = include_str!("../../netscope-gui/src/main.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let search_source = include_str!("../../netscope-gui/src/ui/search.rs");
    let settings_source = include_str!("../../netscope-core/src/model/settings.rs");
    let shortcuts_source = include_str!("../../netscope-core/src/shortcuts.rs");

    // v0.5.3: the finding menu (formerly the Search overlay / spotlight)
    // replaces every per-page filter box: Ctrl+F opens it, Esc closes it
    // first, Enter activates a result.
    assert!(search_source.contains("pub fn FindingMenu"));
    assert!(CORE_SEARCH.contains("pub fn build_search_entries"));
    assert!(search_source.contains("data-finding-input"));
    assert!(app_source.contains("\"open-search\" =>"));
    assert!(app_source.contains("FindingMenu {"));
    assert!(app_source.contains("search_open_for_listener.set(false)"));
    assert!(css_source.contains(".finding-card"));
    assert!(css_source.contains(".finding-row.selected"));
    assert!(!pages_source.contains("filter-box"));
    assert!(!app_source.contains("data-filter-input"));
    assert!(!css_source.contains(".filter-box"));

    // The searchable index covers pages, providers, mirrors, processes and
    // glossary terms; privacy mode keeps hosts and process names out.
    assert!(CORE_SEARCH.contains("SearchKind::Page"));
    assert!(CORE_SEARCH.contains("SearchKind::Target"));
    assert!(CORE_SEARCH.contains("SearchKind::Mirror"));
    assert!(CORE_SEARCH.contains("SearchKind::Process"));
    assert!(CORE_SEARCH.contains("settings.privacy_mode"));

    // SelectRow rides the shortcut bus: the overlay navigates first, then the
    // page selects and scrolls to the row.
    assert!(shortcuts_source.contains("SelectRow(String)"));
    assert!(app_source.contains("ShortcutRequest::SelectRow"));
    assert!(pages_source.contains("ShortcutRequest::SelectRow(name)"));

    // Network environment: one four-column list (network / addresses /
    // performance / proxy) with label → value rows, no tile islands.
    assert!(css_source.contains(".env-columns"));
    assert!(css_source.contains(".env-pair"));
    assert!(css_source.contains(".env-column-head"));
    assert!(!css_source.contains(".environment-bands"));
    assert!(!css_source.contains(".env-tile"));
    assert!(pages_source.contains("{t.col_network}"));
    assert!(pages_source.contains("{t.col_addresses}"));
    assert!(pages_source.contains("{t.col_performance}"));
    assert!(pages_source.contains("{t.col_proxy}"));
    assert!(pages_source.contains("fn EnvValueRow"));
    assert!(pages_source.contains("t.tile_gateway_rtt"));

    // v0.9.34: the chrome is ALWAYS the built-in Sakura one — the
    // native-title preference retired with its Settings rows. The fields
    // survive for schema compatibility but Settings::validate forces the
    // built-in borderless policy onto every loaded/saved config, the
    // decorations are decided once at startup (main.rs), and the Sakura
    // chrome (the sakura island's blossoms + resize edges) mounts wherever the platform
    // can host it.
    assert!(settings_source.contains("pub use_native_title_bars: bool"));
    assert!(settings_source.contains("use_native_title_bars: false"));
    assert!(settings_source.contains("self.use_native_title_bars = false;"));
    assert!(settings_source.contains("self.custom_window_controls = true;"));
    assert!(main_source.contains("let decorations = settings.use_native_title_bars"));
    assert!(main_source.contains(".with_decorations(decorations)"));
    assert!(!app_source.contains("set_decorations(next.use_native_title_bars)"));
    assert!(!app_source.contains("set_decorations(!next.use_native_title_bars)"));
    assert!(app_source.contains("if borderless_window { WindowResizeHandles {} }"));
    assert!(!pages_source.contains("t.use_native_title_bars"));
    assert!(!pages_source.contains("next.use_native_title_bars=value"));
    assert!(!pages_source.contains("next.custom_window_controls=value"));

    // The brand row doubles as the window drag handle for the borderless
    // chrome, without swallowing clicks on the control buttons.
    assert!(shell_source.contains("drag_window()"));
    assert!(
        shell_source.contains("onmousedown: move |event: MouseEvent| event.stop_propagation()")
    );
}

#[test]
fn v035_desktop_fixes_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let traffic_source = include_str!("../../netscope-core/src/services/traffic.rs");
    let settings_source = include_str!("../../netscope-core/src/model/settings.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");

    // Traffic Watch collector bug: the protocol filter must compare in the
    // same case parse_ss_line produces, or every row was dropped and the page
    // stayed permanently empty.
    assert!(traffic_source.contains("row.protocol == \"TCP\" || row.protocol == \"UDP\""));
    assert!(!traffic_source.contains("row.protocol == \"tcp\" || row.protocol == \"udp\""));

    // The stylesheet is compiled into the binary, so a plain release build is
    // fully themed with no external asset files. v0.4.0: bundled custom fonts
    // are prepended as @font-face rules before the main stylesheet.
    assert!(app_source.contains("assets/main.css"));
    assert!(app_source.contains("font_face_css()"));
    assert!(app_source.contains("document::Style { {stylesheet} }"));
    assert!(app_source.contains("document::Title"));
    assert!(!app_source.contains("document::Link"));

    // RTL rendering: the stylesheet must neutralise letter-spacing (which
    // breaks Persian letter joining) and isolate technical values.
    assert!(css_source.contains("[dir=\"rtl\"] * { letter-spacing: 0 !important; }"));
    assert!(css_source.contains("unicode-bidi: plaintext"));

    // Language setting persists and defaults to English.
    assert!(settings_source.contains("pub language: String"));
    assert!(settings_source.contains("\"en\" | \"fa\""));

    // i18n: both languages cover the same catalogue and Persian flips RTL.
    assert!(i18n_source.contains("pub const EN: Texts"));
    assert!(i18n_source.contains("pub const FA: Texts"));
    assert!(i18n_source.contains("pub fn texts(language: Language)"));
    assert!(i18n_source.contains("Vazirmatn"));
    assert!(app_source.contains("\"dir\": \"{direction}\""));

    // Traffic page declutter: no route legend, no header copy, buttons sit in
    // the island heading, and the auto-sampling pause is wired.
    assert!(!pages_source.contains("Route legend"));
    assert!(!pages_source.contains("APPLICATION ROUTE INVENTORY"));
    assert!(pages_source.contains("island-heading-actions"));
    assert!(app_source.contains("traffic_paused"));
    assert!(pages_source.contains("on_toggle_pause: EventHandler<()>"));

    // Speed test: Stop button, result block inside the region island, the
    // report island and the WORKING note are gone.
    assert!(pages_source.contains("on_cancel: EventHandler<()>"));
    assert!(pages_source.contains("speed-result-block"));
    assert!(!pages_source.contains("Test report"));
    assert!(!pages_source.contains("WORKING skips unsupported"));
    assert!(pages_source.contains("fn EndpointCard"));

    // Current mirrors: dashboard card system + distro identity beside the
    // title + no description copy.
    assert!(pages_source.contains("fn CurrentMirrorCard"));
    assert!(pages_source.contains("{system_scan.identity.name} ~ {system_scan.identity.arch}"));
    assert!(!pages_source.contains("The package mirrors this distro is currently using"));

    // SSH: one Connect island, one Sessions & devices island, advanced dialog.
    assert!(pages_source.contains("advanced_open"));
    assert!(pages_source.contains("t.advanced_settings.to_string()"));
    assert!(pages_source.contains("t.sessions_devices.to_string()"));
    assert!(!pages_source.contains("Client · Agent"));

    // NetScope proxy: the v0.9.81→v0.9.82 saved-prefix system — the
    // compose grid retired, the Add-prefix dialog + chips in; the
    // right-click menu retired with v0.9.82 (a chip CLICK opens the
    // edit dialog).
    assert!(pages_source.contains("proxy-prefix-chips"));
    assert!(pages_source.contains("proxy_prefix_make_default"));
    assert!(pages_source.contains("apply_default_proxy_prefix"));
    assert!(pages_source.contains("vpn-state-pill"));
    assert!(!pages_source.contains("proxy-compose-grid"));
    assert!(!pages_source.contains("fn split_proxy_url"));
    assert!(css_source.contains(".proxy-chip"));
    assert!(css_source.contains(".vpn-state-pill"));

    // About: entry buttons above the Info island, two-column diagnostics.
    assert!(css_source.contains(".diag-tools"));
    assert!(!pages_source.contains("glossary-bottom"));
}

#[test]
fn speedtest_endpoint_health_survives_the_reference_file_format() {
    use sakura_netscope_core::services::speedtest::{
        EndpointLists, SpeedTestHealth, SpeedTestPaths,
    };
    let dir = tempfile::tempdir().unwrap();
    let paths = SpeedTestPaths::from_config_dir(dir.path());
    std::fs::write(
        &paths.health_file,
        "1|speed.cloudflare.com|ok|temp|0|9999999999|200|0|12345|short transfer|000|1|0|network error\n",
    )
    .unwrap();
    let health = SpeedTestHealth::load(&paths.health_file);
    let rows = health.summary(&EndpointLists::builtin());
    let cloudflare_down = rows
        .iter()
        .find(|row| row.host == "speed.cloudflare.com" && row.direction == "DOWNLOAD")
        .unwrap();
    assert_eq!(cloudflare_down.scope, "GLOBAL");
    assert_eq!(cloudflare_down.status, "OK");
    let cloudflare_up = rows
        .iter()
        .find(|row| row.host == "speed.cloudflare.com" && row.direction == "UPLOAD")
        .unwrap();
    assert_eq!(cloudflare_up.status, "COOLING DOWN");
    // Every row shows a concrete state after a load.
    assert!(rows.iter().all(|row| !row.status.is_empty()));
    assert_eq!(rows.len(), 8 + 3 + 30 + 26);
}

#[test]
fn traffic_route_classes_cover_the_reference_classifications() {
    use sakura_netscope_core::model::{RouteClass, TrafficCounts};
    let labels: Vec<&str> = [
        RouteClass::Proxy,
        RouteClass::ProxyUpstream,
        RouteClass::Local,
        RouteClass::Tun,
        RouteClass::Bypass,
        RouteClass::Direct,
        RouteClass::Unknown,
    ]
    .iter()
    .map(|class| class.label())
    .collect();
    assert_eq!(
        labels,
        vec![
            "PROXY",
            "UPSTREAM PROXY",
            "LOCAL",
            "TUN",
            "BYPASS",
            "DIRECT",
            "UNKNOWN"
        ]
    );
    let counts = TrafficCounts::default();
    assert_eq!(
        (
            counts.total,
            counts.proxy,
            counts.tun,
            counts.bypass,
            counts.direct
        ),
        (0, 0, 0, 0, 0)
    );
}

#[test]
fn user_data_lives_in_the_sakurasuit_identity_tree() {
    let paths = sakura_netscope_core::persistence::AppPaths::discover();
    let text = paths.config_dir.display().to_string();
    assert!(text.contains("SakuraSuit"));
    assert!(text.contains("sakura_netscope"));
    assert!(!paths.settings_file.display().to_string().is_empty());
}

#[test]
fn v041_chrome_dropdown_and_style_fixes_hold() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let css_source = include_str!("../../../assets/main.css");
    let settings_source = include_str!("../../netscope-core/src/model/settings.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");

    // The bundled stylesheet renders exactly once: a prop-less component is
    // memoised by Dioxus, so App's per-second re-renders never rebuild the
    // head Style element (that attempt logged "Changing the props of `Style
    // {}` is not supported" on every monitor tick).
    assert!(app_source.contains("fn BundledStylesheet()"));
    assert!(app_source.contains("BundledStylesheet {}"));
    // The Style element itself must not be rendered inline in App anymore.
    let app_body = app_source
        .split("fn BundledStylesheet()")
        .next()
        .unwrap_or_default();
    assert!(!app_body.contains("document::Style"));

    // v0.9.34: the built-in ⇄ native exclusivity is retired with the
    // chrome itself being always-built-in — validation forces the
    // built-in policy, and the Settings rows that toggled between the
    // modes are gone (see the v0934 test below).
    assert!(settings_source.contains("self.use_native_title_bars = false;"));
    assert!(settings_source.contains("self.custom_window_controls = true;"));
    assert!(!pages_source.contains("next.use_native_title_bars=value"));
    assert!(!pages_source.contains("next.custom_window_controls=value"));
    assert!(i18n_source.contains("built_in_controls_detail"));
    assert!(i18n_source.contains("\"Built-in window controls\""));
    assert!(i18n_source.contains("\"کنترل‌های داخلی پنجره\""));
    // v0.9.34: the built-in toggle row itself left the Settings page.
    assert!(!pages_source.contains("t.built_in_controls_detail"));
    assert!(
        !pages_source
            .contains("disabled: Some(!crate::platform::custom_window_controls_supported())")
    );

    // Dropdowns: islands stopped clipping children so option lists near the
    // bottom of an island stay visible; the heading keeps the rounded frame.
    assert!(css_source.contains(".island { min-width: 0; border: 1px solid color-mix(in srgb, var(--border) 25%, transparent); border-radius: var(--radius); background: var(--island); overflow: visible; }"));
    assert!(
        css_source
            .contains("border-radius: calc(var(--radius) - 1px) calc(var(--radius) - 1px) 0 0;")
    );
    // Dropdowns ALWAYS open downward (v0.9.23): the position-dependent
    // flip-up — which opened the list in different directions depending
    // on where the trigger was clicked — is gone, together with its
    // click-position guess.
    assert!(!css_source.contains(".sakura-select-list.flip-up"));
    assert!(!css_source.contains("select-drop-up"));
    assert!(!components_source.contains("flip_up"));
    assert!(!components_source.contains("client_coordinates()"));
}

#[test]
fn v053_shortcuts_install_and_dashboard_cleanup_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let main_source = include_str!("../../netscope-gui/src/main.rs");
    let shortcuts_source = include_str!("../../netscope-core/src/shortcuts.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let css_source = include_str!("../../../assets/main.css");
    let desktop_entry_source = include_str!("../../netscope-core/src/platform/desktop_entry.rs");
    let cleaner_source = include_str!("../../netscope-core/src/services/cleaner.rs");

    // ── Shortcuts: one registry, new chords, language-aware labels ──────
    // Privacy rides plain Ctrl+P; light/dark on Ctrl+↑ / Ctrl+↓; the theme
    // ring on Ctrl+← / Ctrl+→; language on Ctrl+L. All from the one
    // `app_shortcuts()` registry the listener and reference page share.
    assert!(shortcuts_source.contains("id: \"privacy-toggle\""));
    assert!(shortcuts_source.contains("\"Ctrl+P\""));
    assert!(shortcuts_source.contains("browser_code: \"ArrowLeft\""));
    assert!(shortcuts_source.contains("browser_code: \"ArrowRight\""));
    assert!(shortcuts_source.contains("browser_code: \"ArrowUp\""));
    assert!(shortcuts_source.contains("browser_code: \"ArrowDown\""));
    assert!(shortcuts_source.contains("id: \"language-toggle\""));
    assert!(shortcuts_source.contains("browser_code: \"KeyL\""));
    assert!(!shortcuts_source.contains("Ctrl+Shift+P"));
    assert!(!shortcuts_source.contains("BracketLeft"));
    assert!(!shortcuts_source.contains("BracketRight"));
    // Layout-independent labels are generated from the physical code.
    assert!(shortcuts_source.contains("pub fn display_label(&self, lang: Language) -> String"));
    assert!(shortcuts_source.contains("physical_key_glyph(self.browser_code, lang)"));
    assert!(
        i18n_source.contains("pub fn physical_key_glyph(code: &str, lang: Language) -> String")
    );
    assert!(i18n_source.contains("\"F\" => \"ب\""));
    assert!(i18n_source.contains("\"L\" => \"م\""));
    // The language toggle dispatches from the central handler.
    assert!(app_source.contains("\"language-toggle\" =>"));
    assert!(app_source.contains("next.language == \"fa\""));

    // ── Shortcuts page: islands only, no header / intro line ───────────
    assert!(!pages_source.contains("t.shortcuts_intro"));
    assert!(pages_source.contains("binding.display_label(lang)"));

    // ── Dashboard cleanup ───────────────────────────────────────────────
    // No "search and filter · Ctrl+F" chip, no responding counter, no
    // parentheses around the scan pill, providers are islands like sites.
    assert!(!pages_source.contains("search-hint-chip"));
    assert!(!pages_source.contains("region-count\", \"{t.responding_count"));
    assert!(pages_source.contains("\"{state_label}\""));
    assert!(!pages_source.contains("\"({state_label})\""));
    assert!(!pages_source.contains("show_label"));
    assert!(!pages_source.contains("section-label-group"));
    assert!(pages_source.contains("ScanToggle { running: settings.scan_global_providers"));
    assert!(pages_source.contains("ScanToggle { running: settings.scan_inside_providers"));

    // ── Settings cleanup ────────────────────────────────────────────────
    assert!(!pages_source.contains("t.appearance_note"));
    assert!(!pages_source.contains("settings-section-heading"));
    assert!(!pages_source.contains("scan-global-providers"));
    assert!(!pages_source.contains("scan-local-mirrors"));
    // v0.9.34: the native/built-in toggle rows (and their tooltips) left
    // the Settings page with the always-built-in chrome.
    assert!(!pages_source.contains("tooltip: Some(t.native_title_bars_detail)"));
    assert!(
        !pages_source
            .contains("tooltip: Some(if crate::platform::custom_window_controls_supported()")
    );
    assert!(pages_source.contains("if tooltip.is_none() { small { \"{detail}\" } }"));

    // ── Install flow: explicit, never automatic ─────────────────────────
    assert!(!main_source.contains("install_desktop_integration"));
    assert!(
        desktop_entry_source
            .contains("pub fn perform_install(options: InstallOptions) -> InstallOutcome")
    );
    assert!(desktop_entry_source.contains("pub struct InstallOptions"));
    assert!(desktop_entry_source.contains("pub enum HomeFolder"));
    assert!(desktop_entry_source.contains("desktop_shortcut_path"));
    assert!(
        pages_source
            .contains("on_install: EventHandler<crate::platform::desktop_entry::InstallOptions>")
    );
    assert!(pages_source.contains("install_open.set(true)"));
    assert!(app_source.contains("perform_install(options)"));
    // Uninstall reverses the install: desktop shortcut + home-folder copy
    // are cleanup targets.
    assert!(cleaner_source.contains("ITEM_DESKTOP_SHORTCUT"));
    assert!(cleaner_source.contains("ITEM_HOME_COPY"));
    assert!(i18n_source.contains("uninstall_item_desktop_shortcut"));

    // ── Spotlight → finding menu rename ─────────────────────────────────
    assert!(!css_source.contains("spotlight"));
    assert!(!pages_source.contains("spotlight"));
    assert!(!app_source.contains("spotlight"));
    assert!(css_source.contains(".finding-card"));
    assert!(css_source.contains(".finding-row.selected"));

    // ── Motion survived the release: the keyframes catalogue is intact ──
    for keyframe in [
        "glyph-breathe",
        "glyph-wobble",
        "live-pulse",
        "petal-sway",
        "select-drop",
        "setting-flash",
        "finding-in",
        "finding-fade",
        "uninstall-pop",
        "row-glow",
    ] {
        assert!(
            css_source.contains(&format!("@keyframes {keyframe}")),
            "missing {keyframe}"
        );
    }
    assert!(css_source.contains(".install-dialog"));
}

#[test]
fn v054_slide_and_glow_restored() {
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let search_source = include_str!("../../netscope-gui/src/ui/search.rs");
    let shortcuts_source = include_str!("../../netscope-core/src/shortcuts.rs");
    let scanner_source = include_str!("../../netscope-core/src/services/scanner.rs");
    let environment_source = include_str!("../../netscope-core/src/services/environment.rs");

    // ── Window-control row slides instead of snapping (v0.5.4 → v0.9.34) ─
    // The brand-row slide animation and the island-hidden visibility toggle
    // retired with the placement changes: v0.9.32 moved the controls to a
    // content-side overlay, v0.9.33 brought them back inside the sidebar's
    // chrome row, v0.9.34 parked them in the sakura niche, and the v0.9.34
    // follow-up gave them their final home — the floating sakura island at
    // the window's content-side top corner (an absolute overlay of the
    // app body), so mounting/unmounting it has no sidebar layout to
    // animate. What remains from v0.5.4 is the motion contract below (the
    // finding-menu glow).
    assert!(shell_source.contains("pub fn WindowControlsIsland("));
    assert!(!shell_source.contains("visible: bool"));

    // ── Finding menu glow ────────────────────────────────────────────────
    // The keyboard-selected overlay row glows while arrowing, and the row
    // the jump lands on glows after Enter — both restored after the
    // regression that left a flat background only.
    assert!(css_source.contains(".row-glow"));
    assert!(
        css_source.contains(".finding-row.selected { background: var(--selected); box-shadow:")
    );
    assert!(search_source.contains("row.classList.add('row-glow')"));
    assert!(search_source.contains("row.classList.remove('row-glow'), 1600"));

    // ── macOS support: BSD ping measures -W in milliseconds ─────────────
    // Without the macOS arm every probe timed out after ~2ms and the whole
    // dashboard read as unreachable on macOS.
    assert!(scanner_source.contains("#[cfg(target_os = \"macos\")]"));
    assert!(scanner_source.contains("&(timeout_secs * 1000).to_string()"));
    assert!(environment_source.contains("#[cfg(target_os = \"macos\")]"));
    assert!(environment_source.contains("\"-W\", \"2000\""));

    // ── Registry built once ──────────────────────────────────────────────
    // app_shortcuts() leaked its formatted Ctrl+digit labels on every call;
    // the registry is now cached behind a OnceLock.
    assert!(shortcuts_source.contains("OnceLock<Vec<ShortcutBinding>>"));
    assert!(shortcuts_source.contains("fn build_shortcut_registry()"));
}

#[test]
fn sakura_dropdown_value_and_options_are_centered() {
    let css = include_str!("../../../assets/main.css");
    assert!(css.contains(".sakura-select-value { position: absolute;"));
    assert!(css.contains("text-align: center; transform: translate(-50%, -50%)"));
    assert!(css.contains(
        ".sakura-select-option { display: flex; align-items: center; justify-content: center;"
    ));
    assert!(css.contains("text-align: center; cursor: pointer;"));
    assert!(css.contains("inset-inline-end: 10px"));
}

#[test]
fn ssh_service_actions_use_rust_child_mode_not_generated_shell_wrappers() {
    let ssh_source = include_str!("../../netscope-core/src/services/ssh.rs");
    let action_start = ssh_source
        .find("pub fn server_action_in_terminal(")
        .unwrap();
    let action_end = action_start
        + ssh_source[action_start..]
            .find("fn server_action_plan(")
            .unwrap();
    let launcher = &ssh_source[action_start..action_end];
    assert!(launcher.contains("launch_program_in_terminal"));
    assert!(!launcher.contains("run_in_terminal("));
    assert!(CORE_CHILDMODE.contains("--ssh-server-action"));
    assert!(ssh_source.contains("Command::new(\"sudo\")"));
    assert!(ssh_source.contains(".stdin(Stdio::inherit())"));
    assert!(ssh_source.contains(".stdout(Stdio::inherit())"));
    assert!(ssh_source.contains(".stderr(Stdio::inherit())"));
    assert!(ssh_source.contains("fn server_action_plan("));
}

#[test]
fn app_artwork_is_the_one_icon_everywhere() {
    let shell = include_str!("../../netscope-gui/src/ui/shell.rs");
    let platform_icon = include_str!("../src/platform/icon.rs");
    let core_build = include_str!("../build.rs");
    let gui_build = include_str!("../../netscope-gui/build.rs");
    let pages = include_str!("../../netscope-gui/src/ui/pages.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let main_source = include_str!("../../netscope-gui/src/main.rs");
    let css = include_str!("../../../assets/main.css");
    let icon = include_bytes!("../../../assets/icon.png");

    // v0.9.12: ONE icon — assets/icon.png is a valid PNG. (The retired
    // light/dark pair may still sit in a user tree extracted over an older
    // release — nothing reads it any more, so its presence is not asserted.)
    assert!(icon.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]));

    // Core: embeds the one icon; the appearance-aware resolver is gone.
    assert!(core_build.contains("app-icon.bin"));
    assert!(!core_build.contains("app-icon-light.bin"));
    assert!(!core_build.contains("app-icon-dark.bin"));
    assert!(platform_icon.contains("pub fn app_icon_bytes()"));
    assert!(!platform_icon.contains("app_icon_bytes_for_appearance"));

    // GUI: embeds the one brand icon, loads the one window icon once at
    // startup, and never swaps it with the appearance any more.
    assert!(gui_build.contains("brand-icon-data-uri.txt"));
    assert!(!gui_build.contains("brand-icon-light-data-uri.txt"));
    assert!(!gui_build.contains("brand-icon-dark-data-uri.txt"));
    assert!(GUI_ASSETS.contains("pub fn brand_icon_data_uri()"));
    assert!(GUI_ASSETS.contains("pub fn load_app_icon()"));
    assert!(main_source.contains("load_app_icon()"));
    assert!(!app_source.contains("set_window_icon"));

    // The sidebar footer keeps the product NAME only — the old image beside
    // it is gone.
    assert!(shell.contains("sidebar-footer-brand"));
    assert!(!shell.contains("brand-logo"));

    // About: the brand block (artwork left, large name right) sits above the
    // application version rows — fed by the ONE icon, no appearance prop.
    assert!(pages.contains("about-brand"));
    assert!(!pages.contains("appearance: crate::theme::Appearance"));
    assert!(css.contains(".about-brand {"));
    assert!(css.contains(".about-brand-icon {"));
}

#[test]
fn interactive_ssh_launch_uses_a_private_rust_child_mode_and_forces_tty() {
    let ssh_source = include_str!("../../netscope-core/src/services/ssh.rs");
    let platform_source = include_str!("../../netscope-core/src/platform/mod.rs");
    assert!(ssh_source.contains(".stdin(Stdio::inherit())"));
    assert!(ssh_source.contains(".stdout(Stdio::inherit())"));
    assert!(ssh_source.contains(".stderr(Stdio::inherit())"));
    assert!(ssh_source.contains("OsString::from(\"-tt\")"));
    assert!(CORE_CHILDMODE.contains("--ssh-terminal"));
    assert!(platform_source.contains("launch_program_in_terminal"));
    assert!(
        !ssh_source[ssh_source.find("pub fn connect_in_terminal(").unwrap()
            ..ssh_source
                .find("/// Run by the Rust CLI child process")
                .unwrap()]
            .contains("run_in_terminal(")
    );
}

/// v0.9.23 field report: the Setup controls (no divider lines, labels
/// above the dropdowns, Install and Start together, Start in the Install
/// colour), the island that owns the whole window, the bigger drag strip,
/// and the Traffic Watch proxy attribution.
/// v0.9.27: the controls live in a BOTTOM FOOTER — dropdowns bottom-left,
/// Install/Start bottom-right, pinned at every window size, and the
/// setup dropdowns open UPWARD (SakuraSelect::upward).
#[test]
fn v0923_setup_row_full_window_island_and_proxy_attribution_hold() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let traffic_source = include_str!("../../netscope-core/src/services/traffic.rs");
    let traffic_model = include_str!("../../netscope-core/src/model/traffic.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let tui_traffic = include_str!("../../netscope-tui/src/screens/traffic.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Setup: ONE footer at the island's bottom — dropdowns left,
    // buttons right ────────────────────────────────────────────────────
    // v0.9.23 merged the two rows; v0.9.27 pinned the merged row to the
    // island's bottom edge so a tall window can no longer strand the
    // controls mid-screen, and the labels still sit ABOVE the dropdowns.
    assert!(app_source.contains("div { class: \"setup-footer\""));
    assert!(app_source.contains("div { class: \"setup-footer-choices\""));
    assert!(!app_source.contains("setup-preferences"));
    assert!(!app_source.contains("setup-actions"));
    assert!(!app_source.contains("setup-controls"));
    assert!(!css_source.contains(".setup-preferences"));
    assert!(!css_source.contains(".setup-actions"));
    assert!(!css_source.contains(".setup-controls"));
    assert!(
        !css_source.contains(
            "border-top: 1px solid color-mix(in srgb, var(--border) 22%, transparent); }"
        )
    );
    assert!(css_source.contains(".setup-footer { display: flex; align-items: flex-end; flex-wrap: wrap; gap: 14px 22px; padding-top: 16px; margin-top: auto; }"));
    assert!(css_source.contains(
        ".setup-interface-choice { display: flex; flex-direction: column; align-items: flex-start; gap: 6px; }"
    ));
    // The island content is a flex column so the footer pins to the
    // bottom at every window size.
    assert!(css_source.contains(
        ".requirements-screen .island-content { flex: 1; display: flex; flex-direction: column; }"
    ));
    // The three setup dropdowns open UPWARD (options rise above the
    // trigger) and the upward list anchors to the trigger's bottom edge.
    assert!(app_source.matches("upward: true,").count() == 4);
    assert!(components_source.contains("pub fn SakuraSelect("));
    assert!(components_source.contains("upward: Option<bool>"));
    assert!(components_source.contains("\"sakura-select-list upward\""));
    assert!(
        css_source.contains(".sakura-select-list.upward { top: auto; bottom: calc(100% + 5px); }")
    );
    // Start wears the Install colour: no primary accent on either button
    // (v0.9.71 moved the setup install dialog into components.rs, so the
    // confirm action — now its ✓ icon button — left app/mod.rs entirely;
    // the file carries no `primary: true` any more).
    assert!(app_source.contains("disabled: Some(!start_gate_for_disabled.is_empty()),\n                                    primary: false,"));
    assert!(app_source.matches("primary: true").count() == 0);

    // ── The island owns the whole window ────────────────────────────────
    assert!(!css_source.contains("max-width: min(1240px, 100%)"));
    assert!(css_source.contains(
        ".requirements-screen { max-width: none; width: 100%; min-height: 100%; margin: 0;"
    ));
    assert!(css_source.contains(
        ".requirements-screen .island { flex: 1; display: flex; flex-direction: column; }"
    ));

    // ── The drag strip grew for a reliable grab ──────────────────────────
    assert!(css_source.contains(".content-drag-strip {\n  flex: none;\n  height: 28px;"));
    assert!(css_source.contains("width: 120px;\n  height: 7px;"));

    // ── Traffic Watch: proxy legs are attributed to the CLIENT ──────────
    // The listener scan, the reattribution and the duplicate-leg drop.
    // v0.9.26: the scan grew from relay-only to EVERY local listener
    // (`local_listeners`), so a provider's accepted legs are dropped even
    // when the relay verdict cannot be made (idle unknown VPN app).
    assert!(traffic_source.contains("fn local_listeners("));
    assert!(traffic_source.contains("fn classify_and_attribute("));
    assert!(traffic_source.contains("fn count_routes("));
    assert!(traffic_source.contains("pub fn is_proxy_engine("));
    assert!(traffic_model.contains("pub proxy_owner: Option<String>,"));
    assert!(traffic_model.contains("pub proxy_clients: Vec<String>,"));
    // v0.9.26: the engine variable became a `LocalListener` record —
    // the attribution names the listener's owning process.
    assert!(traffic_source.contains("connection.proxy_owner = Some(listener.process.clone());"));
    assert!(traffic_source.contains("format!(\"PROXY ({engine})\")"));
    assert!(
        traffic_source.contains("RouteClass::ProxyUpstream => \"UPSTREAM PROXY\".to_string(),")
    );
    assert!(traffic_source.contains("RouteClass::Local => \"LOCAL\".to_string(),"));
    // Both frontends surface the attribution pair in their details.
    assert!(pages_source.contains("t.proxy_source.to_string()"));
    assert!(pages_source.contains("t.proxy_users.to_string()"));
    assert!(tui_traffic.contains("t.proxy_source"));
    assert!(tui_traffic.contains("t.proxy_users"));
    assert!(i18n_source.contains("proxy_source: \"Proxy source\""));
    assert!(i18n_source.contains("proxy_source: \"منبع پراکسی\""));
    assert!(i18n_source.contains("proxy_users: \"Proxy users\""));
    assert!(i18n_source.contains("proxy_users: \"استفاده‌کنندگان از پراکسی\""));
    // The GUI search also finds an engine's upstream rows by client name.
    assert!(
        pages_source.contains(
            "connection\n                    .proxy_clients\n                    .iter()"
        )
    );
}

/// v0.9.25 field report: the Traffic Watch table listed EVERY socket as
/// its own row (six "ThroneCore" entries), the details dialog could not
/// name the provider side of a proxied connection, and a proxy's
/// protocol (SOCKS5 / HTTP) was nowhere. Now one row per PROCESS groups
/// the connections behind a dropdown, and every PROXY row names its
/// provider: Status, Connection type, Proxy address, Connected through
/// (the app), and the source kind (app / manual or system proxy /
/// unknown — unknown rather than a wrong guess in TUN/VPN cases).
#[test]
fn v0925_process_groups_and_proxy_provider_fields_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let traffic_source = include_str!("../../netscope-core/src/services/traffic.rs");
    let traffic_model = include_str!("../../netscope-core/src/model/traffic.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let tui_traffic = include_str!("../../netscope-tui/src/screens/traffic.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── ONE row per process, with a dropdown for the connections ──────
    // The group header, the "{n} connections" subline, the chevron and
    // the expanded sub-rows.
    assert!(pages_source.contains("struct GroupView"));
    assert!(pages_source.contains("for group in group_views"));
    assert!(pages_source.contains("\"traffic-table traffic-group open\""));
    assert!(pages_source.contains("class: \"group-chevron\""));
    assert!(pages_source.contains("\"traffic-table traffic-subrow\""));
    assert!(css_source.contains(".traffic-group {"));
    assert!(
        css_source.contains(".traffic-group.open .group-chevron { transform: rotate(90deg); }")
    );
    assert!(css_source.contains(".traffic-subrow {"));
    assert!(css_source.contains(".traffic-subline {"));
    // A single-connection process shows its status and proxy address as
    // the subline; a multi-connection group toggles instead of opening.
    assert!(pages_source.contains("t.num(group.rows.len()), t.connections"));

    // ── The provider side of a proxied connection ──────────────────────
    assert!(traffic_model.contains("pub enum ProxySourceKind"));
    assert!(traffic_model.contains("pub proxy_kind: Option<String>,"));
    assert!(traffic_model.contains("pub proxy_source: ProxySourceKind,"));
    // The protocol inference: configured scheme first, then well-known
    // inbound ports, else unknown — never a fabricated guess.
    assert!(traffic_source.contains("fn scheme_proxy_kind("));
    assert!(traffic_source.contains("fn listener_proxy_kind("));
    assert!(traffic_source.contains("fn proxy_kind_for("));
    assert!(traffic_source.contains("ProxySourceKind::App"));
    assert!(traffic_source.contains("ProxySourceKind::Manual"));
    // The dialog rows: Status, Connection type, Proxy address, Connected
    // through, and the source kind — the consumer keeps the row, the
    // provider is named separately.
    assert!(pages_source.contains("t.connection_status.to_string()"));
    assert!(pages_source.contains("t.connection_type.to_string()"));
    assert!(pages_source.contains("t.proxy_address.to_string()"));
    assert!(pages_source.contains("t.connected_through.to_string()"));
    assert!(pages_source.contains("t.proxy_from_app.to_string()"));
    assert!(pages_source.contains("t.proxy_from_manual.to_string()"));
    // The localized state word (ESTAB reads "Connected").
    assert!(i18n_source.contains("pub fn connection_state("));
    assert!(i18n_source.contains("status_connected: \"Connected\""));
    assert!(i18n_source.contains("status_connected: \"متصل\""));
    // The new dialog texts exist in both languages.
    for key in [
        "connection_details: \"Connection details\"",
        "connection_type: \"Connection type\"",
        "proxy_address: \"Proxy address\"",
        "connected_through: \"Connected through\"",
        "proxy_from_app: \"app\"",
        "proxy_from_manual: \"manual / system proxy\"",
        "connections: \"connections\"",
    ] {
        assert!(i18n_source.contains(key), "missing EN text: {key}");
    }
    for key in [
        "connection_details: \"جزئیات اتصال\"",
        "connection_type: \"نوع اتصال\"",
        "proxy_address: \"آدرس پراکسی\"",
        "connected_through: \"اتصال از طریق\"",
        "proxy_from_app: \"اپلیکیشن\"",
        "proxy_from_manual: \"پراکسی دستی یا سیستمی\"",
        "connections: \"اتصال\"",
    ] {
        assert!(i18n_source.contains(key), "missing FA text: {key}");
    }
    // The TUI detail popup names the provider side too.
    assert!(tui_traffic.contains("t.connection_type"));
    assert!(tui_traffic.contains("t.connected_through"));
    assert!(tui_traffic.contains("ProxySourceKind::App"));
}

/// v0.9.26 field report, three items: (1) the process-group dropdown
/// opened BY ITSELF on load and refused to close — the auto-reveal rule
/// fired for the default row-0 selection and no chevron click could
/// beat it while the group held the selection; (2) the connections
/// inside an expanded dropdown had NO icon; (3) the CONSUMER vs
/// PROVIDER direction was still wrong — the app that GIVES the proxy
/// (the VPN) owned the rows instead of the app that TAKES it (brave),
/// because the relay discovery needed an engine name or a live
/// forwarding socket. Now every row is the consumer with an arrow to
/// its target (`app a icon → app b icon`), the provider's accepted
/// legs are dropped for EVERY local listener, and the sub-rows carry
/// the target's icon.
#[test]
fn v0926_consumer_first_dropdown_toggle_and_subrow_icons_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let assets_source = include_str!("../../netscope-gui/src/gui_assets.rs");
    let traffic_source = include_str!("../../netscope-core/src/services/traffic.rs");
    let traffic_model = include_str!("../../netscope-core/src/model/traffic.rs");
    let tui_traffic = include_str!("../../netscope-tui/src/screens/traffic.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Bug 1: the dropdown obeys its chevron ─────────────────────────
    // The reveal follows the selection ONLY after an explicit keyboard
    // move or search jump; the default row-0 selection never expands a
    // group, and a chevron click drops the follow so "close" sticks.
    assert!(pages_source.contains("let mut follow_selection = use_signal(|| false);"));
    assert!(
        pages_source
            .contains("expanded_now.contains(&group.process) || (follow_now && holds_selected)")
    );
    assert!(pages_source.contains("HeaderAction::Toggle { ref process } => {\n                                            follow_selection.set(false);"));
    assert!(pages_source.contains("ShortcutRequest::ListUp | ShortcutRequest::ListDown"));

    // ── Bugs 2 + 3: consumer → target with icons ─────────────────────
    // The model names the local target app of every inter-app socket.
    assert!(traffic_model.contains("pub struct LocalPeerApp"));
    assert!(traffic_model.contains("pub peer_app: Option<LocalPeerApp>,"));
    // The service: every listener (not only relays) attributes the
    // client row and drops the listener's duplicate accepted leg.
    // v0.9.58: the relay verdict is evidence-based — `forwards` became
    // `forwards_onward` (onward to NON-LOCAL peers) alongside the
    // `used_internally` inter-app-inbound-use requirement.
    assert!(traffic_source.contains("fn local_listeners("));
    assert!(traffic_source.contains("connection.peer_app = Some(LocalPeerApp"));
    assert!(traffic_source.contains("let used_internally = ports.iter().any(|port| {"));
    assert!(traffic_source.contains("let forwards_onward = !unknowable"));
    assert!(traffic_source.contains("|| (used_internally && forwards_onward && !dns_family);"));
    assert!(traffic_source.contains("listener_proxy_kind(port).is_some()"));
    assert!(traffic_source.contains("tun_engines.contains(*process)"));
    assert!(traffic_source.contains(".take(500)"));
    // The row rendering: the arrow, the target icon, the globe fallback.
    assert!(pages_source.contains("class: \"peer-arrow\""));
    assert!(pages_source.contains("class: \"process-icon peer-icon\""));
    assert!(pages_source.contains("network_target_icon_data_uri()"));
    assert!(assets_source.contains("pub fn network_target_icon_data_uri()"));
    assert!(pages_source.contains("peer_process: if privacy {\n                None"));
    // The app shell resolves identities for the TARGET apps too (a
    // provider whose every socket was dropped has no row of its own).
    assert!(app_source.contains("if let Some(peer) = &connection.peer_app {"));
    // The CSS pair styles.
    assert!(css_source.contains(".peer-arrow {"));
    assert!(css_source.contains(".peer-icon {"));
    assert!(css_source.contains(".peer-glyph {"));
    // Both frontends also match a search by the target app's name, and
    // the TUI names the target beside the destination address.
    assert!(tui_traffic.contains("peer_app"));
    assert!(tui_traffic.contains("format!(\"{} ({})\", connection.remote, peer.process)"));
}

/// v0.9.27 field report, four items: (1) the Setup controls moved to the
/// island's BOTTOM — the three dropdowns (language / theme / default
/// interface) bottom-LEFT, Install and Start bottom-RIGHT, pinned there
/// at every window size, and the setup dropdowns open UPWARD; (2) the
/// Traffic Watch rows no longer write the state WORD ("Connected") —
/// the route label itself turns green (up), yellow (weak or unknown) or
/// red (cut), for dropdown items AND plain rows alike, and the route
/// column says just the class word ("direct", not "direct (wlan0)") —
/// the network/interface detail stays in the click-to-open details menu;
/// (3) sub-rows show the RELATED APP's icon — an engine socket that
/// carries brave's traffic shows brave's icon instead of the generic
/// globe; (4) a PREFIX fast-search island under the connection
/// inventory: save a prefix once (an address prefix, an address, a
/// process name), press it any time — a menu opens listing every
/// matching process.
#[test]
fn v0927_setup_footer_state_colours_rider_icons_and_prefix_search_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let traffic_model = include_str!("../../netscope-core/src/model/traffic.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let persistence_source = include_str!("../../netscope-core/src/persistence/mod.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 2: the state word is gone, the route label carries health ──
    // The three-colour classifier lives in the shared model (unit-tested
    // there) and both the group chip and the sub-rows paint with it.
    assert!(traffic_model.contains("pub enum StateHealth"));
    assert!(traffic_model.contains("pub fn state_health(state: &str) -> StateHealth"));
    assert!(traffic_model.contains("pub fn worst_of("));
    assert!(pages_source.contains("health: state_health(&connection.state),"));
    assert!(pages_source.contains(
        "group.chip_health = StateHealth::worst_of(group.rows.iter().map(|row| row.health)).css();"
    ));
    assert!(pages_source.contains("class: \"route-label {group.chip_health}\""));
    assert!(pages_source.contains("class: \"route-label {row.health.css()}\""));
    // No state WORD anywhere in the table rows (the details dialog keeps
    // its Connection status row — that is a different string).
    assert!(!pages_source.contains("class: \"traffic-state\""));
    assert!(!css_source.contains(".traffic-state {"));
    // The route column is the BARE class word; the full detail (with the
    // interface) stays in the details dialog.
    assert!(pages_source.contains("t.route_label(connection.route_class.label()).to_string()"));
    assert!(pages_source.contains("t.route_detail(&connection.route)"));
    // The health colours exist in the palette.
    assert!(css_source.contains(".route-label.ok { color: var(--ok); }"));
    assert!(css_source.contains(".route-label.warn { color: var(--warn); }"));
    assert!(css_source.contains(".route-label.error { color: var(--error); }"));

    // ── Item 3: the related app's icon instead of the globe ───────────
    // One shared component resolves the arrow-target icon: the local
    // peer first, else the FIRST RIDER app (the connection relates to
    // it), else the globe. Used by the group header, the sub-rows and
    // the prefix results menu.
    assert!(pages_source.contains("fn TargetAppIcon("));
    assert!(pages_source.contains("riders: Vec<String>,"));
    assert!(pages_source.contains("let named = peer.clone().or_else(|| riders.first().cloned());"));
    assert!(pages_source.contains("riders: if privacy {\n                Vec::new()\n            } else {\n                connection.proxy_clients.clone()\n            },"));
    // The app shell resolves identities for rider names too.
    assert!(app_source.contains("for client in &connection.proxy_clients {"));

    // ── Item 4: the prefix fast-search island ──────────────────────────
    // Saved prefixes persist beside the settings (traffic_prefixes.json)
    // and reload on mount; pressing a chip opens the results menu; the
    // results group by process. v0.9.56 rewrote the shape into the
    // structured Prefixes island (see the v0956 contract below) — the
    // persisted list is Vec<TrafficPrefix> and the matcher lives in the
    // shared model.
    assert!(persistence_source.contains("pub fn traffic_prefixes_file(&self) -> PathBuf {"));
    assert!(
        persistence_source
            .contains("pub fn load_traffic_prefixes(&self) -> Result<Vec<TrafficPrefix>> {")
    );
    assert!(
        persistence_source
            .contains("pub fn save_traffic_prefixes(&self, prefixes: &[TrafficPrefix])")
    );
    assert!(pages_source.contains("let mut prefixes = use_signal(|| {\n        AppPaths::discover()\n            .load_traffic_prefixes()\n            .unwrap_or_default()\n    });"));
    assert!(
        pages_source.contains(
            "let mut prefix_results = use_signal(|| None::<crate::model::TrafficPrefix>);"
        )
    );
    assert!(pages_source.contains("if !prefix.matches_connection(connection) {"));
    assert!(
        traffic_model
            .contains("pub fn matches_connection(&self, connection: &TrafficConnection) -> bool {")
    );
    assert!(traffic_model.contains("connection.remote.to_lowercase().starts_with(&needle)"));
    assert!(traffic_model.contains("connection.local.to_lowercase().starts_with(&needle)"));
    assert!(traffic_model.contains("connection.process.to_lowercase().starts_with(&needle)"));
    assert!(pages_source.contains("class: \"prefix-chip\""));
    assert!(pages_source.contains("class: \"prefix-chip-edit\""));
    assert!(pages_source.contains("class: \"prefix-results\""));
    assert!(css_source.contains(".prefix-chip {"));
    assert!(css_source.contains(".prefix-chip-edit {"));
    assert!(css_source.contains(".prefix-results {"));
    // The island copy exists in both languages.
    assert!(i18n_source.contains("prefix_island: \"Prefixes\""));
    assert!(i18n_source.contains("prefix_island: \"پیشوندها\""));

    // ── Item 1 (the setup footer) is held by the v0923 contract above,
    // which v0.9.27 rewrote to the footer + upward-dropdown shape. ──────
    assert!(components_source.contains("upward: Option<bool>,"));
    assert!(app_source.matches("upward: true,").count() == 4);
}

/// v0.9.28 field report, six items: (1) monitoring gained Remote-Sources-
/// style manage islands for all four groups (international network / local
/// network / international sites / local sites) — items and whole prefixes
/// can be added, edited and deleted; (2) "Iranian sites" renamed to
/// "Local sites"; (3) country preset prefixes (Iran, Japan, Turkey, …),
/// every one carrying 19 default items — v0.9.30 amendment: the presets
/// are picked through the prefix dropdowns (SelectPrefix); the separate
/// Settings country-picker island is gone; users build their own prefixes
/// too; (4) internationals
/// are equally editable but ship exactly ONE default prefix; (5) the four
/// dashboard islands are one uniform height (a four-row island) and scroll
/// INTERNALLY — a 19-item prefix or 10+ prefixes never grow the dashboard
/// (the option list already scrolls); (6) Traffic Watch app icons: the
/// desktop-entry matcher learned vendor-prefix, token and ss-truncation
/// matching so brave→brave-browser resolves to the real icon.
#[test]
fn v0928_prefix_catalog_manage_islands_and_icon_matching_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let targets_source = include_str!("../../netscope-core/src/model/targets.rs");
    let persistence_source = include_str!("../../netscope-core/src/persistence/mod.rs");
    let procmeta_source = include_str!("../../netscope-core/src/services/procmeta.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 2: the rename ─────────────────────────────────────────────
    assert!(!i18n_source.contains("iranian_sites"));
    let en = sakura_netscope_core::i18n::texts(sakura_netscope_core::i18n::Language::En);
    let fa = sakura_netscope_core::i18n::texts(sakura_netscope_core::i18n::Language::Fa);
    assert_eq!(en.local_sites, "Local sites");
    assert_eq!(fa.local_sites, "سایت‌های داخلی");
    assert!(pages_source.contains("title: t.local_sites.to_string()"));

    // ── Items 1+3+4: the catalog, its mutations and the presets ───────
    assert!(targets_source.contains("pub struct TargetCatalog {"));
    assert!(targets_source.contains("pub struct TargetPrefix {"));
    assert!(targets_source.contains("pub fn country_presets()"));
    assert!(targets_source.contains("pub fn default_catalog(base: &[Provider]) -> TargetCatalog"));
    assert!(
        targets_source.contains("pub fn add_prefix(&mut self, group: TargetGroup, name: &str)")
    );
    assert!(
        targets_source.contains("pub fn remove_prefix(&mut self, group: TargetGroup, id: &str)")
    );
    assert!(targets_source.contains("pub fn add_item("));
    assert!(targets_source.contains("pub fn update_item("));
    assert!(targets_source.contains("pub fn select_country(&mut self, country: &str) -> bool"));
    assert!(targets_source.contains("pub fn active_country(&self) -> Option<String>"));
    // The unit tests pin 19 default items per country preset (both local
    // groups) and one default international prefix each.
    assert!(targets_source.contains("fn country_presets_carry_nineteen_items_each()"));
    assert!(
        targets_source
            .contains("fn default_catalog_seeds_international_once_and_countries_for_locals()")
    );
    // The catalog persists beside the settings and seeds from the old
    // provider list on first run (providers.conf edits survive).
    assert!(
        persistence_source
            .contains("pub fn load_target_catalog(&self, base: &[Provider]) -> TargetCatalog {")
    );
    assert!(persistence_source.contains("pub fn save_target_catalog("));
    assert!(persistence_source.contains("target_prefixes.json"));

    // The app shell owns ONE catalog mutation path; the provider list is
    // rebuilt from the catalog (mirrors keep the providers.conf pipeline).
    // v0.9.30: the SelectCountry shortcut is gone with its island.
    assert!(app_source.contains("pub enum CatalogEvent {"));
    assert!(!app_source.contains("SelectCountry"));
    assert!(app_source.contains("catalog.providers(&base_providers)"));
    assert!(app_source.contains(
        "let mut target_catalog = use_signal(|| paths.read().load_target_catalog(&base_providers));"
    ));

    // ── Item 1: the manage islands, Remote-Sources style ──────────────
    assert!(pages_source.contains("fn ManageTargetsIsland("));
    assert!(pages_source.contains("CatalogEvent::AddItem { group, prefix, name, host }"));
    assert!(pages_source.contains("CatalogEvent::UpdateItem { group, prefix, item, name, host }"));
    assert!(
        pages_source.contains(
            "CatalogEvent::RemoveItem { group, prefix, item: item_for_remove.id.clone() }"
        )
    );
    assert!(pages_source.contains("CatalogEvent::RemovePrefix { group, prefix }"));
    assert!(pages_source.contains("class: \"manage-item-row\""));
    assert!(css_source.contains(".manage-item-list {"));
    // v0.9.29 moved the grid into Settings → Monitoring and renamed the
    // class (no longer "dashboard-manage-*").
    assert!(css_source.contains(".manage-grid {"));
    // All four groups get one.
    assert!(pages_source.contains("ManageTargetsIsland { group: TargetGroup::GlobalNetwork"));
    assert!(pages_source.contains("ManageTargetsIsland { group: TargetGroup::LocalNetwork"));
    assert!(pages_source.contains("ManageTargetsIsland { group: TargetGroup::GlobalSites"));
    assert!(pages_source.contains("ManageTargetsIsland { group: TargetGroup::LocalSites"));

    // ── Item 3: the Settings country picker ───────────────────────────
    assert!(!pages_source.contains("t.local_presets"));
    assert!(!i18n_source.contains("local_presets:"));
    assert!(pages_source.contains("CatalogEvent::SelectPrefix { group, prefix }"));

    // ── Item 5: uniform islands, internal scrolling ───────────────────
    assert!(pages_source.contains("fn PrefixIslandSelect("));
    assert!(pages_source.contains("class: \"region-scroll\""));
    // v0.9.29→v0.9.31: the painted left scrollbar stays; the box is a
    // FIVE-row viewport now (the ten-row shape is gone).
    assert!(css_source.contains(".region-scroll { height: calc(280.5px * var(--font-scale, 1) * var(--line-height-scale, 1)); overflow-y: scroll; direction: rtl;"));
    assert!(css_source.contains(".prefix-select {"));

    // ── Item 6: the icon matcher's new tiers ──────────────────────────
    assert!(procmeta_source.contains("fn match_desktop_entry<'a>("));
    assert!(procmeta_source.contains("fn boundary_starts_with("));
    assert!(procmeta_source.contains("fn boundary_ends_with("));
    assert!(procmeta_source.contains("fn exec_binary_token("));
    assert!(procmeta_source.contains("fn desktop_matching_finds_real_world_shapes()"));
    assert!(procmeta_source.contains("fn desktop_matching_survives_ss_truncation()"));
}

/// v0.9.29 — the second field report on the prefix catalog. Seven holds:
/// (1) the manage-targets islands live in Settings → Monitoring (they
///     shipped on the dashboard by mistake in v0.9.28);
/// (2) every region island shows a TEN-row viewport with a painted
///     scrollbar on the LEFT edge (WebKitGTK overlay bars auto-hide, so
///     the track and thumb are styled and overflow-y: scroll keeps the
///     track painted even when everything fits);
/// (3) the island pause pills actually pause: the settings pipeline
///     applies in memory FIRST (the disk write is best-effort), a paused
///     group keeps its rows frozen and dimmed instead of an empty state,
///     and only targets that no longer EXIST lose their samples;
/// (4) the Traffic Watch table drops the PROCESS/ROUTE caption row;
/// (5) the table sorts alphabetically (process, then destination) —
///     no more random reshuffling between auto-refreshes, and no
///     usage-based re-sort;
/// (6) rows INSIDE a group dropdown lead with the owner app's icon;
/// (7) the prefix list persists through a VERIFIED write-through (retry
///     + read-back) shared by the island save, the chip remove and the
///     details dialog's Save-IP / Save-app buttons.
#[test]
fn v0929_settings_manage_islands_ten_row_scroll_pause_and_prefix_hardening_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let persistence_source = include_str!("../../netscope-core/src/persistence/mod.rs");
    let snapshot_source = include_str!("../../netscope-core/src/model/snapshot.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 1: the manage islands moved to Settings → Monitoring ─────
    // v0.9.30 amendment: the manage islands live in Settings → Monitoring
    // with NO section caption; the intervals/history islands render ABOVE
    // the bare 2×2 grid.
    assert!(!pages_source.contains("dashboard-manage-section"));
    assert!(!css_source.contains(".dashboard-manage-grid"));
    let monitoring_start = pages_source.find("fn MonitoringSettings(").unwrap();
    let monitoring_body = &pages_source[monitoring_start..];
    assert!(!monitoring_body.contains("manage-section"));
    assert!(!monitoring_body.contains("manage_targets_section"));
    assert!(!css_source.contains(".manage-section"));
    let grid_at = monitoring_body
        .find("div { class: \"manage-grid\",")
        .unwrap();
    let cards_at = monitoring_body
        .find("div { class: \"settings-card-grid\",")
        .unwrap();
    assert!(
        cards_at < grid_at,
        "intervals/history islands sit above the manage grid"
    );
    assert!(monitoring_body.contains("ManageTargetsIsland { group: TargetGroup::GlobalNetwork"));
    assert!(monitoring_body.contains("ManageTargetsIsland { group: TargetGroup::LocalSites"));

    // ── Item 2: five-row islands with a visible LEFT scrollbar ─────────
    // (v0.9.31 shrank the viewport from ten rows to five.)
    assert!(css_source.contains(
        ".region-scroll { height: calc(280.5px * var(--font-scale, 1) * var(--line-height-scale, 1)); overflow-y: scroll; direction: rtl;"
    ));
    // The Persian sheet runs a taller line-height, so its five-row box grows.
    assert!(css_source.contains(
        "[dir=\"rtl\"] .region-scroll { height: calc(291.7px * var(--font-scale, 1) * var(--line-height-scale, 1)); }"
    ));
    // Track AND thumb are painted, so the scrollbar is visible.
    assert!(css_source.contains(".region-scroll::-webkit-scrollbar-track {"));
    assert!(css_source.contains(".region-scroll::-webkit-scrollbar-thumb {"));
    // The rtl scroller only moves the scrollbar; the rows keep the app's
    // own direction.
    assert!(
        css_source.contains("[dir=\"ltr\"] .region-scroll .provider-section { direction: ltr; }")
    );
    assert!(
        css_source.contains("[dir=\"rtl\"] .region-scroll .provider-section { direction: rtl; }")
    );
    // The manage islands' item lists get the same treatment.
    assert!(css_source.contains(".manage-item-list::-webkit-scrollbar-thumb {"));

    // ── Item 3: pausing an island actually pauses ──────────────────────
    // Settings apply in memory FIRST; the disk write is best-effort.
    assert!(app_source.contains("settings.set(next.clone());"));
    assert!(app_source.contains(
        "match paths.read().save_settings(&next) {\n            Ok(()) => settings_error.set(String::new()),"
    ));
    // The dashboard shows every target of the four groups (paused rows
    // stay) and judges the connection chip on the enabled subset only.
    assert!(pages_source.contains("provider.group != ProviderGroup::Mirrors"));
    assert!(pages_source.contains("let state = snapshot.overall_state(&enabled_providers);"));
    // A paused group keeps its rows — frozen and dimmed, no empty state.
    assert!(pages_source.contains("\"provider-section paused\""));
    assert!(css_source.contains(".provider-section.paused {"));
    // Samples survive a pause; only targets that no longer exist are
    // dropped (a prefix switch).
    assert!(snapshot_source.contains("pub fn retain_existing("));
    assert!(app_source.contains("state.retain_existing(&targets);"));

    // ── Item 4: the PROCESS/ROUTE caption row is gone ──────────────────
    assert!(!pages_source.contains("class: \"traffic-table traffic-head\""));
    assert!(!css_source.contains(".traffic-head-side {"));

    // ── Item 5: alphabetical order, always ─────────────────────────────
    assert!(pages_source.contains(
        "left.process\n            .to_lowercase()\n            .cmp(&right.process.to_lowercase())"
    ));
    assert!(!pages_source.contains("usage_b.cmp(&usage_a)"));

    // ── Item 6: owner icons on the dropdown sub-rows ───────────────────
    assert!(pages_source.contains("owner_icon: identities"));
    assert!(pages_source.contains("if !row.owner_icon.is_empty() {"));

    // ── Item 7: verified prefix persistence + the dialog buttons ───────
    assert!(
        pages_source
            .contains("let mut commit_prefixes = move |next: Vec<crate::model::TrafficPrefix>| {")
    );
    assert!(pages_source.contains("is_ok_and(|read_back| read_back == next)"));
    assert!(pages_source.contains("prefix_persist_error.set(t.prefix_persist_error.to_string());"));
    assert!(pages_source.contains("let mut save_prefix_value = move |value: String| {"));
    // The details dialog carries the two buttons and the confirmation note.
    assert!(pages_source.contains("t.save_ip_prefix.to_string()"));
    assert!(pages_source.contains("t.save_app_prefix.to_string()"));
    assert!(pages_source.contains("t.prefix_saved_note(&note)"));
    assert!(pages_source.contains("fn host_of_address(address: &str) -> &str {"));
    // The island surfaces a failed persistence instead of losing silently.
    assert!(pages_source.contains("class: \"inline-warning\", \"{prefix_persist_error}\""));
    // Both languages carry the new strings.
    assert!(i18n_source.contains("save_ip_prefix: \"Save IP to prefix\""));
    assert!(i18n_source.contains("save_app_prefix: \"Save app to prefix\""));
    assert!(i18n_source.contains("save_ip_prefix: \"ذخیرهٔ IP در پیشوندها\""));
    assert!(i18n_source.contains("save_app_prefix: \"ذخیرهٔ برنامه در پیشوندها\""));
    assert!(i18n_source.contains("pub fn prefix_saved_note(&self, value: &str) -> String"));
    // The traffic-prefix file contract is unchanged beneath the hardening.
    assert!(persistence_source.contains("pub fn save_traffic_prefixes("));
}

/// v0.9.30 — the third field report on the prefix catalog. Five holds:
/// (1) Settings → Monitoring lost the redundant "Local presets" island and
///     the "Manage monitoring targets" caption; the intervals/history
///     islands render ABOVE the four manage islands;
/// (2) the shipped item NAMES render in Persian under the Persian
///     interface — sites, networks and the Linux-mirror names ("Rubika" →
///     «روبیکا», "Arch" → «آرچ») — while hosts and addresses stay exactly
///     as stored; every shipped catalog and mirror name carries a Persian
///     equivalent (unit-tested in target_names.rs);
/// (3) the painted left scrollbar sits in a reserved lane: both
///     .region-scroll and .manage-item-list pad the scrollbar side so the
///     track never hugs the row cards;
/// (4) the prefix fast-search island lost its explanatory paragraph (the
///     placeholder carries the hint in one line);
/// (5) the country presets are still fully selectable — through the
///     manage islands' prefix dropdowns (SelectPrefix), which the
///     amended v0.9.28/v0.9.29 contracts above also pin.
#[test]
fn v0930_settings_cleanup_persian_item_names_scrollbar_lane_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let target_names_source = include_str!("../../netscope-core/src/model/target_names.rs");
    let model_mod_source = include_str!("../../netscope-core/src/model/mod.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 1: the settings cleanup and reorder ─────────────────────
    let monitoring_start = pages_source.find("fn MonitoringSettings(").unwrap();
    let monitoring_body = &pages_source[monitoring_start..];
    assert!(!monitoring_body.contains("t.local_presets"));
    assert!(!monitoring_body.contains("t.country_label"));
    assert!(!monitoring_body.contains("t.local_preset_hint"));
    assert!(!monitoring_body.contains("t.custom_selection"));
    assert!(!monitoring_body.contains("manage_targets_section"));
    assert!(!i18n_source.contains("manage_targets_section:"));
    assert!(!i18n_source.contains("local_preset_hint:"));
    assert!(!i18n_source.contains("custom_selection:"));
    // The two slider islands lead the category, the manage grid follows.
    let cards_at = monitoring_body
        .find("div { class: \"settings-card-grid\",")
        .unwrap();
    let grid_at = monitoring_body
        .find("div { class: \"manage-grid\",")
        .unwrap();
    assert!(cards_at < grid_at);
    let intervals_at = monitoring_body
        .find("Island { title: t.monitoring_intervals.to_string(),")
        .unwrap();
    let history_at = monitoring_body
        .find("Island { title: t.d_history.to_string(),")
        .unwrap();
    assert!(intervals_at < grid_at && history_at < grid_at);

    // ── Item 2: Persian item names, Latin hosts ────────────────────────
    assert!(target_names_source.contains("pub fn name_fa(name: &str) -> Option<&'static str> {"));
    assert!(model_mod_source.contains("pub use target_names::name_fa;"));
    // The known transliterations the field report named explicitly.
    assert!(target_names_source.contains("\"rubika.ir\" | \"Rubika\" => Some(\"روبیکا\"),"));
    assert!(target_names_source.contains("\"Arch\" => Some(\"آرچ\"),"));
    assert!(target_names_source.contains("\"Debian\" => Some(\"دبیان\"),"));
    assert!(target_names_source.contains("\"Hamrah Aval\" => Some(\"همراه اول\"),"));
    assert!(target_names_source.contains("\"Digikala\" => Some(\"دیجی‌کالا\"),"));
    assert!(target_names_source.contains("\"International\" => Some(\"بین‌المللی\"),"));
    // The unit test holds the full shipped surface.
    assert!(target_names_source.contains("fn every_shipped_item_name_has_a_persian_equivalent()"));
    // The GUI consults the map at every NAME display site…
    assert!(pages_source.contains(
        "fn display_item_name<'a>(name: &'a str, t: &Texts) -> std::borrow::Cow<'a, str> {"
    ));
    assert!(pages_source.contains("let display_name = display_item_name(&provider.name, &t);"));
    assert!(pages_source.contains("let item_name_shown = display_item_name(&item.name, &t);"));
    assert!(pages_source.contains("aria_label: \"Details for {display_name}\","));
    // …but never rewrites the stored HOSTS/addresses.
    assert!(pages_source.contains("span { class: \"manage-item-host\", dir: \"ltr\", title: \"{item.host}\", \"{item.host}\" }"));
    assert!(
        pages_source.contains("span { class: \"context-menu-line host\", \"{provider.host}\" }")
    );
    // Renamed/custom prefixes keep their stored name in both languages.
    assert!(
        pages_source
            .contains("fn prefix_display_name(prefix: &TargetPrefix, t: &Texts) -> String {")
    );

    // ── Item 3: the scrollbar lane ─────────────────────────────────────
    // The rtl scroller's inline-END is the visual LEFT where the track
    // lives; that side is padded so the bar sits in its own lane.
    // (v0.9.31: the heights shrank to the five-row viewport.)
    assert!(css_source.contains(
        ".region-scroll { height: calc(280.5px * var(--font-scale, 1) * var(--line-height-scale, 1)); overflow-y: scroll; direction: rtl; padding-inline-start: 7px; padding-inline-end: 15px; }"
    ));
    assert!(css_source.contains(
        ".manage-item-list { display: flex; flex-direction: column; gap: 6px; max-height: calc(252px * var(--font-scale, 1) * var(--line-height-scale, 1)); overflow-y: scroll; direction: rtl; margin-block-start: 8px; padding-inline-start: 5px; padding-inline-end: 13px; }"
    ));

    // ── Item 4: the prefix island lost its hint paragraph ──────────────
    assert!(!pages_source.contains("{t.prefix_hint}"));
    assert!(!i18n_source.contains("prefix_hint:"));
    // The one-line placeholder hint survives.
    assert!(i18n_source.contains("prefix_placeholder: \"پیشوند جدید، مثلاً 127.0.0.1:20\""));
}

/// v0.9.31 — the fourth field report. Five holds:
/// (1) Settings → Monitoring breathes: the settings body is a flex column
///     with a gap, so the intervals/history islands and the 2×2 manage
///     grid no longer render glued together;
/// (2) the network/sites islands show FIVE rows at once — the dashboard
///     region islands and the Settings manage-item lists both measured
///     against the real sheet (280.5/291.7px region, 252/261.5px manage),
///     the rest scrolls;
/// (3) the sidebar/content divider is a visible seam (62% of the border
///     token, up from the nearly invisible 20%);
/// (4) the sidebar collapses: an always-visible seam toggle slides the
///     panel out and back (animated), and hovering near the seam PEEKS a
///     collapsed panel open until the pointer leaves — since the
///     v0.9.34 follow-up it folds only after a 750ms grace (see the
///     v0934 test);
/// (5) the global pause is visible everywhere it should be: the dashboard
///     live indicator says "paused" the moment the pause button or
///     Ctrl+Space lands (paused wins over an in-flight scan), and the
///     island pills freeze with it.
#[test]
fn v0931_settings_spacing_five_row_islands_seam_divider_sidebar_collapse_pause_hold() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 1: the settings body gap ─────────────────────────────────
    assert!(css_source.contains(
        ".settings-content { min-width: 0; display: flex; flex-direction: column; gap: 18px; }"
    ));

    // ── Item 2: five-row viewports, measured ───────────────────────────
    // Dashboard region islands: one provider row is 56.09px (LTR) /
    // 58.33px (Persian 1.55 line-height), no inter-row gap.
    assert!(css_source.contains(
        ".region-scroll { height: calc(280.5px * var(--font-scale, 1) * var(--line-height-scale, 1));"
    ));
    assert!(css_source.contains(
        "[dir=\"rtl\"] .region-scroll { height: calc(291.7px * var(--font-scale, 1) * var(--line-height-scale, 1)); }"
    ));
    // Settings manage lists: one row is 45.55px / 47.44px plus a 6px gap
    // — five rows plus four gaps are 252px / 261.5px.
    assert!(
        css_source.contains(
            "max-height: calc(252px * var(--font-scale, 1) * var(--line-height-scale, 1));"
        )
    );
    assert!(css_source.contains(
        "[dir=\"rtl\"] .manage-item-list { max-height: calc(261.5px * var(--font-scale, 1) * var(--line-height-scale, 1)); }"
    ));

    // ── Item 3: the seam divider ──────────────────────────────────────
    // v0.9.32: thicker and bolder at the field report's request — 3px of
    // the FULL border token ("like 3 pixels").
    // v0.9.35 note: the seam divider is RETIRED with the edge-attached
    // panel — the sidebar is the floating island now (its own rim + the
    // 12px channel are the boundary; the v0935 test below owns that).
    assert!(!css_source.contains("border-inline-end: 3px solid var(--border);"));
    assert!(!css_source.contains("var(--border) 20%, transparent); }"));

    // ── Item 4: the sidebar collapse ──────────────────────────────────
    // The slide-out is a negative inline-start margin (width stays fixed,
    // so nothing squishes mid-animation) and the peek slides it back.
    // v0.9.35 note: both margins now carry the floating gap — the island
    // clears the window edge completely when hidden and returns to the
    // SAME 12px inset when it peeks back (the v0935 test owns the exact
    // strings).
    assert!(css_source.contains(
        ".app-body.sidebar-collapsed > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: 0; margin: 0; margin-inline-start: calc(-1 * (var(--sidebar-width) + 2 * var(--sidebar-float-gap))); z-index: 58; transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }"
    ));
    assert!(css_source.contains(
        ".app-body.sidebar-collapsed.sidebar-peek > .sidebar { margin-inline-start: var(--sidebar-float-gap); }"
    ));
    // The always-visible seam strip + toggle button.
    assert!(css_source.contains(".sidebar-hover-zone {"));
    assert!(css_source.contains(".sidebar-collapse-toggle {"));
    // v0.9.31→v0.9.35→v0.9.39: the narrow icon rail that tracked
    // --sidebar-width here is RETIRED — a narrow window auto-hides the
    // whole sidebar instead (the v0939 test owns the narrow-window
    // contract).
    assert!(
        !css_source.contains(":root { --sidebar-width: calc(var(--window-dock-width) + 10px); }")
    );
    // The shell wires the hover tracking through the Sidebar.
    assert!(shell_source.contains("on_mouse_enter: Option<EventHandler<()>>,"));
    assert!(shell_source.contains("on_mouse_leave: Option<EventHandler<()>>,"));
    assert!(shell_source.contains("onmouseenter: move |_: MouseEvent| {"));
    assert!(app_source.contains("class: \"sidebar-hover-zone\","));
    // v0.9.34: the toggle rides the seam lane itself (a zone child, top),
    // straddling the divider line in both states.
    assert!(app_source.contains("class: \"sidebar-collapse-toggle\","));
    assert!(app_source.contains("let mut sidebar_collapsed = use_signal(|| false);"));
    assert!(app_source.contains("\"app-body sidebar-collapsed sidebar-peek\".to_string(),"));
    // The chevron flips with the interface direction.
    assert!(app_source.contains("let rtl_interface = direction == \"rtl\";"));
    // Tooltips exist in both languages.
    assert!(i18n_source.contains("sidebar_collapse: \"Hide the sidebar\","));
    assert!(i18n_source.contains("sidebar_expand: \"Show the sidebar\","));
    assert!(i18n_source.contains("sidebar_collapse: \"جمع کردن نوار کناری\","));
    assert!(i18n_source.contains("sidebar_expand: \"نمایش نوار کناری\","));

    // ── Item 5: the pause is visible ──────────────────────────────────
    // The live indicator checks `paused` FIRST — pausing mid-scan flips
    // the chip off "scanning" immediately.
    assert!(pages_source.contains(
        "if snapshot.paused { \"{paused_note}\" } else if snapshot.is_running { \"{t.scanning}\" } else { \"{t.idle}\" }"
    ));
    assert!(pages_source.contains(
        "class: if snapshot.is_running && !snapshot.paused { \"live-indicator active\" } else { \"live-indicator\" }"
    ));
    // The island pills freeze with the global pause and a click resumes
    // ONLY that group (v0.9.32 — see the per-group resume handlers).
    assert!(pages_source.contains("let effective_running = running && !frozen;"));
    assert!(pages_source.contains("on_resume: Some(on_resume_global_providers)"));
    assert!(pages_source.contains("on_resume: Some(on_resume_inside_sites)"));
}

/// v0.9.32 field report, six items:
/// (1) the sidebar/content seam is bolder — 3px of the full border token
///     ("like 3 pixels, not more");
/// (2) every manage island gains a "sort by" dropdown (default / fastest /
///     slowest / best / worst ping, reachability, response) fed by LIVE scan
///     metrics, placed between the item list and the add-item/add-prefix
///     buttons (which moved to the island's bottom row);
/// (3) the chrome tooltips render INSIDE the document (native title tooltips
///     surfaced behind the borderless window) — data-tip + a z-indexed
///     ::after bubble on the window controls, the collapse toggle and the
///     drag strips;
/// (6) resuming ONE scan group while the global pause (Ctrl+Space) holds
///     resumes ONLY that group — the other three turn off, the global pause
///     lifts, and the whole dashboard no longer unpauses at once.
///
/// v0.9.33 note: items (4) the space-evenly nav spreading and (5) the
/// content-side top-corner control cluster were REVERTED by the follow-up
/// field report — the controls are back inside the sidebar's chrome row
/// and the navigation keeps its original clustered rhythm. The v0.9.33
/// test below owns those contracts now.
#[test]
fn v0932_seam_sort_dropdown_tooltips_per_group_resume() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 1: the bolder seam ───────────────────────────────────────
    // v0.9.35 note: the seam divider is retired with the edge-attached
    // panel — the sidebar floats as one rounded island now (the v0935
    // test below owns the boundary contracts).
    assert!(!css_source.contains("border-inline-end: 3px solid var(--border);"));

    // ── Item 2: the sort dropdown ─────────────────────────────────────
    // The metrics record + the snapshot distillation.
    assert!(pages_source.contains("pub struct ManageItemMetrics {"));
    assert!(pages_source.contains("pub fn manage_item_metrics(snapshot: &ScanSnapshot)"));
    // The stable sort sinks unmeasured items in BOTH directions.
    assert!(pages_source.contains("fn sort_manage_items("));
    assert!(pages_source.contains("\"best-reachability\" => order_by(reach_permille, true),"));
    assert!(pages_source.contains("\"worst-reachability\" => order_by(reach_permille, false),"));
    // The island renders the dropdown between the list and the add row.
    assert!(css_source.contains(".manage-sort-row {"));
    assert!(css_source.contains(".manage-add-row {"));
    assert!(
        pages_source.contains(
            "sort_manage_items(&mut sorted_items, &sort_for_island, &metrics, &prefix.id);"
        )
    );
    assert!(pages_source.contains("upward: true,"));
    // The selection rides the app shell (survives page switches).
    assert!(app_source.contains("use_signal(std::collections::HashMap::<String, String>::new);"));
    assert!(app_source.contains(
        "let current_item_metrics = crate::ui::pages::manage_item_metrics(&current_snapshot);"
    ));
    // All four islands receive the metrics + the shared sort state.
    assert!(pages_source.contains("ManageTargetsIsland { group: TargetGroup::LocalSites, catalog, metrics, manage_sorts, t, on_catalog }"));
    // The texts exist in both languages.
    assert!(i18n_source.contains("sort_label: \"Sort by\","));
    assert!(i18n_source.contains("sort_fastest: \"Fastest\","));
    assert!(i18n_source.contains("sort_worst_response: \"Worst response\","));
    assert!(i18n_source.contains("sort_label: \"دسته‌بندی بر اساس\","));
    assert!(i18n_source.contains("sort_fastest: \"سریع‌ترین\","));
    assert!(i18n_source.contains("sort_worst_response: \"بدترین پاسخ‌دهی\","));

    // ── Item 3: in-document tooltips ──────────────────────────────────
    assert!(css_source.contains("[data-tip] { position: relative; }"));
    assert!(css_source.contains("content: attr(data-tip);"));
    assert!(css_source.contains(
        "[data-tip]:hover::after { opacity: 1; visibility: visible; transition-delay: .4s; }"
    ));
    // The buttons' bubbles render centred (v0.9.34 follow-up: the island
    // plate keeps the blossoms clear of the window edges; the drag-grip
    // fix note documents the old ::after collision that used to hide the
    // strip's line).
    assert!(css_source.contains(".content-drag-strip .drag-grip {"));
    assert!(css_source.contains("v0.9.34 — THE ORIGINAL ::after COLLISION, FIXED"));
    // The chrome buttons carry data-tip, not native titles.
    assert!(shell_source.contains("\"data-tip\": t.tooltip_minimise,"));
    assert!(shell_source.contains(
        "\"data-tip\": if *maximized.read() { t.tooltip_restore } else { t.tooltip_maximise }"
    ));
    assert!(shell_source.contains("\"data-tip\": t.tooltip_close,"));
    assert!(app_source.contains("\"data-tip\": \"{sidebar_toggle_title}\","));
    assert!(app_source.contains("\"data-tip\": \"{t.window_drag_hint}\","));
    assert!(!app_source.contains("title: \"{t.window_drag_hint}\","));
    assert!(!shell_source.contains("title: t.tooltip_minimise,"));

    // ── Item 6: resuming one group under the global pause ────────────
    // The pill's resume no longer delegates to the global pause toggle
    // (that unpaused the whole dashboard). Each island carries its own
    // resume handler: the clicked group's flag turns on, the other three
    // turn off, and the global pause lifts.
    assert!(
        pages_source.contains(
            "let on_resume_global_providers: EventHandler<()> = Callback::new(move |_| {"
        )
    );
    assert!(
        pages_source.contains(
            "let on_resume_inside_providers: EventHandler<()> = Callback::new(move |_| {"
        )
    );
    assert!(
        pages_source
            .contains("let on_resume_global_sites: EventHandler<()> = Callback::new(move |_| {")
    );
    assert!(
        pages_source
            .contains("let on_resume_inside_sites: EventHandler<()> = Callback::new(move |_| {")
    );
    assert!(pages_source.contains("next.scan_global_providers = true;"));
    assert!(pages_source.contains("next.scan_inside_sites = true;"));
    assert!(!pages_source.contains("on_resume: Some(on_pause)"));
}

/// v0.9.33 field report — the v0.9.32 sidebar experiment is rolled back and
/// rebuilt the way the report actually asked for it. v0.9.34 note, later amended by the v0.9.34 FOLLOW-UP: the window
/// controls left the sidebar again — they ride the app body's content-
/// side top corner as the floating sakura island (see the v0934 test
/// below) — and the toggle
/// rides the seam lane itself — while (6) the floating expand button stays
/// retired. v0.9.35 note: the controls are back INSIDE the sidebar as the
/// corner dock of the floating island, and the 3px seam divider is retired
/// with the edge-attached panel — the v0935 test below owns those
/// contracts now. The contracts that SURVIVE from v0.9.33: (3) no brand
/// text at the top of the panel and (4) the navigation's original
/// clustered rhythm.
#[test]
fn v0933_no_brand_text_nav_rhythm_seam_kept() {
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── No brand text at the top ─────────────────────────────────────
    assert!(!shell_source.contains("sidebar-brand"));
    // The footer keeps the product NAME (the only brand text in the panel).
    assert!(shell_source.contains("sidebar-footer-brand"));
    assert!(!css_source.contains(".sidebar-brand {"));

    // ── The original navigation rhythm ────────────────────────────────
    assert!(
        css_source.contains(".sidebar-nav { display: flex; flex-direction: column; gap: 4px; }")
    );
    assert!(!css_source.contains("justify-content: space-evenly;"));
    assert!(!shell_source.contains("flex-grow: {monitor_shares};"));
    assert!(!shell_source.contains("flex-grow: {info_pages.len()};"));

    // ── The 3px seam is retired by the v0.9.35 floating island ─────────
    // (The panel's boundary is its own rim + the 12px channel now; see
    // the v0935 test.)
    assert!(!css_source.contains("border-inline-end: 3px solid var(--border);"));
}

/// v0.9.34 follow-up field report — the island takes the window's
/// content-side corner, and the peek learns a grace period:
/// (1) the window controls are THREE SAKURA BLOSSOMS (red close, yellow
///     minimise, green maximise — always that visual order, left to
///     right, 28px — BIGGER at the follow-up's request; the hardcoded
///     flower icon set stays, the legacy chrome styles stay retired);
/// (2) they live OUT of the sidebar now — a small floating island at the
///     window's CONTENT-side top corner (top-LEFT of the window in RTL,
///     mirrored to top-right in LTR — the corner farthest from the
///     sidebar), pinned by ONE logical property (inset-inline-end on
///     the positioned app body, so no LTR-only mirror rule exists),
///     with a real plate (the window-chrome background token on a soft
///     card shadow), a THIN 1px rim (the window-chrome border token),
///     riding the app body so the sidebar's collapse and peek never
///     carry it; the in-sidebar niche, its Bézier curve and its
///     scaleX(-1) mirror rule are retired for good; — v0.9.35 note:
///     items (2) and (3) are amended again — the controls are back
///     INSIDE the sidebar as the corner dock of the FLOATING ISLAND,
///     and the panel itself became that island; the v0935 test below
///     owns those contracts now (the blossoms' own design (1) is carried
///     forward untouched);
/// (3) the sidebar is untouched by the move: the hide-sidebar toggle
///     stays ON the seam divider itself and the chrome row stays the
///     panel's constant-height grab strip; (still true in v0.9.35, on
///     the floating island's edge lane);
/// (4) the peek hide grace: when a hover-open collapsed panel loses the
///     pointer from BOTH hover regions, it slides away only after a
///     SIDEBAR_PEEK_GRACE_MS (750ms) timer — re-entering either region
///     within the window cancels the hide (a stale timer can never fold
///     a freshly re-hovered peek: the generation counter invalidates
///     it), so reaching the hide toggle never races the collapse;
/// (5) the Window & title bar and Animations islands left the Settings
///     page entirely, and the chrome is ALWAYS the built-in borderless
///     one (the native-title option retired; Settings::validate forces
///     the policy onto every config);
/// (6) the drag strip's grip LINE stays restored (a real .drag-grip
///     child) and the sidebar hover/peek lane (z-55) keeps working.
#[test]
fn v0934_sakura_island_corner_peek_grace_builtin_chrome() {
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let settings_source = include_str!("../../netscope-core/src/model/settings.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 1: the three ✿ glyph buttons ────────────────────────
    // v0.9.38: the icon is the ✿ TEXT GLYPH (U+273F) — the icon the
    // buttons carried before the v0.9.34 blossom SVG (a field-report
    // request: the five-petal SVG read as a messy flower). The SVG
    // blossom is retired for good; the glyph rides currentColor through
    // CSS exactly as the petals did.
    assert!(shell_source.contains("const WINDOW_CONTROL_GLYPH: &str = \"\\u{273F}\";"));
    // v0.9.45 synced: the glyph spans carry the per-SKIN glyph variables
    // (the sakura ✿ default or the mac ×/−/+ marks) instead of the one
    // constant — the ✿ remains the flower skin's glyph, locked below.
    assert!(
        shell_source
            .matches("span { class: \"window-control-glyph\", \"{close_glyph}\" }")
            .count()
            == 1
    );
    assert!(
        shell_source
            .matches("span { class: \"window-control-glyph\", \"{maximise_glyph}\" }")
            .count()
            == 1
    );
    assert!(
        shell_source
            .matches("span { class: \"window-control-glyph\", \"{minimise_glyph}\" }")
            .count()
            == 1
    );
    assert!(shell_source.contains("WINDOW_CONTROL_TRAFFIC_CLOSE"));
    assert!(shell_source.contains("WINDOW_CONTROL_TRAFFIC_MAXIMISE"));
    assert!(shell_source.contains("WINDOW_CONTROL_TRAFFIC_MINIMISE"));
    assert!(!shell_source.contains("const SAKURA_PETAL: &str ="));
    assert!(!shell_source.contains("fn SakuraBlossom() -> Element {"));
    assert!(!shell_source.contains("flower-core"));
    assert!(css_source.contains(".window-control .window-control-glyph { display: grid; place-items: center; width: 100%; height: 100%; font-size: calc(18px * var(--font-scale, 1)); line-height: 1; }"));
    // The icon set is HARDCODED to the flower glyph — the circle style
    // and the other legacy chrome styles never come back. v0.9.45 synced:
    // the SKIN picker (flower/mac) is the ONE setting that returned (a
    // field report asked for it back), so its options vector exists again
    // — the retired legacy pickers (icon set, order) stay gone.
    assert!(!pages_source.contains("icon_set_options"));
    assert!(pages_source.contains("control_style_options"));
    assert!(!pages_source.contains("control_order_options"));
    assert!(!css_source.contains("controls-order"));
    // DOM order close → maximise → minimise (v0.9.39: the minimise and
    // maximise glyphs TRADED PLACES — a field-report request); the row
    // follows the interface direction (v0.9.38: the direction:ltr pin is
    // retired — a field-report request, the order must REVERSE in
    // Persian), so the physical order reads red, green, yellow in LTR
    // and the mirrored yellow, green, red in RTL (red at the window-side
    // end in both languages).
    let island_block = &shell_source[shell_source.find("pub fn WindowControlsIsland").unwrap()..];
    let close_pos = island_block
        .find("class: \"window-control close\"")
        .unwrap();
    let min_pos = island_block
        .find("class: \"window-control minimise\"")
        .unwrap();
    let max_pos = island_block
        .find("class: \"window-control maximise\"")
        .unwrap();
    assert!(close_pos < max_pos && max_pos < min_pos);
    assert!(css_source.contains(".window-control.close { color: var(--error); }"));
    assert!(css_source.contains(".window-control.minimise { color: var(--warn); }"));
    assert!(css_source.contains(".window-control.maximise { color: var(--ok); }"));
    // v0.9.39: the hit targets came DOWN 25% at the field report's
    // request ("too big — e.g. 25% smaller would be better") — 21px
    // squares, the glyph ink 18px, an 8px gap; the row still inherits
    // the interface direction.
    assert!(css_source.contains(".window-control { width: 21px; height: 21px;"));
    assert!(css_source.contains(".window-controls-island .window-controls-row { display: flex; align-items: center; gap: 8px; }"));
    assert!(!css_source.contains("gap: 10px; direction: ltr; }"));
    // The corner-bay experiment (the circles at the window's corner) is
    // gone — and so is the in-sidebar niche it was reverted into: the
    // follow-up owns the window corner.
    assert!(!shell_source.contains("WindowCornerBay"));
    assert!(!app_source.contains("WindowCornerBay"));
    assert!(!css_source.contains(".window-corner-bay"));
    assert!(!shell_source.contains("WindowControlsNiche"));
    assert!(!css_source.contains(".window-controls-niche"));
    assert!(!css_source.contains(".niche-curve"));
    assert!(!css_source.contains(".niche-buttons"));

    // ── Item 2: the floating island at the content-side corner ───────
    // v0.9.35 note: the placement contracts moved — the dock is INSIDE
    // the sidebar (the Sidebar component mounts WindowControlsIsland as
    // its first child) and rides the floating island; the v0935 test
    // below owns the dock's geometry and the island's frame. The old
    // app-body mount and the content-side pinning are gone for good.
    assert!(!app_source.contains(
        "if borderless_window {\n                    WindowControlsIsland { t }                }"
    ));
    assert!(!app_source.contains("WindowControlsIsland { t }"));
    assert!(!css_source.contains(
        ".window-controls-island { position: absolute; top: 10px; inset-inline-end: 12px;"
    ));
    assert!(!css_source.contains("[dir=\"ltr\"] .window-controls-island"));
    // v0.9.38: the dock's interior walls carry the ISLAND RIM's own 3px
    // lighter-secondary rim (the retired 1px window-chrome divider read
    // as "no border drawn", so the dock did not read part of the island)
    // — logical walls, mirroring with the interface direction; the
    // retired plate's full chrome rim and floating shadow stay gone.
    assert!(css_source.contains(
        "border-inline-end: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent); border-bottom: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent);"
    ));
    assert!(!css_source.contains(
        "border-inline-end: 1px solid color-mix(in srgb, var(--window-chrome-border) 60%, transparent);"
    ));
    assert!(!css_source.contains(
        "border: 1px solid color-mix(in srgb, var(--window-chrome-border) 60%, transparent);"
    ));
    assert!(!css_source.contains("box-shadow: 0 5px 16px var(--card-shadow);"));
    // v0.9.39 note: z-index 58 now belongs to the NARROW cloud overlay
    // (.sidebar-narrow > .sidebar) — the retired plate's z-58 lives on
    // only through its selector, which is guarded below.
    assert!(!css_source.contains(".window-controls-plate"));
    // The hide-sidebar toggle keeps riding the seam lane's top — its
    // `top` carries the floating gap; v0.9.36 dropped it to 32px below
    // the island's top and v0.9.38 drops it a few pixels further (46px)
    // so it clears the search launcher above it (the v0936/v0938 tests
    // own the exact placement).
    assert!(css_source.contains(
        ".sidebar-hover-zone > .sidebar-collapse-toggle { position: absolute; top: calc(46px + var(--sidebar-float-gap)); inset-inline-end: -11px; width: 22px; height: 22px;"
    ));
    // The dock doubles as a window drag handle; the buttons stop the
    // pointer so clicks stay clicks.
    assert!(shell_source.contains("let _ = drag.window.drag_window();"));
    assert!(
        shell_source.contains("onmousedown: move |event: MouseEvent| event.stop_propagation(),")
    );

    // ── Item 3: the sidebar untouched by the move ─────────────────────
    // The chrome row stays the panel's constant-height grab strip.
    assert!(shell_source.contains("class: \"sidebar-chrome-row\","));
    assert!(
        css_source
            .contains(".sidebar-chrome-row { min-height: 46px; margin: 0 2px 14px; padding: 0; }")
    );

    // ── Item 4: the peek hide grace ──────────────────────────────────
    // A 750ms grace between "the pointer left both hover regions" and
    // "the peek actually folds".
    assert!(app_source.contains("const SIDEBAR_PEEK_GRACE_MS: u64 = 750;"));
    assert!(
        app_source
            .contains("tokio::time::sleep(Duration::from_millis(SIDEBAR_PEEK_GRACE_MS)).await;")
    );
    // The peek survives through the grace: the peeking check counts the
    // grace flag alongside the two hover flags.
    assert!(app_source.contains("*seam_hover.read() || *peek_grace.read()"));
    // The timer arms only once BOTH regions are clear and the panel is
    // hidden (leaving one region for the other never arms it).
    // v0.9.39: "hidden" is the CURRENT regime's state — the user's
    // toggle at wide, the auto-hide (or an un-pinned cloud) at narrow.
    assert!(app_source.contains("let hidden_basis = if *window_narrow.read() {"));
    // v0.9.45 synced: the grace guard grew the peek-arming term (the grace
    // may extend an OPEN peek, never open one — see the v0.9.45 contract).
    assert!(app_source.contains("|| !*peek_armed.read()"));
    assert!(app_source.contains("let mut begin_peek_hide_grace = move || {"));
    // Re-entering either region cancels the pending hide, and a stale
    // timer can never fold a freshly re-hovered peek: the generation
    // counter is bumped on every enter and on the toggle.
    assert!(app_source.contains("if *peek_grace_generation.read() == generation"));
    assert!(
        app_source
            .contains("peek_grace_generation.with_mut(|count| *count = (*count).wrapping_add(1));")
    );
    // Expanding through the toggle ends any peek outright — grace
    // included.
    assert!(app_source.contains("peek_grace.set(false);"));

    // ── Item 5: the two Settings islands retired; chrome always built-in
    // The Window & title bar island (native vs built-in toggles) is GONE.
    // The Animations island was retired with it in v0.9.34 — v0.9.46
    // brought it BACK (a field report: "bring the animations section
    // back, with options to reduce the animations or turn them off"),
    // so the animation-row negatives retired with it while every
    // window-chrome negative below stays.
    assert!(!pages_source.contains("t.window_controls_island"));
    assert!(!pages_source.contains("t.use_native_title_bars"));
    assert!(!pages_source.contains("t.show_controls"));
    // Settings::validate forces the built-in borderless policy everywhere
    // the platform can host it; the GUI never reads the chrome flags again.
    assert!(settings_source.contains("self.use_native_title_bars = false;"));
    assert!(settings_source.contains("self.custom_window_controls = true;"));
    assert!(
        app_source.contains(
            "let borderless_window = crate::platform::custom_window_controls_supported();"
        )
    );
    assert!(!app_source.contains("custom_controls_enabled"));
    assert!(!app_source.contains("set_decorations(next.use_native_title_bars)"));

    // ── Item 6: the drag grip and the hover/peek lane stay healthy ────
    // The toggle still rides the lane (a lane child at its top, on the
    // seam line); the peek slides the collapsed panel back in. v0.9.35:
    // the lane tracks the FLOATING island's edge (the gap in the calc).
    // v0.9.36: the lane is FULL-HEIGHT in both interface directions —
    // the dock mirrors with the language (top-right in RTL), so the old
    // RTL top inset is gone and the strip never overlays the blossoms'
    // clicks in either direction.
    assert!(app_source.contains("class: \"sidebar-collapse-toggle\","));
    // v0.9.45 synced: the lane's own z-index is gone (z-index: auto — no
    // stacking context) so the toggle button's z-index can ride above the
    // peeked cloud; see the v0.9.45 contract for the full rationale.
    assert!(css_source.contains(".sidebar-hover-zone { position: absolute; top: 0; bottom: 0; inset-inline-start: calc(var(--sidebar-float-gap) + var(--sidebar-width) - 18px); width: 18px; transition: inset-inline-start .34s"));
    assert!(!css_source.contains("[dir=\"rtl\"] .sidebar-hover-zone"));
    assert!(
        css_source
            .contains(".app-body.sidebar-collapsed .sidebar-hover-zone { inset-inline-start: 0; }")
    );
    // The v0.9.33 floating expand button stays retired (the seam toggle is
    // always visible in both states).
    assert!(!app_source.contains("sidebar-expand-float"));
    assert!(!css_source.contains(".sidebar-expand-float"));
    // The drag strip's grip line stays a real child element — and since
    // v0.9.48 it is the grab target itself (a field report: "make the
    // window grabbable ON that white line and draggable"): the strip's
    // empty shoulders no longer carry the mousedown handler. v0.9.50:
    // the hint bubble rides the grip ITSELF (a field report: the
    // tooltip should only show when the pointer is ON the handle), so
    // the data-tip/aria pair sits inside the grip div, not the strip's.
    assert!(app_source.contains("div {\n                                class: \"drag-grip\",\n                                \"data-tip\": \"{t.window_drag_hint}\",\n                                aria_label: \"{t.window_drag_hint}\",\n                                onmousedown: move |_| {"));
    assert!(app_source.contains("div {\n                        class: \"drag-grip\",\n                        \"data-tip\": \"{t.window_drag_hint}\",\n                        aria_label: \"{t.window_drag_hint}\",\n                        onmousedown: move |_| {"));
    assert!(app_source.contains("class: \"content-drag-strip\",\n                            // v0.9.48: the grip LINE is the grab target (a"));
    assert!(css_source.contains(".content-drag-strip .drag-grip {"));
    // v0.9.49: the grip's own :hover/:active states carry the animation
    // (a field report: the pill plays only when the pointer is on the
    // line itself), so the strip-level selectors are gone for good.
    assert!(css_source.contains(".content-drag-strip .drag-grip:hover {"));
    assert!(!css_source.contains(".content-drag-strip:hover .drag-grip {"));
    assert!(!css_source.contains(".content-drag-strip:active .drag-grip {"));
    assert!(!css_source.contains(".content-drag-strip::after {"));
    // The Sidebar takes no control/toggle props anymore. v0.9.45 synced:
    // the ONE return of a control prop is the persisted window-control
    // SKIN (control_style — flower/mac), the field report's asked-for
    // setting; the retired chrome knobs stay gone.
    assert!(shell_source.contains("control_style: String,"));
    assert!(!shell_source.contains("controls_enabled: bool,"));
    assert!(!shell_source.contains("toggle_glyph: String,"));
    assert!(css_source.contains(
        "[data-tip]:hover::after { opacity: 1; visibility: visible; transition-delay: .4s; }"
    ));
}

/// v0.9.35 field report — the sidebar becomes ONE floating island and the
/// window controls come home to its top corner on the inline-start edge.
/// v0.9.36 field report amends five points of it:
///   · the dock's surface is the SELECTED token (the active-nav surface) —
///     the input token read theme-inert (5% accent), one constant colour
///     across every theme;
///   · the dock MIRRORS with the interface language (inset-inline-start:
///     top-left in English, top-right in Persian — the window-side corner
///     in both), the [dir="rtl"] radius rule carrying the flipped corner
///     geometry, and the RTL hover-lane top inset is retired (the mirrored
///     dock sits on the lane's OPPOSITE side in RTL);
///   · the island grows a prominent --sidebar-rim (3px, the lighter
///     secondary accent) so the floating body stands out;
///   · the seam toggle drops a little lower (32px below the island's top);
///   · a dock-side SEARCH LAUNCHER opens the global finding menu, wired
///     through the Sidebar's on_open_search handler, with the tooltip in
///     both languages (tooltip_search).
/// v0.9.37 field report amends the geometry back to the approved shape:
/// the island's corner radius RETURNS to 26px (the v0.9.36 13px cut made
/// the island and its dock read as hard squares), and the dock tucks back
/// INSIDE the rim (top: 0 / inset-inline-start: 0 — the −rim offset parked
/// it OVER the rim and it read as a square slab pasted on the island), so
/// the rim itself wraps the dock's flush edges: the dock is CONNECTED to
/// the island's rim; the search launcher moves to the island's OPPOSITE
/// top corner, facing the dock across the chrome row.
/// (1) the ENTIRE sidebar is an independent floating island — a consistent
///     ~12px channel (--sidebar-float-gap) to all four window edges (the
///     app-shell zoom scales it with --ui-scale), four smoothly rounded
///     superellipse corners (native `corner-shape: squircle` where the
///     engine supports it, the plain border-radius arc as the visually
///     compatible fallback), its OWN theme-aware surface (the island
///     token), a subtle outer card shadow and a very light inset top
///     highlight; the retired 3px seam divider and the edge-attached
///     full-height panel are gone — the internal layout (width, nav
///     rhythm, spacing) is untouched;
/// (2) the three window controls ride a small DEDICATED DOCK carved into
///     the island's top corner at its inline-start edge (v0.9.36: mirrored
///     with the interface language — see the amendment above): tucked
///     against the INNER face of the island's top and inline-start edges
///     (NO borders there — the 3px rim itself is the dock's boundary, so
///     the dock is CONNECTED to the island's rim), a straight vertical
///     INLINE-END wall and a
///     straight horizontal BOTTOM wall each carrying the island rim's
///     OWN 3px lighter-secondary rim (v0.9.38 — the retired 1px
///     window-chrome divider read as no border at all), ONE smooth
///     rounded corner where the walls
///     meet (13px, tangent to both walls, squircle where supported —
///     bottom-right in LTR, bottom-left in the RTL mirror) and its own
///     THEMED surface (the selected token: exactly the active-nav surface)
///     with a restrained inset ceiling shade: an attached island, never a
///     separate floating window;
/// (3) the three buttons themselves keep the approved v0.9.34 design
///     except for their ICON and their ORDER (v0.9.38: the ✿ text glyph
///     replaces the blossom SVG and the row's order mirrors with the
///     interface direction — the direction:ltr pin is retired): 28px
///     hit targets, 10px gaps, the colour tokens, hover/pressed states
///     and data-tip tooltips — and the dock around them changed with
///     them;
/// (4) the dock rides INSIDE the sidebar (the Sidebar component mounts
///     WindowControlsIsland as its first child, on the `borderless` flag
///     the shell already owns) so the collapse and the peek carry it with
///     the island: the slide-out/peek margins carry the floating gap
///     (the island clears the window edge completely when hidden and
///     returns to the SAME 12px inset when it peeks back), and the hover
///     lane tracks the island's content-side edge;
/// (5) in BOTH interface directions the lane is full-height: the mirrored
///     dock never shares the lane's side of the island (v0.9.36 — the
///     v0.9.35 RTL below-the-dock inset is retired), and the seam toggle
///     sits 46px below the island's top (v0.9.38: a few pixels lower
///     than v0.9.36's 32px, clearing the search launcher above it);
/// (6) the ≤880px icon rail widens to host the dock at its full approved
///     size (--window-dock-width + a 10px breathing inset) — the buttons
///     never shrink or stack and the dock never overhangs the island;
///     the ≤1080px 190px step already clears it untouched; the dock-side
///     search launcher drops BELOW the dock in the rail instead of
///     overhanging the narrow island.
#[test]
fn v0935_floating_sidebar_island_corner_dock() {
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 1: the floating island frame ─────────────────────────────
    // The channel: ~12px at the default UI scale, one shared token.
    // v0.9.36: the rim grows into the prominent --sidebar-rim (3px, the
    // lighter secondary accent). v0.9.37: the corner radius returned to
    // 26px (the 13px cut read as a hard square). v0.9.38: the roundness
    // comes down to 18px ("still very round, round it LESS") — between
    // the squarish 13px and the very round 26px, still the shared token
    // so the dock's outer curve rides the rim's inner curve.
    assert!(css_source.contains("--sidebar-float-gap: 12px;"));
    assert!(css_source.contains("--sidebar-island-radius: 18px;"));
    assert!(css_source.contains("--sidebar-rim: 3px;"));
    // The panel: the gap on all four sides, its own island surface, the
    // prominent 3px rim + outer shadow + very light inset top highlight,
    // and the superellipse corners (native where supported, arc
    // fallback). v0.9.48 synced: the outer shadow is the FIVE-LAYER
    // soft stack (a field report: "the shadow is too artificial, its
    // edges are sharp — soften it"), every layer a LIGHT step of the
    // same --card-shadow ink so no single cutoff is discernible and the
    // falloff composites into one long smooth gradient.
    assert!(css_source.contains(
        ".sidebar { position: relative; width: var(--sidebar-width); flex: 0 0 var(--sidebar-width); display: flex; flex-direction: column; margin: var(--sidebar-float-gap);"
    ));
    assert!(css_source.contains("border: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent); border-radius: var(--sidebar-island-radius); corner-shape: squircle; background: var(--island);"));
    assert!(css_source.contains(
        "box-shadow: 0 2px 5px color-mix(in srgb, var(--card-shadow) 8%, transparent), 0 5px 12px color-mix(in srgb, var(--card-shadow) 12%, transparent),"
    ));
    assert!(css_source.contains(
        "0 10px 24px color-mix(in srgb, var(--card-shadow) 18%, transparent), 0 20px 44px color-mix(in srgb, var(--card-shadow) 24%, transparent), 0 32px 64px color-mix(in srgb, var(--card-shadow) 16%, transparent), inset 0 1px 0 color-mix(in srgb, var(--text) 7%, transparent);"
    ));
    // The edge-attached panel and its seam divider are gone for good.
    assert!(!css_source.contains("border-inline-end: 3px solid var(--border);"));
    assert!(
        !css_source.contains("background: color-mix(in srgb, var(--island) 62%, var(--canvas));")
    );
    // The internal layout keeps its width tokens and its nav rhythm.
    assert!(css_source.contains("--sidebar-width: 250px;"));
    assert!(
        css_source.contains(".sidebar-nav { display: flex; flex-direction: column; gap: 4px; }")
    );

    // ── Item 2: the corner dock's geometry ────────────────────────────
    // Tucked against the INNER face of the island's top corner at its
    // INLINE-START edge — ONE logical placement that MIRRORS with the
    // interface language (the island's top-left corner in English, its
    // top-right corner in Persian — the window-side corner in both
    // directions). v0.9.37: top: 0 / inset-inline-start: 0 against the
    // padding box, so the 3px rim WRAPS the dock's two flush edges — the
    // dock is connected to the island's rim, carved into it — and its
    // 26px outer corner curve rides the rim's inner curve.
    assert!(
        css_source.contains(
            ".window-controls-island { position: absolute; top: 0; inset-inline-start: 0;"
        )
    );
    assert!(!css_source.contains("[dir=\"ltr\"] .window-controls-island"));
    // The RTL mirror: the dock rides the island's top-RIGHT corner — the
    // outer corner curve (top-right) merges with the island's mirrored
    // squircle corner, the smooth wall corner flips to bottom-left.
    assert!(css_source.contains(
        "[dir=\"rtl\"] .window-controls-island { border-radius: 0 var(--sidebar-island-radius) 0 11px; }"
    ));
    // NO borders along the top/inline-start edges (the island's rim is
    // the merged boundary there); the inline-end/bottom walls carry the
    // island rim's OWN 3px lighter-secondary rim (v0.9.38 — the retired
    // 1px dividers read as no border at all) — LOGICAL walls, mirroring
    // with the direction on their own.
    assert!(css_source.contains("border-inline-end: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent); border-bottom: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent);"));
    assert!(!css_source.contains("border-inline-end: 1px solid color-mix(in srgb, var(--window-chrome-border) 60%, transparent);"));
    assert!(
        !css_source
            .contains("border-top: 1px solid color-mix(in srgb, var(--window-chrome-border)")
    );
    assert!(
        !css_source
            .contains("border-left: 1px solid color-mix(in srgb, var(--window-chrome-border)")
    );
    // The corner-compartment shape: the outer-corner curve merges with
    // the rim's inner curve (the same radius token, tucked inside the
    // rim), the opposite top corner stays square, ONE smooth rounded
    // corner where the walls meet (tangent to both), the opposite bottom
    // corner flush on the island's own boundary.
    assert!(
        css_source.contains(
            "border-radius: var(--sidebar-island-radius) 0 11px 0; corner-shape: squircle;"
        )
    );
    // The THEMED surface (v0.9.36: the selected token — EXACTLY the
    // surface the ACTIVE navigation item wears; a field-report fix, the
    // retired input token carried only 5% of the palette's accent and
    // read as theme-inert) with a restrained inset ceiling shade — no
    // floating shadow, no z-index: an attached compartment, never a
    // separate window.
    assert!(css_source.contains(
        "corner-shape: squircle; background: var(--selected); box-shadow: inset 0 1px 4px color-mix(in srgb, var(--card-shadow) 60%, transparent);"
    ));
    assert!(
        !css_source.contains(
            "corner-shape: squircle; background: var(--input); box-shadow: inset 0 1px 4px"
        )
    );
    assert!(!css_source.contains("background: var(--window-chrome-bg);"));
    // v0.9.39 note: z-index 58 now belongs to the NARROW cloud overlay
    // (.sidebar-narrow > .sidebar) — the retired plate's z-58 lives on
    // only through its selector.
    assert!(!css_source.contains(".window-controls-plate"));
    // The rim walls brighten on hover within the rim's own accent family
    // (v0.9.38 — the LOGICAL inline-end wall mirrors with the language).
    assert!(css_source.contains(".window-controls-island:hover { border-inline-end-color: color-mix(in srgb, var(--secondary) 95%, transparent); border-bottom-color: color-mix(in srgb, var(--secondary) 95%, transparent); }"));

    // ── Item 3: the buttons keep the approved design (icon and order
    // excepted — v0.9.38) ────────────────────────────────────────────
    // (The v0934 test's item 1 owns the full set: the ✿ glyph const, the
    // three glyph spans, 28px hit targets, 10px gaps, the direction-free
    // row, the colour tokens, the retired styles. Here the essentials:)
    assert!(css_source.contains(".window-control { width: 21px; height: 21px;"));
    assert!(css_source.contains(".window-controls-island .window-controls-row { display: flex; align-items: center; gap: 8px; }"));
    assert!(css_source.contains(".window-control.close { color: var(--error); }"));
    assert!(css_source.contains(".window-control.minimise { color: var(--warn); }"));
    assert!(css_source.contains(".window-control.maximise { color: var(--ok); }"));
    assert!(css_source.contains(".window-control .window-control-glyph { display: grid; place-items: center; width: 100%; height: 100%; font-size: calc(18px * var(--font-scale, 1)); line-height: 1; }"));
    assert!(css_source.contains(
        ".window-control:hover { filter: brightness(1.25) saturate(1.12); transform: scale(1.1); }"
    ));
    assert!(css_source.contains(".window-control:active { transform: scale(.92); }"));

    // ── Item 4: the dock rides the sidebar ────────────────────────────
    // The Sidebar component mounts the dock as its first child (before
    // the chrome row), gated on the `borderless` flag the shell owns;
    // the app body mounts nothing control-shaped anymore. v0.9.36: the
    // dock-side SEARCH LAUNCHER rides its own borderless block right
    // beside the dock (outside its walls — a field-report request),
    // opening the finding menu through on_open_search.
    let sidebar_block = &shell_source[shell_source.find("pub fn Sidebar").unwrap()
        ..shell_source.find("pub fn WindowControlsIsland").unwrap()];
    // v0.9.45 synced: the dock mount also forwards the persisted skin.
    // v0.9.50 synced: it forwarded the resolved MATERIAL too — v0.9.80
    // dropped the prop with the repaint ladder (the dock's BUTTONS never
    // speak the material; only its plate does, via the root attribute).
    assert!(sidebar_block.contains("if borderless {\n                WindowControlsIsland { t, control_style: control_style.clone() }\n            }"));
    assert!(sidebar_block.contains("if borderless {\n                button {\n                    class: \"window-dock-search\","));
    let chrome_row_pos = sidebar_block
        .find("class: \"sidebar-chrome-row\",")
        .unwrap();
    let dock_pos = sidebar_block.find("if borderless {").unwrap();
    let search_pos = sidebar_block
        .find("class: \"window-dock-search\",")
        .unwrap();
    assert!(dock_pos < chrome_row_pos);
    assert!(search_pos < chrome_row_pos);
    assert!(!app_source.contains("WindowControlsIsland { t }"));
    // The chrome row keeps its constant height (the drag strip past the
    // dock's inline-end wall and the search launcher beside it; the nav
    // below never shifts).
    assert!(
        css_source
            .contains(".sidebar-chrome-row { min-height: 46px; margin: 0 2px 14px; padding: 0; }")
    );
    // The collapse/peek margins carry the floating gap: the island hides
    // completely and returns to the SAME inset.
    assert!(css_source.contains(
        ".app-body.sidebar-collapsed > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: 0; margin: 0; margin-inline-start: calc(-1 * (var(--sidebar-width) + 2 * var(--sidebar-float-gap))); z-index: 58; transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }"
    ));
    assert!(css_source.contains(
        ".app-body.sidebar-collapsed.sidebar-peek > .sidebar { margin-inline-start: var(--sidebar-float-gap); }"
    ));
    // The lane tracks the island's content-side edge through every width
    // state and the collapse/peek slide. v0.9.45 synced: the lane's own
    // z-index is gone (z-index: auto — no stacking context) so the toggle
    // button's z-index can ride above the peeked cloud; see the v0.9.45
    // contract for the full rationale.
    assert!(css_source.contains(".sidebar-hover-zone { position: absolute; top: 0; bottom: 0; inset-inline-start: calc(var(--sidebar-float-gap) + var(--sidebar-width) - 18px); width: 18px; transition: inset-inline-start .34s"));
    assert!(
        css_source
            .contains(".app-body.sidebar-collapsed .sidebar-hover-zone { inset-inline-start: 0; }")
    );
    assert!(css_source.contains(".app-body.sidebar-collapsed.sidebar-peek .sidebar-hover-zone { inset-inline-start: calc(var(--sidebar-float-gap) + var(--sidebar-width) - 18px); }"));

    // ── Item 5: the lane is full-height in BOTH directions ─────────────
    // v0.9.36: the dock MIRRORS with the interface language — in RTL it
    // rides the island's top-RIGHT (window-side) corner, the OPPOSITE
    // side from the content-side lane, so the v0.9.35 RTL top inset is
    // retired and the invisible z-55 strip never swallows the blossoms'
    // clicks in either direction. The seam toggle sits 46px below the
    // island's top (v0.9.38: a few pixels lower than v0.9.36's 32px, so
    // it clears the search launcher above it on the same rim).
    assert!(!css_source.contains("[dir=\"rtl\"] .sidebar-hover-zone"));
    assert!(css_source.contains(
        ".sidebar-hover-zone > .sidebar-collapse-toggle { position: absolute; top: calc(46px + var(--sidebar-float-gap)); inset-inline-end: -11px; width: 22px; height: 22px;"
    ));
    // The dock dims derive from the approved button group — never
    // redesigned (v0.9.38: the 3px rim walls; v0.9.39: the 25% smaller
    // buttons shrink the box to 104×38).
    assert!(css_source.contains("--window-dock-width: 104px;"));
    assert!(css_source.contains("--window-dock-height: 38px;"));

    // ── Item 6: the narrow rail is retired (v0.9.39) ───────────────────
    // A narrow window no longer shrinks the sidebar into an icon rail —
    // it AUTO-HIDES the whole panel (a floating cloud peeks/pins above
    // the content instead); the v0939 test owns the full contract. The
    // retired rail rules are gone for good.
    assert!(
        !css_source.contains(":root { --sidebar-width: calc(var(--window-dock-width) + 10px); }")
    );
    assert!(!css_source.contains(
        ".sidebar { width: calc(var(--window-dock-width) + 10px); flex-basis: calc(var(--window-dock-width) + 10px); padding: 18px 8px; }"
    ));
    assert!(
        !css_source.contains(".sidebar-caption, .nav-item span:not(.nav-glyph) { display: none; }")
    );
    assert!(!css_source.contains(
        ".sidebar > .window-dock-search { top: calc(var(--window-dock-height) + 4px); inset-inline-start: calc(50% - 14px); inset-inline-end: auto; }"
    ));
    assert!(!css_source.contains(":root { --sidebar-width: 64px; }"));
    assert!(!css_source.contains(".sidebar { width: 64px; flex-basis: 64px;"));
}

/// v0.9.36 field report — the refinements the user asked for on top of
/// the floating sidebar island and its corner dock (geometry notes below
/// carry the v0.9.37 amendments of the follow-up report):
/// (1) the dock's surface takes the SELECTED token — exactly the surface
///     the ACTIVE navigation item wears (the report: "its colour stays
///     one thing, it does not seem to take the theme — give it the theme;
///     use the colour a button gets when it is active/highlighted") — so
///     the dock reads clearly theme-tinted in every palette and both
///     appearances, while the inset ceiling shade keeps its depth;
/// (2) the dock MIRRORS with the interface language like every other
///     sidebar element (the report: "when the language is Persian these
///     buttons must change place too — left in English, RIGHT in
///     Persian, same style"): ONE logical placement
///     (inset-inline-start), ONE logical inline-end wall, and ONE
///     [dir="rtl"] radius rule carrying the mirrored corner geometry —
///     top-right merges with the island's mirrored corner, the smooth
///     wall corner flips to bottom-left; the buttons' own design
///     is untouched (v0.9.38 amends the order: the direction:ltr row is
///     retired, the physical red→yellow→green order MIRRORS with the
///     interface direction now); the RTL hover-lane top inset is
///     retired because the mirrored dock sits on the lane's OPPOSITE
///     side in RTL;
/// (3) the island grows a PROMINENT 3px rim (--sidebar-rim) painted by
///     the lighter --secondary accent (70%), so the floating body stands
///     out against the canvas ("it should stand out more — e.g. a 3px
///     border in a lighter colour"); v0.9.37: the corner roundness
///     RETURNS to the approved 26px (the 13px cut made everything read as
///     a hard square) and the dock tucks back INSIDE the rim so the rim
///     wraps its flush edges — the dock is CONNECTED to the island's rim;
/// (4) the seam toggle drops a little lower — 32px below the island's
///     top ("bring it down a bit, not much, just a little"); v0.9.38
///     drops it a few pixels further (46px) to clear the search launcher
///     above it ("almost glued to the search button");
/// (5) a dock-side SEARCH LAUNCHER outside the dock ("next to the
///     title-bar buttons island — outside it, not inside — a magnifier
///     button that opens the search page"): a 28px magnifier button in
///     the seam-toggle chrome language (elevated surface, border-tint
///     rim, hover to the accent pair), its lens glyph a real SVG child
///     stroked through CSS on currentColor; it opens the global finding
///     menu through the Sidebar's on_open_search handler (the same
///     overlay Ctrl+F opens, cleared query), wired from the app shell;
///     v0.9.37: the launcher sits in the island's top INLINE-END corner,
///     FACING the dock across the chrome row (mirroring with the
///     language); in the ≤880px icon rail it drops below the dock,
///     centred on the rail's axis.
#[test]
fn v0936_themed_mirrored_dock_rim_and_search_launcher() {
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 1: the dock surface is the ACTIVE-NAV surface ────────────
    // The selected token rides the dock's own rule (and the retired
    // theme-inert input token is gone from it).
    assert!(css_source.contains(
        "corner-shape: squircle; background: var(--selected); box-shadow: inset 0 1px 4px color-mix(in srgb, var(--card-shadow) 60%, transparent);"
    ));
    assert!(
        !css_source.contains(
            "corner-shape: squircle; background: var(--input); box-shadow: inset 0 1px 4px"
        )
    );
    // It is the very surface the active navigation item wears.
    assert!(css_source.contains(
        ".nav-item.active { color: var(--secondary); border-color: color-mix(in srgb, var(--primary) 22%, transparent); background: var(--selected); font-weight: 700; }"
    ));

    // ── Item 2: the dock mirrors with the language ─────────────────────
    // ONE logical placement (inset-inline-start, tucked inside the rim
    // — v0.9.37: top: 0, the rim wraps the flush edges) and ONE logical
    // inline-end wall; the RTL radius rule carries the flipped corner
    // geometry.
    assert!(
        css_source.contains(
            ".window-controls-island { position: absolute; top: 0; inset-inline-start: 0;"
        )
    );
    assert!(css_source.contains(
        "border-inline-end: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent);"
    ));
    assert!(css_source.contains(
        "[dir=\"rtl\"] .window-controls-island { border-radius: 0 var(--sidebar-island-radius) 0 11px; }"
    ));
    // No physical left/right pinning and no LTR mirror rule.
    assert!(!css_source.contains(".window-controls-island { position: absolute; top: 0; left: 0;"));
    assert!(!css_source.contains("[dir=\"ltr\"] .window-controls-island"));
    // The RTL hover-lane top inset is retired (the mirrored dock sits on
    // the lane's opposite side there).
    assert!(!css_source.contains("[dir=\"rtl\"] .sidebar-hover-zone"));
    // v0.9.38: the row's order mirrors with the interface direction (the
    // direction:ltr pin is retired) — the mirror moves the dock AND the
    // buttons' order now, red at the window-side end in both languages.
    assert!(css_source.contains(
        ".window-controls-island .window-controls-row { display: flex; align-items: center; gap: 8px; }"
    ));
    assert!(!css_source.contains("gap: 10px; direction: ltr; }"));

    // ── Item 3: the smaller corners and the prominent rim ──────────────
    // v0.9.38 amends the roundness again: 18px ("still very round, round
    // it LESS"), between the squarish v0.9.36 13px and the very round
    // v0.9.37 26px.
    assert!(css_source.contains("--sidebar-island-radius: 18px;"));
    assert!(!css_source.contains("--sidebar-island-radius: 26px;"));
    assert!(css_source.contains("--sidebar-rim: 3px;"));
    assert!(css_source.contains(
        "border: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent); border-radius: var(--sidebar-island-radius); corner-shape: squircle; background: var(--island);"
    ));
    // The retired whisper rim and the v0.9.36 13px cut are gone (the
    // 26px corner roundness is the approved shape, restored).
    assert!(!css_source.contains("--sidebar-island-radius: 13px;"));
    assert!(!css_source.contains(
        "border: 1px solid color-mix(in srgb, var(--border) 32%, transparent); border-radius: var(--sidebar-island-radius);"
    ));

    // ── Item 4: the toggle sits a little lower ─────────────────────────
    // (v0.9.38: 46px — a few pixels below v0.9.36's 32px, clearing the
    // search launcher.)
    assert!(css_source.contains(
        ".sidebar-hover-zone > .sidebar-collapse-toggle { position: absolute; top: calc(46px + var(--sidebar-float-gap));"
    ));

    // ── Item 5: the dock-side search launcher ──────────────────────────
    // The button: in the island's top INLINE-END corner, FACING the dock
    // across the chrome row (v0.9.37 — moved off the dock's wall), the
    // blossoms' hit-target size, the seam-toggle chrome language,
    // currentColor-stroked lens, riding z-index 57 above the hover lane
    // so its own clicks land on the button.
    assert!(css_source.contains(
        ".sidebar-foreground-layer > .window-dock-search { position: absolute; top: 7px; inset-inline-end: 12px; z-index: 57; width: 28px; height: 28px;"
    ));
    assert!(css_source.contains(
        ".sidebar-foreground-layer > .window-dock-search:hover { color: var(--secondary); border-color: var(--primary); background: var(--hover); }"
    ));
    assert!(css_source.contains(
        ".window-dock-search .lens-ring { fill: none; stroke: currentColor; stroke-width: 2.4; }"
    ));
    assert!(css_source.contains(
        ".window-dock-search .lens-handle { stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; }"
    ));
    // The rail reposition is retired with the rail itself (v0.9.39: a
    // narrow window auto-hides the whole panel — the launcher keeps its
    // inline-end corner at every width; the v0939 test owns it).
    assert!(!css_source.contains(
        ".sidebar-foreground-layer > .window-dock-search { top: calc(var(--window-dock-height) + 4px); inset-inline-start: calc(50% - 14px); inset-inline-end: auto; }"
    ));
    // The shell wires it: the Sidebar takes the handler, the magnifier
    // rides the borderless block, and the shell opens the finding menu
    // with a clean query — the Ctrl+F behaviour.
    assert!(shell_source.contains("on_open_search: EventHandler<()>,"));
    assert!(shell_source.contains("class: \"window-dock-search\","));
    assert!(shell_source.contains("onclick: move |_| on_open_search.call(()),"));
    assert!(shell_source.contains("fn SearchLens() -> Element {"));
    assert!(
        app_source.contains("let on_open_search: EventHandler<()> = Callback::new(move |()| {")
    );
    assert!(app_source.contains("search_query_for_launcher.set(String::new());"));
    assert!(app_source.contains("search_open_for_launcher.set(true);"));
    assert!(app_source.contains("on_open_search,\n                }"));
    // The tooltip exists in both interface languages (v0.9.81: the report
    // renamed the launcher "Open find" — the finding menu's own word).
    assert!(i18n_source.contains("pub tooltip_search: &'static str,"));
    assert!(i18n_source.contains("tooltip_search: \"Open find\","));
    assert!(i18n_source.contains("tooltip_search: \"باز کردن یافتن\","));
}

/// v0.9.37 field report — the follow-up fixes on the v0.9.36 dock:
///   · "the buttons island must be CONNECTED to the rim of the sidebar
///     island itself — right now it looks like a square pasted ON the
///     island": the dock tucks back INSIDE the 3px rim (top: 0 /
///     inset-inline-start: 0 against the padding box), so the rim itself
///     wraps the dock's two flush edges and the dock reads carved INTO
///     the island, an attached compartment — never a slab over the rim;
///   · "in terms of size and shape the previous buttons island was
///     prettier": the island's corner radius RETURNS to the approved 26px
///     (the v0.9.36 13px cut made the island and its dock read as hard
///     squares) and the dock's outer corner curve rides the rim's inner
///     curve — the approved v0.9.35 corner shape, at every scale;
///   · "the search button should sit FACING the buttons island": the
///     launcher takes the island's top INLINE-END corner (top-right in
///     English, top-left in Persian — mirroring with the interface
///     language), its top edge on the dock's blossom-row line (top: 7px,
///     the dock's own padding line), a 12px breath off the rim's inner
///     face, clear of the seam toggle straddling the inline-end rim
///     32px below, and z-index 57 above the full-height hover lane (55)
///     so the launcher's own clicks land on the button.
#[test]
fn v0937_dock_connected_to_rim_restored_shape_facing_search() {
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");

    // The dock tucks back INSIDE the rim: top: 0 / inset-inline-start: 0
    // against the padding box — the rim wraps the dock's flush edges
    // (the v0.9.36 −rim offsets are gone for good).
    assert!(
        css_source.contains(
            ".window-controls-island { position: absolute; top: 0; inset-inline-start: 0;"
        )
    );
    assert!(!css_source.contains("top: calc(-1 * var(--sidebar-rim))"));
    assert!(!css_source.contains("inset-inline-start: calc(-1 * var(--sidebar-rim))"));
    // The island's corner roundness (v0.9.38: 18px — the v0.9.37 26px
    // was "still very round") keeps ONE shared curve scale — and the
    // dock's outer corner curve rides the rim's inner curve (the same
    // radius token, tucked inside the rim).
    assert!(css_source.contains("--sidebar-island-radius: 18px;"));
    assert!(css_source.contains(
        "border-radius: var(--sidebar-island-radius) 0 11px 0; corner-shape: squircle; background: var(--selected);"
    ));
    assert!(css_source.contains(
        "[dir=\"rtl\"] .window-controls-island { border-radius: 0 var(--sidebar-island-radius) 0 11px; }"
    ));
    // The dock's own padding keeps the approved size (3 × 28px glyph
    // hit targets, 2 × 10px gaps, 11px/7px padding; the box is ~129 ×
    // 45px since the v0.9.38 rim walls replaced the 1px dividers).
    assert!(css_source.contains(
        ".window-controls-island { position: absolute; top: 0; inset-inline-start: 0; display: flex; align-items: center; padding: 7px 11px;"
    ));

    // The search launcher FACES the dock: the island's top INLINE-END
    // corner (top-right in English, top-left in Persian — the logical
    // placement mirrors with the language), the glyph-row line, a
    // 12px breath off the rim's inner face, above the hover lane.
    assert!(css_source.contains(
        ".sidebar-foreground-layer > .window-dock-search { position: absolute; top: 7px; inset-inline-end: 12px; z-index: 57; width: 28px; height: 28px;"
    ));
    assert!(!css_source.contains("inset-inline-start: calc(var(--window-dock-width) + 8px"));
    // The launcher is a real child of the Sidebar, still gated on the
    // borderless flag, wired through on_open_search.
    assert!(shell_source.contains("class: \"window-dock-search\","));
    assert!(shell_source.contains("onclick: move |_| on_open_search.call(()),"));

    // The ≤880px icon rail is retired (v0.9.39: a narrow window
    // auto-hides the whole sidebar — the launcher keeps its corner at
    // every width; the v0939 test owns the narrow contract).
    assert!(!css_source.contains(
        ".sidebar-foreground-layer > .window-dock-search { top: calc(var(--window-dock-height) + 4px); inset-inline-start: calc(50% - 14px); inset-inline-end: auto; }"
    ));
}

/// v0.9.38 field report — five refinements on the v0.9.37 island
/// (geometry notes carry the v0.9.39 amendments of the follow-up report):
///   · "when the language changes the order of the titlebar buttons does
///     not change — it must REVERSE when the language is Persian": the
///     row's direction:ltr pin is retired; the row inherits the
///     app-shell's dir, so the fixed DOM order close → maximise →
///     minimise (v0.9.39: the minimise and maximise glyphs traded
///     places) reads red, green, yellow left-to-right in English and
///     the mirrored yellow, green, red in Persian (red rides the
///     window-side end in both directions);
///   · "the sidebar island's corners are still very round — round them
///     LESS": --sidebar-island-radius settles at 18px (between the
///     squarish v0.9.36 13px and the very round v0.9.37 26px); the
///     dock's outer corner curve rides the same token, so the two still
///     merge at every scale;
///   · "you did not draw the border for the buttons' island — it does
///     not read part of this island": the dock's two interior walls
///     (the straight inline-end wall and the straight bottom wall)
///     carry the island rim's OWN 3px lighter-secondary rim instead of
///     the retired subtle 1px window-chrome divider — with the island's
///     rim wrapping the dock's flush edges, the dock is now rimmed on
///     all four sides and reads carved into the island (its geometry
///     tokens grew to 129 × 45 with the wider walls; v0.9.39: the 25%
///     smaller buttons bring them to 104 × 38);
///   · "change the buttons' icon from that messy flower to ✿ — it was
///     the icon of those titlebar buttons before": the v0.9.34
///     five-petal blossom SVG is retired; the ✿ text glyph (U+273F)
///     rides currentColor through CSS in the hit targets (28px until
///     v0.9.39 brought them DOWN 25% to 21px with an 18px glyph; the
///     glyph resolves through the system's font fallback,
///     the same resolution the TUI's blossom glyph relies on);
///   · "the hide-sidebar button is almost glued to the search button —
///     bring it down a few pixels, a little distance perfects it": the
///     seam toggle drops to 46px below the island's top (was 32px),
///     clearing the search launcher's bottom edge (38px down) with a
///     clean ~8px breath.
#[test]
fn v0938_rtl_row_mirror_glyffed_controls_rimmed_dock_lower_toggle() {
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");

    // ── Item 1: the row mirrors with the interface direction ─────────
    assert!(css_source.contains(
        ".window-controls-island .window-controls-row { display: flex; align-items: center; gap: 8px; }"
    ));
    // The direction:ltr pin is gone for good — the row inherits the
    // app-shell's dir, so the buttons' physical order REVERSES in Persian.
    assert!(!css_source.contains("gap: 10px; direction: ltr; }"));

    // ── Item 2: rounder-LESS island corners ────────────────────────────
    assert!(css_source.contains("--sidebar-island-radius: 18px;"));
    assert!(!css_source.contains("--sidebar-island-radius: 26px;"));
    assert!(!css_source.contains("--sidebar-island-radius: 13px;"));
    assert!(css_source.contains(
        "border-radius: var(--sidebar-island-radius) 0 11px 0; corner-shape: squircle; background: var(--selected);"
    ));
    assert!(css_source.contains(
        "[dir=\"rtl\"] .window-controls-island { border-radius: 0 var(--sidebar-island-radius) 0 11px; }"
    ));

    // ── Item 3: the dock's interior walls carry the island rim ────────
    assert!(css_source.contains(
        "border-inline-end: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent); border-bottom: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent);"
    ));
    assert!(!css_source.contains(
        "border-inline-end: 1px solid color-mix(in srgb, var(--window-chrome-border) 60%, transparent);"
    ));
    // The walls still brighten on hover (the rim's own accent family).
    assert!(css_source.contains(
        ".window-controls-island:hover { border-inline-end-color: color-mix(in srgb, var(--secondary) 95%, transparent); border-bottom-color: color-mix(in srgb, var(--secondary) 95%, transparent); }"
    ));
    // The rim walls widen the dock: the geometry tokens track them.
    assert!(css_source.contains("--window-dock-width: 104px;"));
    assert!(css_source.contains("--window-dock-height: 38px;"));

    // ── Item 4: the ✿ glyph replaces the blossom SVG ──────────────────
    assert!(shell_source.contains("const WINDOW_CONTROL_GLYPH: &str = \"\\u{273F}\";"));
    // v0.9.45 synced: the glyph spans carry the per-SKIN glyph variables
    // (the sakura ✿ default or the mac ×/−/+ marks) instead of the one
    // constant — the ✿ remains the flower skin's glyph, locked below.
    assert!(
        shell_source
            .matches("span { class: \"window-control-glyph\", \"{close_glyph}\" }")
            .count()
            == 1
    );
    assert!(
        shell_source
            .matches("span { class: \"window-control-glyph\", \"{maximise_glyph}\" }")
            .count()
            == 1
    );
    assert!(
        shell_source
            .matches("span { class: \"window-control-glyph\", \"{minimise_glyph}\" }")
            .count()
            == 1
    );
    assert!(shell_source.contains("WINDOW_CONTROL_TRAFFIC_CLOSE"));
    assert!(shell_source.contains("WINDOW_CONTROL_TRAFFIC_MAXIMISE"));
    assert!(shell_source.contains("WINDOW_CONTROL_TRAFFIC_MINIMISE"));
    assert!(!shell_source.contains("const SAKURA_PETAL: &str ="));
    assert!(!shell_source.contains("fn SakuraBlossom() -> Element {"));
    assert!(css_source.contains(
        ".window-control .window-control-glyph { display: grid; place-items: center; width: 100%; height: 100%; font-size: calc(18px * var(--font-scale, 1)); line-height: 1; }"
    ));
    assert!(!css_source.contains(".window-control .petal { fill: currentColor; }"));
    assert!(!css_source.contains(".window-control .flower-core"));
    assert!(!css_source.contains(".window-control .sakura-blossom"));
    // The buttons keep their hit targets and the colour tokens dress the
    // glyph through currentColor.
    assert!(css_source.contains(".window-control { width: 21px; height: 21px;"));
    assert!(css_source.contains(".window-control.close { color: var(--error); }"));
    assert!(css_source.contains(".window-control.minimise { color: var(--warn); }"));
    assert!(css_source.contains(".window-control.maximise { color: var(--ok); }"));

    // ── Item 5: the seam toggle clears the search launcher ────────────
    assert!(css_source.contains(
        ".sidebar-hover-zone > .sidebar-collapse-toggle { position: absolute; top: calc(46px + var(--sidebar-float-gap)); inset-inline-end: -11px; width: 22px; height: 22px;"
    ));
    assert!(!css_source.contains("top: calc(32px + var(--sidebar-float-gap));"));
    // The launcher itself stays in its v0.9.37 corner.
    assert!(css_source.contains(
        ".sidebar-foreground-layer > .window-dock-search { position: absolute; top: 7px; inset-inline-end: 12px; z-index: 57; width: 28px; height: 28px;"
    ));
}

/// v0.9.39 field report — smaller titlebar buttons, a swapped pair, and
/// the narrow-window sidebar regime:
///   · "the titlebar buttons themselves are too big — e.g. 25% smaller
///     would be better": the ✿ glyph buttons come DOWN 25% — 21px hit
///     targets (28px before), the glyph ink 18px (24px before), the row
///     gap 8px (10px before); the dock's box follows at 104 × 38 (its
///     inner wall corner scales to 11px), the geometry tokens track it;
///   · "swap the minimize button's place with maximize — then we are
///     done with the titlebar": the DOM order is close → maximise →
///     minimise, so the row reads red, green, yellow left-to-right in
///     English and the mirrored yellow, green, red in Persian (red at
///     the window-side end in both directions);
///   · "when the window gets very small the sidebar goes into a small
///     mode shrinking itself by dropping the texts and showing icons
///     only — remove this completely": the ≤880px icon-only rail is
///     retired for good — no rail width, no label hiding, no icon-only
///     centring, no dock-fills-the-top, no below-the-dock launcher;
///   · "from now on: when the window gets very small the sidebar should
///     AUTOMATICALLY go into the hide-sidebar state": a WebView resize
///     watcher reports window.innerWidth ≤ 880; below it the shell adds
///     `.sidebar-narrow`, the panel leaves the flow (the content takes
///     the whole window) and parks off the window's inline-start edge
///     exactly like the collapse slide-out;
///   · "while the window is very small, hovering must NOT resize the
///     content — the sidebar should come like a CLOUD above the running
///     content, with the same animation, without changing the content's
///     size": the narrow peek (and the pinned state — the seam toggle's
///     doing while narrow) returns the panel as an overlay cloud above
///     the content — the SAME .34s slide on inset-inline-start, the same
///     floating-gap inset, z-index 58 (above the hover lane, below the
///     modal layers) — and the content's size never changes while the
///     window stays narrow. Entering the regime clears the pin; leaving
///     it restores the user's own wide-window toggle state untouched.
#[test]
fn v0939_smaller_buttons_swapped_pair_narrow_cloud_sidebar() {
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");

    // ── Item 1: the buttons came DOWN 25% ─────────────────────────────
    assert!(css_source.contains(".window-control { width: 21px; height: 21px;"));
    assert!(css_source.contains(
        ".window-control .window-control-glyph { display: grid; place-items: center; width: 100%; height: 100%; font-size: calc(18px * var(--font-scale, 1)); line-height: 1; }"
    ));
    assert!(css_source.contains(
        ".window-controls-island .window-controls-row { display: flex; align-items: center; gap: 8px; }"
    ));
    assert!(!css_source.contains(".window-control { width: 28px; height: 28px;"));
    assert!(
        !css_source.contains("font-size: calc(24px * var(--font-scale, 1)); line-height: 1; }")
    );
    // The dock's box follows: 104 × 38 with an 11px inner wall corner.
    assert!(css_source.contains("--window-dock-width: 104px;"));
    assert!(css_source.contains("--window-dock-height: 38px;"));
    assert!(!css_source.contains("--window-dock-width: 129px;"));
    assert!(!css_source.contains("--window-dock-height: 45px;"));
    assert!(css_source.contains(
        "border-radius: var(--sidebar-island-radius) 0 11px 0; corner-shape: squircle; background: var(--selected);"
    ));
    assert!(css_source.contains(
        "[dir=\"rtl\"] .window-controls-island { border-radius: 0 var(--sidebar-island-radius) 0 11px; }"
    ));
    assert!(!css_source.contains("border-radius: var(--sidebar-island-radius) 0 13px 0;"));

    // ── Item 2: minimise ↔ maximise traded places ─────────────────────
    // The DOM order is close → maximise → minimise; with the row still
    // inheriting the interface direction the physical order reads red,
    // green, yellow left-to-right in English and the mirrored yellow,
    // green, red in Persian.
    let island_block = &shell_source[shell_source.find("pub fn WindowControlsIsland").unwrap()..];
    let close_pos = island_block
        .find("class: \"window-control close\"")
        .unwrap();
    let min_pos = island_block
        .find("class: \"window-control minimise\"")
        .unwrap();
    let max_pos = island_block
        .find("class: \"window-control maximise\"")
        .unwrap();
    assert!(close_pos < max_pos && max_pos < min_pos);
    // The colour tokens keep dressing the glyphs through currentColor.
    assert!(css_source.contains(".window-control.close { color: var(--error); }"));
    assert!(css_source.contains(".window-control.minimise { color: var(--warn); }"));
    assert!(css_source.contains(".window-control.maximise { color: var(--ok); }"));

    // ── Item 3: the icon-only rail is retired for good ─────────────────
    assert!(
        !css_source.contains(":root { --sidebar-width: calc(var(--window-dock-width) + 10px); }")
    );
    assert!(!css_source.contains(
        ".sidebar { width: calc(var(--window-dock-width) + 10px); flex-basis: calc(var(--window-dock-width) + 10px); padding: 18px 8px; }"
    ));
    assert!(
        !css_source.contains(".sidebar-caption, .nav-item span:not(.nav-glyph) { display: none; }")
    );
    assert!(!css_source.contains(".nav-item { justify-content: center; padding: 0; }"));
    assert!(!css_source.contains(
        ".sidebar > .window-dock-search { top: calc(var(--window-dock-height) + 4px); inset-inline-start: calc(50% - 14px); inset-inline-end: auto; }"
    ));
    // The ≤880px media query keeps ONLY the content-side rules (the
    // toolbar with the page title, the one-column dashboard grid).
    assert!(css_source.contains("@media (max-width: 880px) {\n  .top-toolbar { display: flex; }"));
    assert!(css_source.contains("  .dashboard-grid { grid-template-columns: 1fr; }\n}"));

    // ── Item 4: a narrow window auto-hides the sidebar ─────────────────
    // The shell watches the WebView's width and flips `window_narrow`
    // below 900px (v0.9.41 moved the boundary up from 880px to 1080px
    // when it retired the 190px narrower step — the panel never narrows,
    // it hides outright; v0.9.42 pulls the boundary back down to 900px:
    // a field report — at 1080px the panel hid even at half a typical
    // 1920px display, which felt too early, so the sidebar stays visible
    // for smaller windows still; v0.9.43 drops the signal's needless
    // `mut` — the watcher's own copy is the one that sets it).
    assert!(app_source.contains("let window_narrow = use_signal(|| false);"));
    assert!(!app_source.contains("let mut window_narrow = use_signal(|| false);"));
    assert!(app_source.contains("let mut sidebar_pinned_narrow = use_signal(|| false);"));
    assert!(app_source.contains("window.addEventListener(\"resize\", report);"));
    assert!(app_source.contains(
        "const report = () => dioxus.send(window.innerWidth <= 900 ? \"narrow\" : \"wide\");"
    ));
    // Entering the regime hides the panel outright (the auto
    // hide-sidebar state); leaving it restores the user's own toggle.
    assert!(app_source.contains("sidebar_pinned_for_watcher.set(false);"));
    // The body classes: the narrow regime always carries sidebar-narrow,
    // plus the pinned cloud / the hover peek / the hidden state.
    assert!(app_source.contains("\"app-body sidebar-narrow sidebar-pinned\".to_string()"));
    assert!(
        app_source
            .contains("\"app-body sidebar-narrow sidebar-collapsed sidebar-peek\".to_string()")
    );
    assert!(app_source.contains("\"app-body sidebar-narrow sidebar-collapsed\".to_string()"));
    assert!(app_source.contains("\"app-body sidebar-collapsed sidebar-peek\".to_string(),"));
    // The effective hidden state feeds the peek: the user's toggle at
    // wide, the auto-hide (or an un-pinned cloud) at narrow. v0.9.45
    // synced: the peek is additionally gated by the post-hide ARMING —
    // see the v0.9.45 contract.
    assert!(app_source.contains("let sidebar_hidden_basis = if window_narrow_now {"));
    assert!(app_source.contains(
        "let peeking = sidebar_hidden_basis\n        && *peek_armed.read()\n        && (*sidebar_hover.read() || *seam_hover.read() || *peek_grace.read());"
    ));
    // The narrow toggle pins/unpins the cloud and syncs the wide-window
    // preference with the pin.
    assert!(app_source.contains("if *window_narrow.read() {"));
    assert!(app_source.contains("sidebar_pinned_narrow.set(pin);"));
    assert!(app_source.contains("sidebar_collapsed.set(!pin);"));
    // The narrow peek folds after the same grace as the wide collapse.
    assert!(app_source.contains(
        "let hidden_basis = if *window_narrow.read() {\n            !*sidebar_pinned_narrow.read()\n        } else {\n            *sidebar_collapsed.read()\n        };"
    ));

    // ── Item 5: the cloud overlay — the content never resizes ──────────
    // The narrow panel leaves the flow: it parks off the window's
    // inline-start edge like the collapse slide-out (clipped by the
    // app-shell), and the peek/pinned states slide it back as an
    // overlay above the running content — the SAME animation, v0.9.45
    // synced: the slide now rides margin-inline-start (the shared anchor
    // that interpolates through the flow↔cloud flip), so the auto-hide
    // slides in/out smoothly instead of snapping, the same floating-gap
    // inset, z-index 58.
    assert!(css_source.contains(
        ".app-body.sidebar-narrow > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: 0; margin: 0; margin-inline-start: calc(-1 * (var(--sidebar-width) + 2 * var(--sidebar-float-gap))); z-index: 58; transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }"
    ));
    assert!(css_source.contains(
        ".app-body.sidebar-narrow.sidebar-peek > .sidebar,\n.app-body.sidebar-narrow.sidebar-pinned > .sidebar { margin-inline-start: var(--sidebar-float-gap); }"
    ));
    // The wide-window collapse/peek rhythm is untouched.
    assert!(css_source.contains(
        ".app-body.sidebar-collapsed > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: 0; margin: 0; margin-inline-start: calc(-1 * (var(--sidebar-width) + 2 * var(--sidebar-float-gap))); z-index: 58; transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }"
    ));
    assert!(css_source.contains(
        ".app-body.sidebar-collapsed.sidebar-peek > .sidebar { margin-inline-start: var(--sidebar-float-gap); }"
    ));
    assert!(
        css_source.contains("transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }")
    );
}

/// v0.9.40 — the three-layer Sidebar island and its natural falling
/// blossom animation (the approved Sakura Theme Lab v16 prototype
/// reproduced as RESULTS in the real Rust/Dioxus architecture, never as
/// its browser implementation):
///   · the Sidebar is THREE independent visual layers sharing ONE
///     geometry with NO visible divider: the Background (the island's
///     surface — fill, rim, squircle corners, shadows; purely
///     decorative, pointer-inert), the Midground (the falling-blossom
///     clip surface inset to the rim's inner face, pointer-inert, the
///     ONLY layer that clips — blossoms spawn ABOVE the island at
///     negative local Y and stay invisible until they cross in) and the
///     Foreground (the dock, the launcher, the chrome row, the nav, the
///     footer — always above the blossoms, z 2 over z 1 over z 0);
///   · the blossoms: the ✿ glyph at 15.5–29.5px, five theme-derived ink
///     variations (Primary/Secondary/Label mixes — never a per-theme
///     hardcode), 8.5–15s flights (12.5–18.5s Reduced), spawn band
///     58%–98.5% of the width, landing lanes at 44/44/12 inside the
///     usable rounded bottom, per-blossom Bézier + control-point
///     jitter, six timing profiles, signed rotation + flutter,
///     overlapping sway + weaker vertical, a restrained size envelope,
///     opacity that stays visible through the journey and fades near
///     its own destination;
///   · the schedule: at most 18 aloft (6 Reduced), 620–1420ms between
///     spawns with a 17% chance of an extra 800–2100ms quiet pause — a
///     naturally varying stream, never a fixed loop;
///   · Rust owns EVERYTHING: the RNG (xoshiro256**, entropy-seeded,
///     deterministic `with_seed` for the tests — no dependency added),
///     the geometry model (measured from the tao window every tick,
///     never fixed screen coordinates; a geometry change never wipes
///     the flying population — only the NEXT spawns ride the fresh
///     measurements), the lifecycle (ONE bounded tick loop for
///     the whole sidebar — never a worker per blossom; the pause rules
///     for the hidden/minimised window and the off-screen island; the
///     instance culling and removal), while the Dioxus side renders
///     keyed spans and reads NO reactive signal inside the loop (the
///     control flows through a non-reactive mailbox, so a hover peek
///     never restarts the emitter);
///   · the modes ride the EXISTING Appearance settings plus the OS
///     reduced-motion preference (the new core adapter): "off" stops and
///     clears, the OS preference calms (v0.9.48 synced: the user's
///     reduce-motion toggle left the ladder — the per-surface waterfall
///     toggles speak for the blossoms now).
#[test]
fn v0940_three_layer_sidebar_falling_blossoms() {
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let ui_source = include_str!("../../netscope-gui/src/ui/mod.rs");
    let platform_source = include_str!("../src/platform/mod.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── The three layers ──────────────────────────────────────────────
    // The .sidebar element keeps only the island's geometry; the
    // surface paint moved to the background layer, the content padding
    // to the foreground layer — both inset to the rim so every existing
    // absolutely-positioned child keeps its exact pre-v0.9.40
    // coordinates.
    assert!(css_source.contains(
        ".sidebar { position: relative; width: var(--sidebar-width); flex: 0 0 var(--sidebar-width); display: flex; flex-direction: column; margin: var(--sidebar-float-gap); transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }"
    ));
    assert!(!css_source.contains(
        "margin: var(--sidebar-float-gap); padding: 18px 13px 15px; border: var(--sidebar-rim)"
    ));
    assert!(css_source.contains(
        ".sidebar-background-layer { position: absolute; inset: 0; z-index: 0; pointer-events: none; will-change: transform; border: var(--sidebar-rim) solid color-mix(in srgb, var(--secondary) 70%, transparent); border-radius: var(--sidebar-island-radius); corner-shape: squircle; background: var(--island);"
    ));
    // The midground: the ONLY clipping surface — inset to the rim's
    // inner face, rounded to the island's inner curve, pointer-inert.
    assert!(css_source.contains(
        ".sidebar-midground-layer { position: absolute; inset: var(--sidebar-rim); z-index: 1; overflow: hidden; border-radius: calc(var(--sidebar-island-radius) - var(--sidebar-rim)); pointer-events: none; }"
    ));
    assert!(css_source.contains(
        ".sidebar-foreground-layer { position: absolute; inset: var(--sidebar-rim); z-index: 2; display: flex; flex-direction: column; padding: 18px 13px 15px; }"
    ));
    // The blossom span: pure presentation, never a pointer target.
    // v0.9.53: the flight is CSS-driven — the span carries the baked
    // waypoints as custom properties and the shared keyframes animate
    // them; the flock wrapper owns the pause switch.
    assert!(css_source.contains(
        ".sidebar-petal { position: absolute; left: 0; top: 0; width: 0; height: 0; pointer-events: none; user-select: none; line-height: 1; will-change: transform, opacity; animation: petal-fall var(--d) linear both; animation-delay: var(--age); animation-play-state: var(--petal-play-state, running); }"
    ));
    assert!(css_source.contains(
        ".sidebar-petal-glyph { position: absolute; left: 0; top: 0; pointer-events: none; user-select: none; line-height: 1; font-size: var(--size); color: var(--fill); text-shadow: var(--glow); will-change: transform; animation: petal-spin var(--d) linear both; animation-delay: var(--age); animation-play-state: var(--petal-play-state, running); }"
    ));
    // The module is part of the GUI ui tree.
    assert!(ui_source.contains("pub mod petals;"));

    // The shell mounts the three layers in rendering order, and each
    // layer owns its component.
    assert!(shell_source.contains("use crate::ui::petals::{"));
    let sidebar_block = &shell_source[shell_source.find("pub fn Sidebar").unwrap()
        ..shell_source.find("pub fn WindowControlsIsland").unwrap()];
    // The three mounts ride the aside in RENDERING ORDER — Background
    // under Midground under Foreground (comment lines may sit between
    // the mounts, so the order is asserted positionally, not as one
    // contiguous string).
    let background_mount = sidebar_block.find("SidebarBackgroundLayer {}").unwrap();
    let midground_mount = sidebar_block
        .find("SidebarMidgroundLayer { control: petals }")
        .unwrap();
    let foreground_mount = sidebar_block.find("SidebarForegroundLayer {").unwrap();
    assert!(
        background_mount < midground_mount && midground_mount < foreground_mount,
        "the three layers must mount in rendering order"
    );
    assert!(sidebar_block.contains("petals: PetalControl,"));
    assert!(shell_source.contains("fn SidebarBackgroundLayer() -> Element {"));
    assert!(shell_source.contains("fn SidebarMidgroundLayer(control: PetalControl) -> Element {"));
    assert!(shell_source.contains("fn PetalEmitter(control: PetalControl) -> Element {"));
    assert!(shell_source.contains("fn SidebarForegroundLayer("));
    // The foreground keeps every existing element (the v0935 test owns
    // the dock/search/chrome-row contract) and receives the launcher
    // handler.
    assert!(shell_source.contains("on_open_search: EventHandler<()>,\n) -> Element {"));

    // ── The Rust-owned model (ui/petals.rs) ───────────────────────────
    // The glyph: the same BLACK FLORETTE the titlebar buttons ride.
    assert!(petals_source.contains("pub const PETAL_GLYPH: &str = \"\\u{273F}\";"));
    // The mode resolution ladder (v0.9.48 synced: the level's OFF rung
    // stops the emitter, the OS preference downgrades — the user's
    // reduce-motion toggle no longer touches the blossoms; the
    // per-surface waterfall toggles speak for them).
    assert!(petals_source.contains("pub fn resolve("));
    assert!(petals_source.contains("if animation_level == \"off\" {"));
    assert!(petals_source.contains("} else if system_prefers_reduced {"));
    assert!(!petals_source.contains("user_reduced_motion"));
    // The RNG: xoshiro256** seeded through splitmix64 — entropy in
    // production, deterministic under seed for the tests; no dependency.
    assert!(petals_source.contains("pub struct PetalRng {"));
    assert!(petals_source.contains("pub fn with_seed(seed: u64) -> Self {"));
    assert!(petals_source.contains("pub fn from_entropy() -> Self {"));
    assert!(petals_source.contains("fn splitmix64(seed_mix: &mut u64) -> u64 {"));
    assert!(!petals_source.contains("use rand"));
    // The geometry: measured, never fixed screen coordinates — the
    // zoom-probed mapping (viewport / scale − the two gaps), the
    // island's one constant width (v0.9.41 retired the ≤1080px 190px
    // step — the island is never narrower, only hidden), the inner
    // clip radius.
    assert!(petals_source.contains(
        "pub fn from_window(_viewport_w: f32, viewport_h: f32, ui_scale: f32) -> Self {"
    ));
    // v0.9.46: the shape builder was factored out (the content surface
    // rides it too) — the sidebar's entry still hands the ONE constant
    // width in, first argument.
    assert!(petals_source.contains("Self::with_dimensions(\n            Self::ISLAND_WIDTH,"));
    assert!(petals_source.contains("pub const ISLAND_WIDTH: f32 = 250.0;"));
    assert!(petals_source.contains("(viewport_h / scale - 2.0 * Self::FLOAT_GAP).max(0.0),"));
    assert!(
        petals_source.contains("pub const INNER_RADIUS: f32 = Self::ISLAND_RADIUS - Self::RIM;")
    );
    assert!(petals_source.contains("pub fn is_meaningful(&self) -> bool {"));
    // The invisible spawn region: 100% above the top edge, the
    // upper-right source band, the height-scaled vertical reach.
    assert!(petals_source.contains("let spawn_x0 = 0.58 * width;"));
    assert!(petals_source.contains("let spawn_x1 = 0.985 * width;"));
    assert!(petals_source.contains(
        "let start_y = -rng.between(geometry.spawn_above_min, geometry.spawn_above_max);"
    ));
    // The landing lanes: probabilities, never quotas.
    assert!(petals_source.contains("pub fn lane(&mut self) -> LandingLane {"));
    assert!(petals_source.contains("if roll < 0.44 {"));
    assert!(petals_source.contains("} else if roll < 0.88 {"));
    assert!(
        petals_source.contains("pub fn landing_bounds(&self, lane: LandingLane) -> (f32, f32) {")
    );
    // The Normal profile: 18 aloft, 620–1420ms spawns, the 17% quiet
    // pause, 8.5–15s flights; the Reduced profile: 6 aloft, 2600–4100ms,
    // 12.5–18.5s, 58% sway.
    assert!(petals_source.contains("max_petals: 18,"));
    assert!(petals_source.contains("spawn_interval_ms: (620, 1420),"));
    assert!(petals_source.contains("quiet_pause_ms: (800, 2100),"));
    assert!(petals_source.contains("quiet_chance: 0.17,"));
    assert!(petals_source.contains("flight_secs: (8.5, 15.0),"));
    assert!(petals_source.contains("max_petals: 6,"));
    assert!(petals_source.contains("spawn_interval_ms: (2600, 4100),"));
    assert!(petals_source.contains("flight_secs: (12.5, 18.5),"));
    assert!(petals_source.contains("sway_factor: 0.58,"));
    // The motion: the per-blossom Bézier with direction-aware,
    // jittered, clamped control points; six timing profiles.
    assert!(petals_source.contains("pub fn spawn_petal("));
    assert!(petals_source.contains("let t1 = rng.between(0.18, 0.38);"));
    assert!(petals_source.contains("let t2 = rng.between(0.66, 0.88);"));
    assert!(petals_source.contains("fn cubic_bezier("));
    assert!(petals_source.contains("pub enum PetalEasing {"));
    assert!(petals_source.contains("PetalEasing::ModulatedDrift"));
    // The rotation: random direction, 95°–285° total spin, 9°–28°
    // flutter; the appearance: 15.5–29.5px glyphs, the restrained size
    // envelope, 0.52–0.88 peak opacity, the late fade.
    assert!(petals_source.contains("let rotation_total = rng.sign() * rng.between(95.0, 285.0);"));
    assert!(petals_source.contains("flutter_amplitude: rng.between(9.0, 28.0),"));
    assert!(petals_source.contains("glyph_size: rng.between(15.5, 29.5),"));
    assert!(petals_source.contains("peak_opacity: rng.between(0.52, 0.88),"));
    // v0.9.46: the faster entry halved the fade-in window (the
    // v0.9.40 band reached 0.16 of the flight).
    assert!(petals_source.contains("fade_in_end: rng.between(0.035, 0.085),"));
    assert!(petals_source.contains("scale_base: rng.between(0.86, 1.22),"));
    // The lifecycle: the pure advance step (age, cull, cap, spawn) and
    // the invalidation rules. v0.9.53: the advance step reports only
    // whether the POPULATION changed — the flight itself runs in CSS
    // (petal_css bakes the whole trajectory once), so no frames come
    // back and the emitter writes the span list only on membership
    // changes.
    assert!(petals_source.contains(
        "pub fn advance(&mut self, dt: Duration, rng: &mut PetalRng, palette: &PetalPalette) -> bool {"
    ));
    assert!(petals_source.contains(".retain(|instance| instance.age.as_secs_f32()"));
    assert!(petals_source.contains("< instance.motion.duration_secs);"));
    assert!(petals_source.contains("pub fn set_mode(&mut self, mode: PetalMotionMode) {"));
    assert!(petals_source.contains("pub fn set_geometry(&mut self, geometry: PetalGeometry) {"));
    // v0.9.43: the never-called `clear` method was retired (the mode
    // change and the advance() guards already clear); the clearing that
    // ships is the one `set_mode` and the Off/too-small guards own.
    assert!(!petals_source.contains("pub fn clear(&mut self) {"));
    // The palette: five theme-derived variations, never a per-theme
    // hardcode; the baked css is pure presentation. v0.9.104: the
    // palette also derives the WEATHER INK from the theme's own TEXT
    // token (the petals' recipe applied to the weather — see
    // `v0104_the_theme_driven_weather_inks`).
    assert!(petals_source.contains(
        "pub fn from_tokens(primary: &str, secondary: &str, label: &str, text: &str) -> Self {"
    ));
    assert!(petals_source.contains(
        "pub fn petal_css(motion: &PetalMotion, age: Duration, palette: &PetalPalette) -> String {"
    ));
    // The in-file test battery (spawn band, lane distribution, motion
    // variety, opacity arc, lifecycle caps, invalidation, reduced
    // profile, palette, RNG determinism).
    assert!(petals_source.contains("fn landing_lanes_follow_the_reference_distribution()"));

    // ── The Dioxus integration (shell.rs) ─────────────────────────────
    // ONE bounded tick loop for the whole sidebar — never a worker per
    // blossom; a lazy ~120ms wake when the sky is empty, tightening to
    // ~16ms while blossoms fly (v0.9.53: the loop only schedules spawns,
    // culls expiries and keeps the WINDOW painting — the flight runs in
    // CSS, so the old ~33ms render cadence is gone). The use_future
    // constructor stays re-runnable (each run clones its captures into
    // the future instead of moving them out of the closure).
    assert!(shell_source.contains("use_future(move || {"));
    assert!(shell_source.contains("let mailbox = mailbox_for_loop.clone();"));
    assert!(shell_source.contains("let desktop = desktop_for_loop.clone();"));
    assert!(shell_source.contains("let wait = if flying {"));
    assert!(shell_source.contains("Duration::from_millis(16)"));
    assert!(shell_source.contains("Duration::from_millis(120)"));
    assert!(shell_source.contains("desktop.window.request_redraw();"));
    assert!(!shell_source.contains("Duration::from_millis(33)"));
    // The geometry polls the REAL window (pure Rust side measurement).
    assert!(shell_source.contains("let window = desktop.window.inner_size();"));
    assert!(shell_source.contains("let factor = desktop.window.scale_factor();"));
    // v0.9.46: the surface picks the geometry mapping — the Sidebar
    // entry still rides from_window, the content entry for_content.
    assert!(shell_source.contains("PetalSurface::Sidebar => PetalGeometry::from_window("));
    assert!(shell_source.contains("PetalSurface::Content => PetalGeometry::for_content("));
    assert!(shell_source.contains("state.set_geometry(geometry);"));
    // The pause rules: hidden/minimised window and off-screen island
    // freeze the clock; Off parks and clears.
    assert!(shell_source.contains("desktop.window.is_visible()"));
    assert!(shell_source.contains("!desktop.window.is_minimized();"));
    assert!(shell_source.contains("let running = control.shown"));
    assert!(shell_source.contains("state.set_mode(control.mode);"));
    assert!(shell_source.contains("let changed = state.advance(dt, &mut rng, &control.palette);"));
    // The churn fix: a NEW petal's css is baked ONCE at spawn and never
    // rewritten while it lives (the v0.9.53 first cut recomputed every
    // span's --age on every population write — restarting ~45 animations
    // per spawn and drifting the WebProcess at ~58MB/min, measured).
    assert!(petals_source.contains("css: petal_css(&motion, Duration::ZERO, palette),"));
    assert!(shell_source.contains(
        "let resume_emit = !rendered_any\n                    && (!state.petals.is_empty()\n                        || !state.garden.is_empty()\n                        || state.snowbank.is_some());"
    ));
    assert!(shell_source.contains("state.rebake_spans(&control.palette);"));
    // The control mailbox: non-reactive, so prop changes never restart
    // the loop — the loop reads no Dioxus signal at all.
    assert!(shell_source.contains(
        "let control_mailbox = use_signal(|| Arc::new(Mutex::new(PetalControl::default())));"
    ));
    assert!(shell_source.contains("if *slot != control {"));
    assert!(shell_source.contains("let mailbox_for_loop = control_mailbox.read().clone();"));
    // The render: keyed spans driven by the population signal — written
    // ONLY when the population changes (never per tick; the flight
    // animates in the CSS keyframes) — the ✿ glyph, the presentation
    // baked by the model.
    assert!(shell_source.contains("let population = use_signal(Vec::<PetalSpan>::new);"));
    assert!(shell_source.contains("state.span_list().to_vec()"));
    assert!(shell_source.contains("population_sink.set(spans);"));
    assert!(shell_source.contains("key: \"{span.id}\","));
    assert!(
        shell_source.contains(
            "\"seaweed-perennial\"\n                    } else if span.snowbank {\n                        // v0.9.100: the snowstorm's own settled ground —\n                        // a bottom-anchored bank, never the waypoint\n                        // flight.\n                        \"snowbank\"\n                    } else if span.lightning {"
        )
    );
    assert!(shell_source.contains("style: \"{span.css}\","));
    assert!(shell_source.contains("\"{PETAL_GLYPH}\""));
    // No browser-side anything in the petal path (the emitter's doc
    // comment NAMES the forbidden APIs while the CODE never touches
    // them, so the negative assertions scope to the emitter's code).
    let emitter_code = &shell_source[shell_source
        .find("fn PetalEmitter(control: PetalControl) -> Element {")
        .unwrap()..];
    assert!(!emitter_code.contains("document::eval"));
    assert!(!emitter_code.contains("setInterval"));
    assert!(!emitter_code.contains("ResizeObserver"));
    assert!(!petals_source.contains("Math.random"));

    // ── The app shell wiring ──────────────────────────────────────────
    // v0.9.46: the import picks up PetalSurface too; v0.9.54 adds
    // WaterfallKind (the animation family).
    assert!(app_source.contains(
        "petals::{PetalControl, PetalMotionMode, PetalPalette, PetalSurface, WaterfallKind},"
    ));
    assert!(app_source.contains(
        "let system_reduced_motion = use_signal(crate::platform::system_prefers_reduced_motion);"
    ));
    // v0.9.48: the resolve call is ungated by the retired rain master —
    // the per-surface modes gate on the level's OFF rung and the
    // sidebar/content waterfall toggles.
    assert!(app_source.contains("let base_petal_mode = PetalMotionMode::resolve(\n        &current_settings.animation_level,\n        *system_reduced_motion.read(),\n    );"));
    assert!(app_source.contains("let petal_control = PetalControl {"));
    assert!(app_source.contains(
        "palette: PetalPalette::from_tokens(&token.primary, &token.secondary, &token.label, &token.text),"
    ));
    assert!(app_source.contains("petals: petal_control,"));
    // The OS reduced-motion adapter (the core's platform module).
    assert!(platform_source.contains("pub fn system_prefers_reduced_motion() -> bool {"));
    assert!(
        platform_source
            .contains("&[\"get\", \"org.gnome.desktop.interface\", \"enable-animations\"]")
    );
    assert!(
        platform_source.contains("\"--group\", \"KDE\", \"--key\", \"AnimationDurationFactor\"")
    );
}

/// v0.9.41 — three field-report refinements over the v0.9.40 island:
///   · a window resize NEVER resets the falling-blossom animation: every
///     blossom's whole trajectory (spawn, landing, both control points,
///     easing, duration) was fully generated at spawn and never mutates,
///     so the flying population sails through resizes and only the NEXT
///     spawns are drawn against the fresh measurements;
///   · the hide-sidebar toggle stays rendered while narrow — DISABLED
///     and click-inert (v0.9.41 briefly unmounted it, v0.9.42 keeps the
///     dimmed button as the landmark of where to hover for the reveal);
///     the full-height hover lane keeps its peek reveal, and the button
///     goes live again once the window grows back past 900px;
///   · the sidebar's horizontal THREE-state ladder (250px default /
///     190px narrower ≤1080px / auto-hide ≤880px) is now TWO states: the
///     panel keeps its full 250px width at every window size (it only
///     ever resizes vertically) and the auto-hide regime begins directly
///     below 900px — the v0.9.41 1080px boundary pulled back down (the
///     field report: at 1080px the panel hid even at half a typical
///     1920px display).
#[test]
fn v0941_petals_survive_resizes_toggle_hides_with_narrow_island() {
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 1: a resize never resets the animation ────────────────────
    // The emitter's geometry setter stores the fresh measurements and
    // NEVER touches the flying population: no change detection, no
    // clear — the retired v0.9.40 wipe is gone from the source.
    // v0.9.99: RainWeather::advance joined the file ABOVE the emitter —
    // anchor the slice's end on the emitter's own rebake (the next fn
    // after set_geometry) so the weather's advance never truncates it.
    let set_geometry_block = &petals_source[petals_source
        .find("pub fn set_geometry(&mut self, geometry: PetalGeometry) {")
        .unwrap()
        ..petals_source.find("pub fn rebake_spans(").unwrap()];
    assert!(set_geometry_block.contains("self.geometry = Some(geometry);"));
    assert!(
        !set_geometry_block.contains("clear"),
        "set_geometry must never disturb the flying population"
    );
    // The policy is documented at the setter and carried by the shell's
    // polling loop comment.
    assert!(petals_source.contains("NEVER disturbs the flying population"));
    assert!(shell_source.contains("NEVER wipes\n                // the flying population"));
    // The in-file battery locks the behaviour: survivors keep their
    // exact immutable endpoints through a resize, only post-resize
    // spawns land inside the fresh geometry, and the too-small island
    // still parks the emitter cleanly.
    assert!(petals_source.contains(
        "fn resizes_keep_the_flying_population_and_only_new_spawns_ride_the_fresh_geometry()"
    ));
    // The bloom emitter's ages freeze while hidden (the narrow auto-hide),
    // so a returning panel resumes mid-flight — the pause path stays.
    assert!(shell_source.contains("let running = control.shown"));

    // ── Item 2: the toggle stays rendered while narrow ───────────────
    // v0.9.41 hid the button with the auto-hidden sidebar; v0.9.42 keeps
    // it RENDERED but DISABLED — always on the seam, click-inert while
    // narrow (the landmark of where to hover for the reveal), live
    // again at wide windows. The lane's own handlers never change.
    let hover_zone_block = &app_source[app_source.find("class: \"sidebar-hover-zone\"").unwrap()..];
    // The button is ALWAYS rendered — the v0.9.41 conditional guard is
    // gone — and carries the disabled flag bound to the narrow regime.
    assert!(
        !hover_zone_block.contains("if !window_narrow_now {"),
        "the collapse toggle must stay rendered in every regime"
    );
    let disabled_flag = hover_zone_block
        .find("disabled: window_narrow_now,")
        .unwrap();
    let toggle = hover_zone_block
        .find("class: \"sidebar-collapse-toggle\"")
        .unwrap();
    assert!(
        disabled_flag > toggle,
        "the collapse toggle must be disabled while the window is narrow"
    );
    // The lane's own handlers stay mounted in every regime.
    assert!(
        hover_zone_block
            .contains("onmouseenter: move |_: MouseEvent| on_seam_mouse_enter.call(()),")
    );
    assert!(
        hover_zone_block
            .contains("onmouseleave: move |_: MouseEvent| on_seam_mouse_leave.call(()),")
    );
    // The narrow watcher reports below 900px (v0.9.42 pulled the
    // v0.9.41 1080px boundary down — the field report's "too early").
    assert!(app_source.contains(
        "const report = () => dioxus.send(window.innerWidth <= 900 ? \"narrow\" : \"wide\");"
    ));
    // The disabled landmark is styled like every other disabled control.
    assert!(css_source.contains(".sidebar-hover-zone > .sidebar-collapse-toggle:disabled { opacity: .45; cursor: not-allowed; filter: saturate(.6); }"));
    assert!(css_source.contains(".sidebar-hover-zone > .sidebar-collapse-toggle:hover:not(:disabled) { color: var(--secondary);"));

    // ── Item 3: no narrower sidebar width — two states only ───────────
    // The one width token, at every window size.
    assert!(css_source.contains("--sidebar-width: 250px;"));
    assert!(!css_source.contains("--sidebar-width: 190px"));
    assert!(!css_source.contains(":root { --sidebar-width: 190px; }"));
    // The midground geometry mirrors the one-width island.
    assert!(petals_source.contains("pub const ISLAND_WIDTH: f32 = 250.0;"));
    // v0.9.46: the shape builder factors the dimensions out — the
    // sidebar entry still hands the one constant width in.
    assert!(petals_source.contains("Self::with_dimensions(\n            Self::ISLAND_WIDTH,"));
    assert!(!petals_source.contains("viewport_w <= 1080.0"));
}

/// v0.9.42 — three field-report refinements over the v0.9.41 island:
///   · the hide-sidebar toggle is ALWAYS rendered, but while the window
///     is narrow it is DISABLED — dimmed, click-inert, the landmark of
///     where to hover for the reveal (with the v0.9.41 button gone, the
///     edge to bring the pointer to was invisible too);
///   · the factory default theme is Violet Purple, not Wedding Rose:
///     `Settings::default()` ships `violet-purple`, and a schema-6
///     migration rewrites the untouched factory `crystal-rose` onto the
///     new default while every explicit choice persists (Wedding Rose
///     itself stays in the catalogue);
///   · the narrow auto-hide boundary pulls back down to 900px (at
///     1080px the panel hid even at half a typical 1920px display —
///     "a bit too early"; the sidebar stays visible for smaller
///     windows still).
#[test]
fn v0942_disabled_toggle_landmark_violet_default_and_900px_boundary() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let settings_source = include_str!("../../netscope-core/src/model/settings.rs");
    let catalog_source = include_str!("../../netscope-core/src/theme/catalog.rs");
    let resolver_source = include_str!("../../netscope-core/src/theme/resolver.rs");

    // ── Item 1: the disabled toggle landmark ──────────────────────────
    // The button is rendered unconditionally inside the hover zone and
    // bound to the narrow regime through the DISABLED flag — never
    // through unmounting it.
    let zone = &app_source[app_source.find("class: \"sidebar-hover-zone\"").unwrap()
        ..app_source.find("if *search_open.read() {").unwrap()];
    assert!(zone.contains("disabled: window_narrow_now,"));
    assert!(!zone.contains("if !window_narrow_now {"));
    // The disabled paint + the hover/press guards ship in the CSS.
    assert!(css_source.contains(
        ".sidebar-hover-zone > .sidebar-collapse-toggle:disabled { opacity: .45; cursor: not-allowed; filter: saturate(.6); }"
    ));
    assert!(css_source.contains(
        ".sidebar-hover-zone > .sidebar-collapse-toggle:hover:not(:disabled) { color: var(--secondary);"
    ));
    assert!(css_source.contains(
        ".sidebar-hover-zone > .sidebar-collapse-toggle:active:not(:disabled) { transform: scale(.94); }"
    ));

    // ── Item 2: Violet Purple is the factory default theme ───────────
    // The fresh default ships the violet slug; the resolver's canonical
    // fallback and the catalogue entry carry the palette's real names.
    assert!(settings_source.contains("theme: \"violet-purple\".into(),"));
    assert!(!settings_source.contains("theme: \"crystal-rose\".into(),"));
    assert!(
        resolver_source.contains("by_slug(\"violet-purple\").expect(\"canonical default theme\")")
    );
    assert!(catalog_source.contains("slug: \"violet-purple\","));
    assert!(catalog_source.contains("name: \"Violet Purple\","));
    // The schema-6 migration flips the untouched factory default; every
    // explicit choice (and the catalogue's Wedding Rose entry) persists.
    assert!(settings_source.contains("if self.schema_version < 6 {"));
    assert!(settings_source.contains("if self.theme == \"crystal-rose\" {"));
    assert!(settings_source.contains("self.theme = \"violet-purple\".into();"));
    assert!(settings_source.contains("schema_version: 8,"));
    assert!(catalog_source.contains("name: \"Wedding Rose\","));

    // ── Item 3: the auto-hide boundary is 900px ───────────────────────
    assert!(app_source.contains(
        "const report = () => dioxus.send(window.innerWidth <= 900 ? \"narrow\" : \"wide\");"
    ));
    assert!(!app_source.contains("window.innerWidth <= 1080"));
    assert!(!app_source.contains("window.innerWidth <= 880"));
    // The two-state width policy is untouched by the boundary move.
    assert!(css_source.contains("--sidebar-width: 250px;"));
    assert!(!css_source.contains("--sidebar-width: 190px"));
}

/// v0.9.43 — the new product artwork + a zero-warning build:
///   · the ONE app icon everywhere is the NEW artwork — the purple
///     wireframe globe with its orbit ring and blossom ("Sakura" over
///     "NETSCOPE") swapped into `assets/icon.png`, so the window/
///     taskbar icon, the About brand artwork, the desktop-entry
///     artwork and the AppImage icon all change together through the
///     single embedded source; the previous artwork is gone outright
///     (the file was replaced, not added beside);
///   · four compiler warnings retired with ZERO behaviour change: the
///     narrow-window signal drops its needless `mut` (only the
///     watcher's own copy ever sets it), the vestigial per-blossom
///     `glow` field is removed (the palette's own five fixed glow
///     shadows are the real glow), the never-called
///     `PetalEmitterState::clear` is removed (`set_mode(Off)` and the
///     advance() guards already clear), and the preview-dump-only
///     palette accessors (`fill_string` / `glow_string`) compile only
///     under `cfg(test)` — so the test, debug and release profiles all
///     build warning-free;
///   · the truly unused dev-dependencies retired with them: the GUI's
///     tempfile/png and the TUI/launcher's tempfile were never used by
///     any target (only the core's tests use tempfile, the png crate
///     nothing) — newer cargo flags those as unused dependencies too,
///     so the dead declarations are gone and the workspace's png entry
///     went with them.
#[test]
fn v0943_new_artwork_and_a_zero_warning_build() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let gui_build = include_str!("../../netscope-gui/build.rs");
    let core_build = include_str!("../build.rs");
    let platform_icon = include_str!("../src/platform/icon.rs");
    let icon: &[u8] = include_bytes!("../../../assets/icon.png");

    // ── Item 1: the new artwork is THE one icon everywhere ──────────
    // The swapped file is a valid PNG whose bytes are exactly the new
    // artwork (FNV-1a over the whole file — the build scripts embed
    // these very same bytes as both the OS window icon and the in-app
    // About brand artwork, so one hash locks every appearance at once).
    assert!(icon.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]));
    let mut artwork_hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in icon {
        artwork_hash ^= u64::from(*byte);
        artwork_hash = artwork_hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    assert_eq!(
        artwork_hash, 0xe59b_7bbb_68c8_806f,
        "assets/icon.png is not the v0.9.43 artwork"
    );
    // The single-source embedding chain is untouched: both build
    // scripts still read the one icon.png, no second artwork file.
    assert!(core_build.contains("icon.png"));
    assert!(core_build.contains("app-icon.bin"));
    assert!(gui_build.contains("icon.png"));
    assert!(gui_build.contains("brand-icon-data-uri.txt"));
    assert!(platform_icon.contains("pub fn app_icon_bytes()"));

    // ── Item 2: the narrow signal needs no `mut` ─────────────────────
    // The render side only reads `window_narrow` (and hands a copy to
    // the watcher future, which is the one that sets it), so the
    // `unused_mut` warning is retired without touching the regime.
    assert!(app_source.contains("let window_narrow = use_signal(|| false);"));
    assert!(!app_source.contains("let mut window_narrow = use_signal(|| false);"));
    // The watcher's own copies still carry their `mut` (they set).
    assert!(app_source.contains("let mut window_narrow_for_watcher = window_narrow;"));
    assert!(app_source.contains("window_narrow_for_watcher.set(narrow);"));

    // ── Item 3: the petals module carries no dead code ───────────────
    // The vestigial per-blossom glow field (the palette owns the glow)
    // and its draw are gone; the palette's real glow accessor rides on.
    assert!(!petals_source.contains("pub glow: f32,"));
    assert!(!petals_source.contains("glow: rng.between"));
    assert!(petals_source.contains("pub fn glow(&self, index: u8) -> &str {"));
    // v0.9.53: petal_css bakes the glow once per blossom instead of the
    // retired per-frame render.
    assert!(petals_source.contains("palette.glow(motion.colour),"));
    // The never-called `clear` is gone; the surviving clearing paths
    // (a mode change, Off, a not-meaningful island) keep the guards.
    assert!(!petals_source.contains("pub fn clear(&mut self)"));
    assert!(petals_source.contains("pub fn set_mode(&mut self, mode: PetalMotionMode)"));
    assert!(petals_source.contains("self.petals.clear();"));
    // The preview-dump accessors compile only for the test harness —
    // the dump test itself still rides them verbatim.
    assert!(
        petals_source
            .contains("#[cfg(test)]\n    pub fn fill_string(&self) -> [&str; Self::COLOURS]")
    );
    assert!(
        petals_source
            .contains("#[cfg(test)]\n    pub fn glow_string(&self) -> [&str; Self::COLOURS]")
    );
    assert!(petals_source.contains("palette.fill_string(),"));
    assert!(petals_source.contains("palette.glow_string(),"));

    // ── Item 4: no unused dev-dependencies anywhere ─────────────────
    // The GUI/TUI/launcher never used their tempfile/png dev-deps (only
    // the core's tests use tempfile; the png crate nowhere at all) —
    // newer cargo flags those as unused dependencies, so the dead
    // declarations are gone while the core's used one stays.
    let gui_manifest = include_str!("../../netscope-gui/Cargo.toml");
    let tui_manifest = include_str!("../../netscope-tui/Cargo.toml");
    let launcher_manifest = include_str!("../../netscope-launcher/Cargo.toml");
    let core_manifest = include_str!("../Cargo.toml");
    let workspace_manifest = include_str!("../../../Cargo.toml");
    for manifest in [&gui_manifest, &launcher_manifest] {
        assert!(
            !manifest.contains("[dev-dependencies]"),
            "a dead dev-dep section ships"
        );
    }
    // v0.9.84: the TUI's tempfile dev-dep is BACK and USED — the
    // interaction tests sandbox HOME with a tempdir so the catalog writer
    // never touches the real profile.
    let tui_render_source = include_str!("../../netscope-tui/tests/tui_render.rs");
    if tui_manifest.contains("[dev-dependencies]") {
        assert!(tui_manifest.contains("tempfile = { workspace = true }"));
        assert!(tui_render_source.contains("tempfile::TempDir::new()"));
    }
    assert!(core_manifest.contains("[dev-dependencies]"));
    assert!(core_manifest.contains("tempfile = { workspace = true }"));
    assert!(!workspace_manifest.contains("png = \"0.17\""));
}

/// v0.9.44 — the theme rename + the cloud-manual-collapse package:
///   · the "Anta Baka" theme is RENAMED to "Solar Fury" everywhere —
///     catalogue slug+display name, the Persian display name, the
///     blueprint table and the settings schema-7 migration that maps
///     every stored "anta-baka" onto the new slug — with the palette
///     byte-for-byte unchanged (a field report: "rename the anta baka
///     theme to Solar Fury — it's prettier; don't change the colours,
///     only the name");
///   · the MANUAL hide-sidebar takes the SAME floating-cloud regime
///     the narrow auto-hide rides (a field report: "when the button is
///     pressed the sidebar should take the same cloud state — the
///     content never changes its size"): the collapsed panel is
///     absolute, off-flow, z-index 58; the hover peek slides it back as
///     an overlay cloud above the untouched content; the slide still
///     rides margin-inline-start so the flow↔cloud flip is continuous;
///   · the toggle button lights up while the panel is hidden — the
///     active-nav highlight family (the --selected background, the
///     --secondary glyph, the primary-tinted border), while the
///     narrow regime's disabled landmark keeps its dimmed look;
///   · the horizontal window floor: the shell's own 700px min-width
///     (the same number the tao LogicalSize hint carries) feeds the
///     WebView's minimum content size, so the width now holds like the
///     height always did;
///   · the dashboard island pairing follows the SCREEN: a second
///     resize watcher reports whether the window reaches 60% of the
///     display's width; paired (2-column) at/above it, single stacked
///     below — the retired fixed ≤880px breakpoint is gone;
///   · all four network islands swap their heading controls: the scan
///     pill rides the inline-start side, the prefix dropdown the
///     inline-end side (mirroring with the interface language, exactly
///     like every other action row).
#[test]
fn v0944_solar_fury_manual_cloud_highlighted_toggle_floor_pairing_and_scan_swap() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let catalog_source = include_str!("../src/theme/catalog.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let blueprint = include_str!("../../../agent/theming_system.md");

    // ── Item 1: the theme rename, colours untouched ──────────────────
    assert!(catalog_source.contains("slug: \"solar-fury\","));
    assert!(catalog_source.contains("name: \"Solar Fury\","));
    // The exact palette the old slug carried, byte for byte.
    assert!(catalog_source.contains(
        "\"#D52B35\", \"#F07832\", \"#FFD166\", \"#87D787\", \"#FFD166\", \"#D52B35\", \"#A69AA1\", \"#2D2029\","
    ));
    assert!(!catalog_source.contains("slug: \"anta-baka\","));
    assert!(!catalog_source.contains("name: \"Anta Baka\","));
    // The Persian display name follows the English one; the old arm is gone.
    assert!(i18n_source.contains("\"Solar Fury\" => \"خشم خورشید\","));
    assert!(!i18n_source.contains("\"Anta Baka\" => \"آنتا باکا\","));
    // The theme catalogue's table row rides the rename too (the table
    // lives in the pack's theming_system.md since the 4.7.0 re-cut).
    assert!(blueprint.contains("| `solar-fury` | Solar Fury |"));
    assert!(!blueprint.contains("| `anta-baka` | Anta Baka |"));
    // Schema 7 renames every stored "anta-baka" onto the new slug (a
    // rename, not a default flip — the chosen palette must survive).
    assert!(settings_source.contains("if self.schema_version < 7 {"));
    assert!(settings_source.contains("if self.theme == \"anta-baka\" {"));
    assert!(settings_source.contains("self.theme = \"solar-fury\".into();"));
    assert!(settings_source.contains("schema_version: 8,"));
    assert!(settings_source.contains("fn schema_seven_renames_anta_baka_onto_solar_fury()"));

    // ── Item 2: the manual collapse IS the cloud regime ──────────────
    // The collapsed panel leaves the flow exactly like the narrow
    // cloud: absolute, the full floating height, off the window's
    // inline-start edge, z-index 58 — and the slide still rides
    // margin-inline-start (the inset-inline-start: 0 anchor keeps the
    // flow↔cloud flip continuous, so the .34s curve carries the panel
    // out and back exactly as before).
    assert!(css_source.contains(
        ".app-body.sidebar-collapsed > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: 0; margin: 0; margin-inline-start: calc(-1 * (var(--sidebar-width) + 2 * var(--sidebar-float-gap))); z-index: 58; transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }"
    ));
    // The hover peek slides the cloud back as an OVERLAY above the
    // content — the content's size never changes while hidden.
    assert!(css_source.contains(
        ".app-body.sidebar-collapsed.sidebar-peek > .sidebar { margin-inline-start: var(--sidebar-float-gap); }"
    ));
    // The lane/toggle keep travelling with the regime.
    assert!(
        css_source
            .contains(".app-body.sidebar-collapsed .sidebar-hover-zone { inset-inline-start: 0; }")
    );
    assert!(css_source.contains(".app-body.sidebar-collapsed.sidebar-peek .sidebar-hover-zone { inset-inline-start: calc(var(--sidebar-float-gap) + var(--sidebar-width) - 18px); }"));

    // ── Item 3: the highlighted ACTIVE toggle ────────────────────────
    // While the panel is hidden the button wears the active-nav
    // highlight family (the --selected background, the --secondary
    // glyph, the primary-tinted border); the narrow disabled landmark
    // keeps its dimmed look through the :not(:disabled) guard.
    assert!(css_source.contains(
        ".app-body.sidebar-collapsed .sidebar-hover-zone > .sidebar-collapse-toggle:not(:disabled) { background: var(--selected); color: var(--secondary); border-color: color-mix(in srgb, var(--primary) 22%, transparent); }"
    ));
    assert!(css_source.contains(
        ".sidebar-hover-zone > .sidebar-collapse-toggle:disabled { opacity: .45; cursor: not-allowed; filter: saturate(.6); }"
    ));

    // ── Item 4: the horizontal window floor ─────────────────────────
    assert!(css_source.contains(".app-shell { min-width: 700px; }"));
    // The window builder's tao hint carries the same 700×460 pair.
    let main_source = include_str!("../../netscope-gui/src/main.rs");
    assert!(main_source.contains(
        "with_min_inner_size(dioxus::desktop::tao::dpi::LogicalSize::new(700.0, 460.0))"
    ));

    // ── Item 5: the pairing follows the SCREEN, 60% ──────────────────
    // A second WebView resize watcher reports the regime; the body
    // class carries its own segment (the sidebar literals verbatim).
    assert!(app_source.contains(
        "const report = () => dioxus.send(window.innerWidth >= 0.6 * screen.width ? \"paired\" : \"single\");"
    ));
    assert!(app_source.contains("let dashboard_paired = use_signal(|| true);"));
    assert!(
        app_source.contains(
            "let shell_body_class = format!(\"{app_body_class}{dashboard_regime_class}\");"
        )
    );
    assert!(app_source.contains("div { class: \"{shell_body_class}\","));
    assert!(app_source.contains("\" dashboard-single\""));
    // The stacking override is the class rule; the retired fixed
    // ≤880px stacking rule is gone (the media query's content-side
    // rules stay).
    assert!(css_source.contains(
        ".app-body.dashboard-single .dashboard-main-column { grid-template-columns: 1fr; }"
    ));
    assert!(!css_source.contains("@media (max-width: 880px) {\n  .dashboard-main-column"));
    assert!(css_source.contains("@media (max-width: 880px) {\n  .top-toolbar { display: flex; }"));

    // ── Item 6: the island heading controls swapped ─────────────────
    // In every one of the four network islands the scan pill rides
    // FIRST (the inline-start side), the prefix dropdown second —
    // mirroring with the interface language like every action row.
    for (scan, prefix) in [
        (
            "ScanToggle { running: settings.scan_global_providers",
            "PrefixIslandSelect { group: TargetGroup::GlobalNetwork",
        ),
        (
            "ScanToggle { running: settings.scan_inside_providers",
            "PrefixIslandSelect { group: TargetGroup::LocalNetwork",
        ),
        (
            "ScanToggle { running: settings.scan_global_sites",
            "PrefixIslandSelect { group: TargetGroup::GlobalSites",
        ),
        (
            "ScanToggle { running: settings.scan_inside_sites",
            "PrefixIslandSelect { group: TargetGroup::LocalSites",
        ),
    ] {
        let scan_pos = pages_source.find(scan).unwrap_or(usize::MAX);
        let prefix_pos = pages_source.find(prefix).unwrap_or(usize::MAX);
        assert!(
            scan_pos < prefix_pos,
            "the scan pill must ride before the prefix dropdown: {scan}"
        );
    }
}

/// v0.9.45 (اصلاح‌های میدانی) — six field-report fixes:
/// the manual hide fully hides before the hover peek re-arms; the hide
/// toggle rides ABOVE the peeked cloud; the narrow auto-hide SLIDES
/// instead of snapping; the window-control skin setting (sakura/mac)
/// returns with identical geometry; the islands scroll only through
/// their own scrollbar thumbs (the wheel belongs to the content page);
/// and the per-island pause resume no longer strands the other islands
/// — every island follows the global pause button again.
#[test]
fn v0945_full_hide_reveal_rearm_above_cloud_slide_skins_island_wheels_and_pause() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── Item 1: the manual hide FULLY hides first ────────────────────
    // The peek arming gate: after a hide (the seam toggle's collapse at
    // wide windows, the narrow regime's auto-hide) the hover reveal is
    // DISARMED for the slide's duration — the re-arm timer outruns the
    // .34s curve, so no re-hit-test mouseenter, mouseleave or grace
    // event can pull the cloud straight back open while the pointer is
    // still straddling the seam where the button sits.
    assert!(app_source.contains("const SIDEBAR_PEEK_REARM_MS: u64 = 480;"));
    assert!(app_source.contains("let mut peek_armed = use_signal(|| true);"));
    assert!(app_source.contains(
        "let peeking = sidebar_hidden_basis\n        && *peek_armed.read()\n        && (*sidebar_hover.read() || *seam_hover.read() || *peek_grace.read());"
    ));
    // The toggle's hide direction disarms and schedules the re-arm; the
    // expand direction re-arms at once.
    assert!(app_source.contains("if hidden_after {"));
    assert!(app_source.contains("peek_armed.set(false);\n            let mut rearm = peek_armed;"));
    // The narrow watcher (the AUTO hide) disarms the same way.
    assert!(app_source.contains("let mut peek_armed_for_watcher = peek_armed;"));
    assert!(app_source.contains("peek_armed_for_watcher.set(false);"));
    // The grace may only EXTEND an open peek — it must never OPEN one
    // from the closed, disarmed state (the spurious geometry-driven
    // leave would otherwise re-open the panel the moment the re-arm
    // lands).
    assert!(
        app_source.contains("|| !*peek_armed.read()\n        {\n            return;\n        }")
    );

    // ── Item 2: the toggle rides ABOVE the peeked cloud ──────────────
    // The lane drops its own z-index (z-index: auto — no stacking
    // context), so the toggle's own z-index (59) escapes and paints the
    // whole straddling button ON TOP of the floating cloud (58) — still
    // below the modal layers (60+). The retired lane z-index (55) and
    // the toggle's old 56 are gone from the sheet.
    assert!(!css_source.contains("width: 18px; z-index: 55;"));
    assert!(css_source.contains(
        ".sidebar-hover-zone > .sidebar-collapse-toggle { position: absolute; top: calc(46px + var(--sidebar-float-gap)); inset-inline-end: -11px; width: 22px; height: 22px;"
    ));
    assert!(css_source.contains("cursor: pointer; z-index: 59;"));
    assert!(!css_source.contains("cursor: pointer; z-index: 56;"));

    // ── Item 3: the narrow auto-hide SLIDES ──────────────────────────
    // The narrow cloud now parks through the SAME margin-inline-start
    // anchor the manual collapse rides (inset-inline-start: 0 + the
    // negative flow-gap margin), so the flow↔cloud regime flip
    // interpolates in BOTH directions and the .34s curve carries the
    // panel out and back — the retired inset-inline-start parking (the
    // snap the field report called "abrupt and fast") is gone.
    assert!(css_source.contains(
        ".app-body.sidebar-narrow > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: 0; margin: 0; margin-inline-start: calc(-1 * (var(--sidebar-width) + 2 * var(--sidebar-float-gap))); z-index: 58; transition: margin-inline-start .34s cubic-bezier(.25,.9,.3,1); }"
    ));
    assert!(css_source.contains(
        ".app-body.sidebar-narrow.sidebar-peek > .sidebar,\n.app-body.sidebar-narrow.sidebar-pinned > .sidebar { margin-inline-start: var(--sidebar-float-gap); }"
    ));
    assert!(!css_source.contains(
        ".app-body.sidebar-narrow > .sidebar { position: absolute; top: var(--sidebar-float-gap); bottom: var(--sidebar-float-gap); inset-inline-start: calc(-1 * (var(--sidebar-width) + var(--sidebar-float-gap)));"
    ));
    assert!(
        !css_source.contains(
            "transition: inset-inline-start .34s cubic-bezier(.25,.9,.3,1); z-index: 58;"
        )
    );

    // ── Item 4: the window-control family setting (normal / classic /
    // traffic) — v0.9.51 re-cut. The persisted field accepts exactly the
    // three families; every retired legacy value (including the v0.9.45
    // "flower" and "mac" skins) folds onto its successor.
    assert!(settings_source.contains("\"normal\" | \"classic\" | \"traffic\""));
    assert!(settings_source.contains(
        "fn window_control_style_accepts_the_three_families_and_folds_every_legacy_value()"
    ));
    assert!(settings_source.contains("if self.window_control_style == \"flower\" {"));
    assert!(settings_source.contains("if self.window_control_style == \"mac\" {"));
    // The shell picks the glyphs per family and carries the family class
    // on the row — the traffic marks are the ×/−/+ trio, the classic
    // marks the ×/– pair plus the v0.9.53 CSS-drawn maximise SQUARE
    // (the U+25A1 text glyph retired — its optical placement wanders
    // with the fallback font; see the .glyph-mark-square rules).
    // v0.9.51: the SETTING speaks (the material repaints the family,
    // never replaces it).
    assert!(shell_source.contains("WINDOW_CONTROL_TRAFFIC_CLOSE"));
    assert!(shell_source.contains("WINDOW_CONTROL_TRAFFIC_MAXIMISE"));
    assert!(shell_source.contains("WINDOW_CONTROL_TRAFFIC_MINIMISE"));
    assert!(shell_source.contains("WINDOW_CONTROL_CLASSIC_CLOSE"));
    assert!(shell_source.contains("WINDOW_CONTROL_CLASSIC_MINIMISE"));
    assert!(shell_source.contains("glyph-mark-square"));
    assert!(
        shell_source
            .contains("let row_class = format!(\"window-controls-row style-{effective_style}\");")
    );
    assert!(shell_source.contains("\"classic\" => \"classic\","));
    assert!(shell_source.contains("\"traffic\" => \"traffic\","));
    assert!(shell_source.contains("control_style: control_style.clone()"));
    // The Settings row offers the three families with translated labels.
    assert!(pages_source.contains("\"data-setting-id\": \"window-control-style\""));
    assert!(pages_source.contains("next.window_control_style=value;"));
    assert!(pages_source.contains("t.opt_control_normal.to_string()"));
    assert!(pages_source.contains("t.opt_control_classic.to_string()"));
    assert!(pages_source.contains("t.opt_control_traffic.to_string()"));
    assert!(i18n_source.contains("pub opt_control_normal: &'static str,"));
    assert!(i18n_source.contains("pub opt_control_classic: &'static str,"));
    assert!(i18n_source.contains("pub opt_control_traffic: &'static str,"));
    assert!(i18n_source.contains("opt_control_normal: \"Normal\","));
    assert!(i18n_source.contains("opt_control_classic: \"Classic\","));
    assert!(i18n_source.contains("opt_control_traffic: \"Traffic light\","));
    assert!(i18n_source.contains("opt_control_normal: \"نرمال\","));
    assert!(i18n_source.contains("opt_control_classic: \"کلاسیک\","));
    assert!(i18n_source.contains("opt_control_traffic: \"ترافیک لایت\","));
    // The family repaints are PURE paint changes: the same 21px hit
    // targets, the same gaps and dock box — the geometry rules stay
    // byte-for-byte, and each family block only restyles the buttons
    // it names.
    assert!(css_source.contains(".window-control { width: 21px; height: 21px;"));
    assert!(
        css_source
            .contains(".window-controls-row.style-traffic .window-control { border-radius: 50%; }")
    );
    assert!(css_source.contains(".window-controls-row.style-traffic .window-control.close { background: #ff5f57; color: #451210; }"));
    assert!(css_source.contains(".window-controls-row.style-traffic .window-control.maximise { background: #28c840; color: #0d3a12; }"));
    assert!(css_source.contains(".window-controls-row.style-traffic .window-control.minimise { background: #febc2e; color: #3f2d05; }"));
    assert!(css_source.contains(".window-controls-row.style-traffic .window-control .window-control-glyph { font-size: calc(11px * var(--font-scale, 1)); opacity: 0; transition: opacity .12s ease; }"));
    assert!(css_source.contains(".window-controls-row.style-traffic .window-control:hover .window-control-glyph { opacity: 1; }"));
    assert!(css_source.contains(".window-controls-row.style-traffic .window-control:hover { filter: brightness(.9); transform: none; }"));
    // The classic family under the Default material: the quiet Win7-style
    // plate — with the v0.9.51 optical fix (the close × and minimise –
    // read at 15px while the maximise □ keeps 12px, so all three read
    // equally — a field report).
    assert!(css_source.contains(".window-controls-row.style-classic .window-control .window-control-glyph { font-size: calc(12px * var(--font-scale, 1)); }"));
    assert!(css_source.contains(".window-controls-row.style-classic .window-control.close .window-control-glyph,\n.window-controls-row.style-classic .window-control.minimise .window-control-glyph { font-size: calc(15px * var(--font-scale, 1)); }"));
    // The app shell forwards the persisted family into the Sidebar.
    assert!(app_source.contains("control_style: current_settings.window_control_style.clone(),"));
    assert!(shell_source.contains("control_style: String,"));
    assert!(
        shell_source
            .contains("pub fn WindowControlsIsland(t: Texts, control_style: String) -> Element {")
    );

    // ── Item 5: the islands scroll only through their own scrollbars ──
    // A delegated document-level wheel listener intercepts every wheel
    // over the island scrollboxes (.region-scroll — the four network
    // islands — and .manage-item-list — the Settings manage islands),
    // cancels the native in-island scroll and carries the delta to the
    // page viewport: the mouse wheel moves the content page everywhere,
    // while each island scrolls only by dragging its painted thumb. The
    // painted track/thumb rules themselves stay untouched.
    assert!(app_source.contains("node.closest(\".region-scroll, .manage-item-list\")"));
    assert!(app_source.contains("event.preventDefault();"));
    // v0.9.46: the forwarding is FRAME-BATCHED — the deltas accumulate
    // and ONE requestAnimationFrame flush scrolls the page, so a
    // high-resolution wheel (or a momentum phase) never walks the page
    // in several small main-thread steps (the field report's jank).
    assert!(app_source.contains("requestAnimationFrame(flush)"));
    assert!(app_source.contains("page.scrollBy(pendingX, pendingY);"));
    assert!(app_source.contains("{ passive: false }"));
    assert!(css_source.contains(".region-scroll::-webkit-scrollbar-thumb {"));
    assert!(css_source.contains(".manage-item-list::-webkit-scrollbar-thumb {"));
    assert!(pages_source.contains("class: \"region-scroll\""));

    // ── Item 6: every island follows the global pause button again ───
    // The per-group unfreeze slots: a frozen-pill click turns ONLY the
    // clicked group's own flag on and sets its slot — the global pause
    // STAYS and the other three islands keep their saved flags; every
    // global toggle (the button or Ctrl+Space) clears the slots, so all
    // four islands follow the master again. The v0.9.32 zeroing of the
    // other groups' saved flags (the stranding bug) is gone for good.
    assert!(
        app_source.contains("let unfrozen_groups = use_signal(|| [false, false, false, false]);")
    );
    assert!(app_source.contains(
        "fn effective_scan_flags(\n    settings: &Settings,\n    paused: bool,\n    unfrozen: &ScanGroupFlags,\n) -> ScanGroupFlags {"
    ));
    assert!(app_source.contains("fn plain_scan_flags(settings: &Settings) -> ScanGroupFlags {"));
    assert!(app_source.contains("let on_pause = move |_| {\n        snapshot.with_mut(|state| state.paused = !state.paused);\n        unfrozen_groups_for_pause.set([false, false, false, false]);\n    };"));
    assert!(app_source.contains(
        "snapshot_for_shortcut.with_mut(|state| state.paused = !state.paused);\n                        unfrozen_groups_for_shortcut.set([false, false, false, false]);"
    ));
    // The scheduler keeps an unfrozen island's cadence alive while the
    // monitor is paused (only that island's providers ride the scan).
    // v0.9.61: the same start_scan call now also carries the tab-parking
    // viewer gate (scans_have_a_viewer) — the historical line shape lives
    // on, extended at its tail.
    assert!(app_source.contains("let scan_allowed = scan_flags.iter().any(|&on| on);"));
    assert!(
        app_source.contains(
            "if scan_due && scan_allowed && !current.is_running && scans_have_a_viewer {"
        )
    );
    assert!(
        app_source.contains("start_scan(settings, providers, snapshot, false, false, scan_flags);")
    );
    // start_scan carries the effective flags: the pause gate honours the
    // unfreeze and the probe set rides them (row retention keeps every
    // catalog row either way).
    assert!(app_source.contains(
        "if snapshot.read().is_running\n        || (snapshot.read().paused && !manual && !scan_flags.iter().any(|&on| on))\n    {\n        return;\n    }"
    ));
    assert!(app_source.contains("let results = scan_providers(&targets, &scan_config).await;"));
    // The manual refresh keeps its explicit full sweep (the plain saved
    // flags) exactly as before.
    assert!(app_source.contains("let flags = plain_scan_flags(&settings.read().clone());"));
    assert!(
        app_source.contains("let flags = plain_scan_flags(&settings_for_shortcut.read().clone());")
    );
    // The dashboard passes the slots down and every island's pill is
    // frozen only while the GLOBAL pause holds WITHOUT its slot.
    assert!(app_source.contains("unfrozen_groups } },"));
    assert!(pages_source.contains("let unfrozen = *unfrozen_groups.read();"));
    for index in 0..4 {
        assert!(
            pages_source.contains(&format!("frozen: snapshot.paused && !unfrozen[{index}],")),
            "island {index} must gate its pill on its own unfreeze slot"
        );
    }
    // A resume sets ONLY the clicked group's flag and its own slot — the
    // other three flags are never zeroed again (the stranding bug).
    assert!(pages_source.contains("next.scan_global_providers = true;\n        on_save.call(next);\n        unfrozen_groups.with_mut(|slots| slots[0] = true);"));
    assert!(pages_source.contains("next.scan_inside_providers = true;\n        on_save.call(next);\n        unfrozen_groups.with_mut(|slots| slots[1] = true);"));
    assert!(pages_source.contains("next.scan_global_sites = true;\n        on_save.call(next);\n        unfrozen_groups.with_mut(|slots| slots[2] = true);"));
    assert!(pages_source.contains("next.scan_inside_sites = true;\n        on_save.call(next);\n        unfrozen_groups.with_mut(|slots| slots[3] = true);"));
    for zeroed in [
        "next.scan_inside_providers = false;",
        "next.scan_global_sites = false;",
        "next.scan_inside_sites = false;",
        "next.scan_global_providers = false;",
    ] {
        assert!(
            !pages_source.contains(zeroed),
            "a per-group resume must never zero another group's saved flag any more: {zeroed}"
        );
    }
    // The resume path no longer touches the global pause at all (the
    // pause STAYS while the one island scans).
    assert!(
        !pages_source
            .contains("on_pause.call(());\n    });\n    let inside_providers_resume_settings")
    );
}

/// v0.9.46 — the field report's five asks, one test each:
///   · the AppImage bundles libxdo.so.4 (the friend's machine died at
///     launch with "error while loading shared libraries: libxdo.so.4");
///   · the finding menu sits in the window's VERTICAL CENTRE (it read a
///     bit high);
///   · the Animations island is BACK in Settings — the level select, the
///     reduced-motion toggle, and the two new switches: the blossom
///     waterfall gate (over BOTH the sidebar's and the content panel's
///     falling blossoms — v0.9.48 SPLIT it into the two per-surface
///     toggles) and the BLOSSOM PHYSICS toggle;
///   · the content page gained its OWN waterfall — the same three-layer
///     midground the sidebar island rides — plus the faster spawn entry
///     and the off-screen render cleanup;
///   · the blossom PHYSICS: a dragged or shaken window swings the flying
///     blossoms against the movement and they BOUNCE off the walls.
#[test]
fn v0946_bundled_xdo_centered_finding_animations_island_content_waterfall_and_physics() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let build_source = include_str!("../../../build.sh");
    let search_source = include_str!("../src/search.rs");

    // ── Item 1: libxdo (and since v0.9.53 libssl/libcrypto) rides INSIDE
    // the AppImage ───────────────────────────────────────────────
    // The bundling step copies every allowlisted leaf library the
    // binaries actually link into AppDir/usr/lib (plus one recursion
    // deep into those libraries' own leaf needs), and AppRun prepends
    // that directory to LD_LIBRARY_PATH — a machine without the
    // distro's xdotool/openssl runtime packages (the v0.9.53 field
    // report's Mint X11 friend: ldd said libxdo.so.4 / libssl.so.4 /
    // libcrypto.so.4 => not found) launches the AppImage cleanly.
    assert!(build_source.contains(
        "BUNDLE_LIB_PATTERNS=(\"libxdo.so.*\" \"libssl.so.*\" \"libcrypto.so.*\" \"libz.so.*\")"
    ));
    assert!(build_source.contains("mkdir -p \"$APPDIR/usr/lib\""));
    assert!(build_source.contains("cp -L \"$1\" \"$APPDIR/usr/lib/$2\""));
    assert!(build_source.contains("bundle_needed_libs \"$BUNDLED\""));
    // v0.9.67 note: the export moved into AppRun's loader-less FALLBACK
    // branch and gained heredoc escaping — the leaf-library path still
    // rides LD_LIBRARY_PATH exactly as v0.9.46 shipped it (the loader branch
    // uses --library-path instead, so our libc can never poison a host
    // child).
    assert!(build_source.contains(
        "export LD_LIBRARY_PATH=\"\\$HERE/usr/lib\\${LD_LIBRARY_PATH:+:\\$LD_LIBRARY_PATH}\""
    ));
    // The heavyweight platform libs stay system-provided by design — the
    // pattern list stays a small, explicit allowlist.
    assert!(!build_source.contains("libwebkit2gtk.so"));
    assert!(!build_source.contains("libgtk-3.so"));

    // ── Item 2: the finding menu centres vertically ───────────────────
    assert!(css_source.contains(
        ".finding-overlay { position: fixed; inset: 0; z-index: 80; display: flex; align-items: center; justify-content: center; padding: 24px;"
    ));
    assert!(
        !css_source.contains("align-items: flex-start; justify-content: center; padding: 14vh")
    );

    // ── Item 3: the Animations island is back ─────────────────────────
    // v0.9.48 synced: the level select is the RE-CUT ladder (full / half /
    // minimum / off — every rung a preset writer that syncs the two
    // per-surface waterfall toggles that replaced the v0.9.46 master
    // gate), and the reduced-motion toggle carries its scope line.
    // v0.9.53: the physics switch is RETIRED from this island (and the
    // settings model, the i18n tables and the settings search) with the
    // physics itself — see the v0953 contract.
    assert!(pages_source.contains("Island { title: t.animation_label.to_string(),"));
    assert!(pages_source.contains("\"data-setting-id\": \"animation-level\""));
    assert!(pages_source.contains("next.animation_level = value.clone();"));
    assert!(pages_source.contains("id: Some(\"reduced-motion\".to_string())"));
    assert!(pages_source.contains("next.reduced_motion=value;"));
    assert!(pages_source.contains("id: Some(\"sidebar-waterfall\".to_string())"));
    assert!(pages_source.contains("next.sidebar_waterfall = value;"));
    assert!(pages_source.contains("id: Some(\"content-waterfall\".to_string())"));
    assert!(pages_source.contains("next.content_waterfall = value;"));
    assert!(!pages_source.contains("id: Some(\"petal-physics\".to_string())"));
    // The persisted fields + the shipped ON defaults.
    assert!(settings_source.contains("pub sidebar_waterfall: bool,"));
    assert!(settings_source.contains("pub content_waterfall: bool,"));
    assert!(!settings_source.contains("pub petal_physics: bool,"));
    assert!(settings_source.contains("sidebar_waterfall: true,"));
    assert!(settings_source.contains("content_waterfall: true,"));
    assert!(
        settings_source.contains("fn v0946_blossom_switches_default_on_and_survive_round_trips()")
    );
    assert!(settings_source.contains("fn v0948_animation_ladder_migrates_and_round_trips()"));
    // The translated labels (EN + FA).
    assert!(i18n_source.contains("animation_level_label: \"Animation level\","));
    assert!(i18n_source.contains("sidebar_waterfall_label: \"Sidebar backdrop\","));
    assert!(i18n_source.contains("content_waterfall_label: \"Content backdrop\","));
    assert!(!i18n_source.contains("petal_physics_label"));
    assert!(i18n_source.contains("animation_level_label: \"شدت انیمیشن\","));
    assert!(i18n_source.contains("sidebar_waterfall_label: \"پس‌زمینهٔ سایدبار\","));
    assert!(i18n_source.contains("content_waterfall_label: \"پس‌زمینهٔ محتوا\","));
    // v0.9.48: the per-surface modes gate on the level's OFF rung over
    // their own toggles — the retired master-gate arm is gone for good.
    assert!(app_source.contains("mode: if level_all_off || !current_settings.sidebar_waterfall {"));
    assert!(app_source.contains("mode: if level_all_off || !current_settings.content_waterfall {"));
    assert!(!app_source.contains("let petal_mode = if current_settings.blossom_rain {"));
    // The island's rows are searchable settings again.
    assert!(
        search_source.contains("(t.animation_level_label, \"appearance\", \"animation-level\"),")
    );
    assert!(
        search_source
            .contains("(t.sidebar_waterfall_label, \"appearance\", \"sidebar-waterfall\"),")
    );
    assert!(
        search_source
            .contains("(t.content_waterfall_label, \"appearance\", \"content-waterfall\"),")
    );
    assert!(!search_source.contains("petal-physics"));
    assert!(search_source.contains("(t.reduced_motion, \"appearance\", \"reduced-motion\"),"));
    assert!(
        search_source
            .contains("(t.control_style_label, \"appearance\", \"window-control-style\"),")
    );

    // ── Item 4: the content page's own waterfall ───────────────────────
    // The same emitter serves the content panel's midground: the surface
    // picks the geometry mapping, the content box spans the viewport
    // beside the (possibly hidden) sidebar, and the shell mounts the
    // layer behind the page stack.
    assert!(petals_source.contains("pub enum PetalSurface {"));
    assert!(petals_source.contains("pub fn for_content("));
    assert!(petals_source.contains("let sidebar_footprint = if sidebar_in_flow {"));
    assert!(
        shell_source.contains("pub fn ContentMidgroundLayer(control: PetalControl) -> Element {")
    );
    assert!(shell_source.contains("class: \"content-midground-layer\","));
    assert!(shell_source.contains("PetalSurface::Content => PetalGeometry::for_content("));
    assert!(
        app_source.contains("ContentMidgroundLayer { control: content_petal_control.clone() }")
    );
    assert!(app_source.contains("surface: PetalSurface::Content,"));
    // The content population scales with the square root of the width
    // ratio (density, not area), capped at 1.6× the island's.
    assert!(petals_source.contains(
        "let density = (width / PetalGeometry::ISLAND_WIDTH)\n            .sqrt()\n            .clamp(1.0, 1.6);"
    ));
    // The CSS: the midground fills the content box, pointer-inert and
    // clipping. v0.9.107: the layer carries z-index: 0 — its own stacking
    // context, CONTAINING the v0.9.103 layer pin (the petals' z-index: 1,
    // the bank's z 0, the lightning's z 2), which otherwise escaped the
    // z-auto layer and painted the flakes ABOVE the page viewport (the
    // field report: «انگار جزیره‌ها پس‌زمینهٔ شفاف دارن که میشه دید
    // انیمیشن رو داخلشون»). The layer itself still paints at the
    // viewport's own level, so PURE TREE ORDER keeps the pages above the
    // waterfall while the pages' own fixed overlays (the dialogs, the
    // context menus, the select shields) keep escaping to the root
    // context, still above the floating cloud sidebar (z 58).
    assert!(css_source.contains(
        ".content-midground-layer { position: absolute; inset: 0; z-index: 0; overflow: hidden; pointer-events: none; }"
    ));
    // The v0.9.103 LAYER PIN itself stays exactly as shipped — the pin is
    // right INSIDE a containing layer now, never a leak again.
    assert!(css_source.contains(".sidebar-petal { position: absolute; left: 0; top: 0; width: 0; height: 0; pointer-events: none; user-select: none; line-height: 1; z-index: 1;"));
    assert!(css_source.contains(".main-area { position: relative; }"));
    assert!(css_source.contains(
        ".page-viewport { flex: 1; min-height: 0; overflow: auto; padding: 25px 30px 22px; position: relative; }"
    ));
    assert!(css_source.contains(".content-drag-strip { position: relative; }"));
    assert!(!css_source.contains(".page-viewport { flex: 1; min-height: 0; overflow: auto; padding: 25px 30px 22px; position: relative; z-index"));
    // The faster entry: the spawn band hugs the top edge, the ramp
    // tightened, the first control point dips deeper.
    assert!(
        petals_source.contains("let spawn_above_min = (5.0 * height_reference).clamp(3.0, 10.0);")
    );
    assert!(
        petals_source
            .contains("let spawn_above_max = (46.0 * height_reference).clamp(14.0, 70.0);")
    );
    assert!(petals_source.contains("next_spawn_in: Duration::from_millis(320),"));
    assert!(
        petals_source.contains("let v1 = rng.between(0.24, 0.46) + rng.between(-0.025, 0.045);")
    );
    // The off-screen cleanup: a surface hidden past its slide (600ms
    // grace) keeps no rendered spans — no composited layers, no repaint.
    assert!(shell_source.contains("let mut hidden_since: Option<Instant> = None;"));
    assert!(
        shell_source
            .contains("now.duration_since(hidden_since.unwrap()) > Duration::from_millis(600)")
    );

    // ── Item 5: v0.9.53 — the physics is RETIRED ──────────────────────
    // The v0.9.46 per-blossom damped swing, the wall bounce, the window
    // outer_position poll and the petal_physics setting are all GONE
    // (the field report measured the waterfalls at a 5–10 fps crawl and
    // asked for the physics to be deleted outright — see the v0953
    // contract for the CSS-driven flight that replaced it).
    assert!(!petals_source.contains("PetalSwing"));
    assert!(!shell_source.contains("outer_position"));
    assert!(!app_source.contains("physics: current_settings.petal_physics,"));
    // The in-file battery keeps the content mapping and the faster entry
    // (both survive the rewrite) and gains the CSS-baking battery.
    assert!(
        petals_source
            .contains("fn the_content_surface_maps_the_content_box_and_scales_its_population()")
    );
    assert!(petals_source.contains("fn the_spawn_entry_is_faster()"));
    assert!(petals_source.contains("fn the_flight_bakes_to_css_waypoints_that_track_the_model()"));
}

/// v0.9.48 field report — three polish asks, one test each:
///   · the sidebar island's shadow read as artificial with SHARP edges
///     ("one can see the shadow you put on the sidebar is very
///     artificial, its edges are sharp — soften it, it will be
///     prettier"): the one-step 0 8px 24px shadow became a FIVE-LAYER
///     stack over the same --card-shadow ink, every layer a LIGHT wide
///     step mixed over transparent (a 5px-blur 8% contact whisper, the
///     skirts spreading to 88px), so the composite fades smoothly over
///     a long distance and no single layer's cutoff is discernible;
///   · the drag handle's white LINE is the grab target ("the handle you
///     put for dragging the window has a white line — make the window
///     grabbable ON that white line and dragged; the handle's size, its
///     nice animation, the theme — nothing changes"): the onmousedown
///     drag handler moved from the 28px strip onto the .drag-grip pill
///     itself, in BOTH the main shell and the setup screen — the strip's
///     height, the pill's size, the hover glow and the tooltip all ride
///     untouched, and the grab/grabbing cursors follow the pill;
///   · the Animations island is re-cut ("the animation level option —
///     change it: full means all animations by default; half only turns
///     off the content panel's blossom waterfall; necessary or minimum
///     only turns the waterfall off in BOTH the sidebar and the content
///     panel; off turns ALL the animations off. Reduce motion is for
///     disabling things like the dropdown open/close or the sidebar
///     hide/unhide and the button animations. Add options to turn the
///     sidebar's and the content's waterfall on and off SEPARATELY"):
///     the ladder is full / half / minimum / off, every rung a preset
///     writer that syncs the two per-surface toggles, the retired
///     v0.9.46 master gate migrates away (schema 8), reduce-motion
///     governs the UI micro-animations alone, and the off rung stays a
///     hard master gate that a re-enabled waterfall lifts to minimum.
#[test]
fn v0948_soft_shadow_grip_line_grab_re_cut_animation_ladder_and_reduce_motion_scope() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");

    // ── Item 1: the five-layer soft shadow ────────────────────────────
    // The whole stack rides the same --card-shadow ink (no new token, no
    // palette change), every layer a LIGHT wide step mixed over
    // transparent (the smallest is a 5px-blur 8% whisper, the skirts
    // spread to 88px) so the falloff composites into one long smooth
    // gradient — the tight dark contact rim the v0.9.48 first draft
    // carried read SHARPER than the old one-step shadow, so every layer
    // went light and wide instead.
    assert!(css_source.contains(
        "box-shadow: 0 2px 5px color-mix(in srgb, var(--card-shadow) 8%, transparent), 0 5px 12px color-mix(in srgb, var(--card-shadow) 12%, transparent),"
    ));
    assert!(css_source.contains(
        "0 10px 24px color-mix(in srgb, var(--card-shadow) 18%, transparent), 0 20px 44px color-mix(in srgb, var(--card-shadow) 24%, transparent), 0 32px 64px color-mix(in srgb, var(--card-shadow) 16%, transparent), inset 0 1px 0 color-mix(in srgb, var(--text) 7%, transparent);"
    ));
    // The retired one-step shadow is gone for good.
    assert!(!css_source.contains("box-shadow: 0 8px 24px var(--card-shadow), inset 0 1px 0"));

    // ── Item 2: the grip line is the grab target ──────────────────────
    // Both drag strips (the main shell's and the setup screen's) carry
    // the mousedown on the .drag-grip child itself; the strip keeps its
    // height and quiet look, the pill keeps its size, hover glow and
    // colour, and the cursors ride the pill. v0.9.50: the grip div also
    // carries the data-tip/aria hint pair (a field report: the bubble
    // should only float when the pointer is ON the handle — the strip's
    // shoulders stay quiet), so the pinned blocks include them.
    assert!(app_source.matches("onmousedown: move |_| {\n                                    let _ = content_drag_desktop.window.drag_window();\n                                },").count() >= 1);
    assert!(app_source.matches(
        "div {\n                                class: \"drag-grip\",\n                                \"data-tip\": \"{t.window_drag_hint}\",\n                                aria_label: \"{t.window_drag_hint}\",\n                                onmousedown: move |_| {\n                                    let _ = content_drag_desktop.window.drag_window();\n                                },\n                            }"
    ).count() >= 1);
    assert!(app_source.matches(
        "div {\n                        class: \"drag-grip\",\n                        \"data-tip\": \"{t.window_drag_hint}\",\n                        aria_label: \"{t.window_drag_hint}\",\n                        onmousedown: move |_| {\n                            let _ = drag_desktop.window.drag_window();\n                        },\n                    }"
    ).count() >= 1);
    // The strip itself carries NO drag handler and NO data-tip anymore —
    // the empty shoulders beside the line never moved the window and
    // never floated the hint bubble.
    assert!(!app_source.contains("class: \"content-drag-strip\",\n                            \"data-tip\": \"{t.window_drag_hint}\",\n                            aria_label: \"{t.window_drag_hint}\",\n                            onmousedown:"));
    assert!(!app_source.contains("class: \"content-drag-strip\",\n                    \"data-tip\": \"{t.window_drag_hint}\","));
    // The size, the animation and the theme ride untouched.
    assert!(css_source.contains(".content-drag-strip {\n  flex: none;\n  height: 28px;"));
    assert!(
        css_source.contains(".content-drag-strip .drag-grip {\n  width: 120px;\n  height: 7px;")
    );
    assert!(css_source.contains(".content-drag-strip .drag-grip:hover {\n  background: color-mix(in srgb, var(--primary) 60%, transparent);\n  width: 150px;\n}"));
    assert!(css_source.contains(
        ".content-drag-strip .drag-grip:active { cursor: grabbing; background: var(--primary); }"
    ));
    // The grab/grabbing cursors ride the pill, not the strip.
    assert!(
        css_source
            .contains("transition: background .16s ease, width .16s ease;\n  cursor: grab;\n}")
    );
    assert!(!css_source.contains(".content-drag-strip:active { cursor: grabbing; }"));
    // v0.9.49: the animation is the PILL's own — no strip-level hover or
    // active selector repaints it from the shoulders anymore.
    assert!(!css_source.contains(".content-drag-strip:hover .drag-grip"));
    assert!(!css_source.contains(".content-drag-strip:active .drag-grip"));

    // ── Item 3: the re-cut animation ladder ───────────────────────────
    // The four rungs round-trip through the settings model (the
    // in-file battery), the select writes the preset (level + both
    // toggles), the off rung is a hard master gate, and a waterfall
    // re-enabled under it lifts the ladder to minimum.
    assert!(settings_source.contains("pub animation_level: String,"));
    assert!(settings_source.contains("\"full\" | \"half\" | \"minimum\" | \"off\""));
    assert!(settings_source.contains("animation_level: \"full\".into(),"));
    assert!(settings_source.contains("if self.schema_version < 8 {"));
    assert!(settings_source.contains("\"reduced\" => self.animation_level = \"half\".into(),"));
    assert!(settings_source.contains("if !self.blossom_rain {"));
    assert!(settings_source.contains("#[serde(default, skip_serializing)]"));
    // The select's preset writer: every rung syncs the toggles.
    assert!(pages_source.contains("next.animation_level = value.clone();"));
    assert!(pages_source.contains("\"full\" => {\n                                next.sidebar_waterfall = true;\n                                next.content_waterfall = true;\n                            }"));
    assert!(pages_source.contains("\"half\" => {\n                                next.sidebar_waterfall = true;\n                                next.content_waterfall = false;\n                            }"));
    assert!(pages_source.contains("if value && next.animation_level == \"off\" {\n                        next.animation_level = \"minimum\".into();\n                    }"));
    // The ladder's options (EN + FA) and the reduce-motion scope line.
    assert!(i18n_source.contains("opt_anim_full: \"Full\","));
    assert!(i18n_source.contains("opt_anim_half: \"Half\","));
    assert!(i18n_source.contains("opt_anim_minimum: \"Minimum\","));
    assert!(i18n_source.contains("opt_anim_full: \"کامل\","));
    assert!(i18n_source.contains("opt_anim_half: \"نیمه\","));
    assert!(i18n_source.contains("opt_anim_minimum: \"حداقلی\","));
    assert!(i18n_source.contains(
        "reduced_motion_detail: \"Dropdowns, the sidebar slide and button motion turn instant\","
    ));
    assert!(i18n_source.contains(
        "reduced_motion_detail: \"دراپ‌داون‌ها، اسلایدِ سایدبار و حرکتِ دکمه‌ها بی‌درنگ می‌شوند\","
    ));
    // The shell: the off rung's hard master gate over each surface's own
    // toggle, and reduce-motion no longer feeding the petal ladder.
    assert!(
        app_source.contains("let level_all_off = current_settings.animation_level == \"off\";")
    );
    assert!(app_source.contains("mode: if level_all_off || !current_settings.sidebar_waterfall {"));
    assert!(app_source.contains("mode: if level_all_off || !current_settings.content_waterfall {"));
    assert!(!app_source.contains("reduced_motion,\n        *system_reduced_motion.read(),\n    )"));
    // The motion classes: reduce-motion and the off rung alone silence
    // the UI micro-animations — the retired "reduced" rung's class is
    // gone from the shell wiring.
    assert!(app_source.contains("let motion_class = if current_settings.reduced_motion {\n        \"reduced-motion\"\n    } else if current_settings.animation_level == \"off\" {\n        \"motion-off\"\n    } else {\n        \"motion-normal\"\n    };"));
    assert!(!app_source.contains("\"motion-reduced\""));
    // The retired rung's own CSS rule left with it (the class is never
    // emitted anymore); the two live arms stay.
    assert!(!css_source.contains(".motion-reduced *"));
    assert!(css_source.contains(
        ".motion-off *, .motion-off *::before, .motion-off *::after { animation: none !important;"
    ));
    // The resolve ladder: off stops, the OS preference downgrades, the
    // user toggle no longer speaks (its scope is the UI alone now).
    assert!(
        petals_source.contains(
            "pub fn resolve(animation_level: &str, system_prefers_reduced: bool) -> Self {"
        )
    );
    assert!(!petals_source.contains("user_reduced_motion"));
}

/// v0.9.49 — the drag-grip animation follows the grab onto the line, and the
/// MATERIAL STYLE system: one shared core resolver turns the active Sakura
/// tokens into Aero glass / Aqua enamel, one canonical `data-material`
/// attribute plus one material CSS variable block on the root shell drive
/// every rule, and the Transparency slider (0–100%, 1% steps, shipped 48%)
/// speaks both materials' own language — disabled but never reset under
/// Default.
#[test]
fn v0949_grip_animation_on_the_line_and_the_material_style_system() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let search_source = include_str!("../src/search.rs");
    let material_source = include_str!("../src/theme/material.rs");
    let theme_mod_source = include_str!("../src/theme/mod.rs");
    let tui_theme_source = include_str!("../../netscope-tui/src/theme.rs");

    // ── Item 0: the drag-grip animation plays only on the grip ────────
    // A field report: "the drag handle plays its animation wherever the
    // mouse moves on the top line — it should only play when the mouse is
    // on the handle and about to drag." The :hover glow/widening and the
    // :active colour ride .drag-grip's OWN states now; the strip-level
    // selectors are gone, the pill's size/curve/colours untouched.
    assert!(css_source.contains(".content-drag-strip .drag-grip:hover {"));
    assert!(css_source.contains(
        ".content-drag-strip .drag-grip:active { cursor: grabbing; background: var(--primary); }"
    ));
    assert!(!css_source.contains(".content-drag-strip:hover .drag-grip"));
    assert!(!css_source.contains(".content-drag-strip:active .drag-grip"));

    // ── Item 1: ONE shared material resolver owns the material logic ──
    // The typed three-member enum, the resolver that takes the theme
    // tokens + appearance + material + transparency, and the Default
    // baseline that resolves to an EMPTY variable block (the historical
    // Sakura surfaces ARE the material).
    assert!(material_source.contains("pub enum MaterialStyle {"));
    assert!(material_source.contains("pub fn resolve_material(\n    tokens: &ThemeTokens,\n    appearance: Appearance,\n    style: MaterialStyle,\n    transparency: u8,\n) -> MaterialTokens"));
    assert!(material_source.contains("MaterialStyle::Default => String::new(),"));
    assert!(
        theme_mod_source
            .contains("pub use material::{MaterialStyle, MaterialTokens, resolve_material};")
    );
    // The 24 catalogue records and their eight roles are untouched — the
    // material derives FROM the resolved tokens, never from theme names.
    assert!(!material_source.contains("\"violet-purple\" =>"));
    assert!(!material_source.contains("\"jade-dynasty\" =>"));
    assert!(material_source.contains("fn parse(token: &str) -> Rgb"));

    // ── Item 2: the settings model ───────────────────────────────────
    assert!(settings_source.contains("pub material_style: String,"));
    // v0.9.103: the shipped material is AQUA (the report: «سبک متریال
    // اکوا باشه … به صورت دیفالت») — the retired Default-baseline pin
    // never ships back.
    assert!(settings_source.contains("material_style: \"aqua\".into(),"));
    assert!(!settings_source.contains("material_style: \"default\".into(),"));
    assert!(settings_source.contains("\"default\" | \"aero\" | \"aqua\""));
    // v0.9.54: the Transparency percentage RETIRED with its slider (a
    // field report: "remove the transparency slider from the settings
    // and just apply 50% on both Aqua and Aero — I think it turns out
    // better") — the engine flies the FIXED 50% for both materials now
    // (MATERIAL_TRANSPARENCY_PERCENT), and a stored v0.9.53 file's dead
    // key self-heals on its next save.
    assert!(!settings_source.contains("pub transparency: u8,"));
    assert!(settings_source.contains("self.extra.remove(\"transparency\");"));
    assert!(material_source.contains("pub const MATERIAL_TRANSPARENCY_PERCENT: u8 = 50;"));
    // Fields are additive — the v0.9.48 schema stays 8, no migration.
    assert!(settings_source.contains("schema_version: 8,"));

    // ── Item 3: the root shell wiring — ONE canonical switch ──────────
    // Both shells (the main app and the first-run setup screen) resolve
    // the material from the SAME settings and publish it through the ONE
    // data-material attribute; the material's CSS variables append AFTER
    // the theme's own block so the surface overrides win the cascade.
    assert_eq!(
        app_source
            .matches("let material = resolve_material(")
            .count(),
        2,
        "both the main shell and the setup shell resolve the material"
    );
    assert_eq!(
        app_source
            .matches("\"data-material\": \"{material_slug}\"")
            .count(),
        2,
        "the canonical data-material attribute rides both root shells"
    );
    assert_eq!(
        app_source
            .matches("let theme_style = format!(\"{theme_style}{}\", material.css_vars);")
            .count(),
        2,
        "the material vars append after the theme block in both shells"
    );
    // No page or component branches on the material itself — rendering
    // never sees the material (the retired v0.9.49 is-default gate for
    // the slider was the pages' one consumer, and it left with it).
    assert!(!pages_source.contains("resolve_material"));
    assert!(!pages_source.contains("data-material"));
    // The TUI never resolves materials — its appearance is untouched.
    assert!(!tui_theme_source.contains("resolve_material"));
    assert!(!tui_theme_source.contains("MaterialStyle"));
    // v0.9.54: both shells resolve at the FIXED 50% — the retired
    // slider's one shipped answer.
    assert_eq!(
        app_source.matches("MATERIAL_TRANSPARENCY_PERCENT,").count(),
        3,
        "the import plus both material resolutions fly the fixed 50%"
    );

    // ── Item 4: the Settings rows ────────────────────────────────────
    // The Material Style select (exactly three options) and the shared
    // Transparency slider (0–100%, 1% step) live in the Theme & surfaces
    // island beside the mode row; Default disables the slider WITHOUT
    // resetting the saved value (the note under it says so).
    assert!(pages_source.contains("\"data-setting-id\": \"material-style\""));
    // v0.9.54: the Transparency slider RETIRED with its setting (the
    // engine's fixed 50% speaks instead) — no row, no disabled gate and
    // no note survive it.
    assert!(!pages_source.contains("\"data-setting-id\": \"transparency\""));
    assert!(pages_source.contains("aria_label: \"Material style\".to_string(), value: settings.material_style.clone(), options: material_options"));
    assert!(!pages_source.contains("min: \"0\", max: \"100\", step: \"1\","));
    assert!(!pages_source.contains("value: \"{settings.transparency}\","));
    assert!(!pages_source.contains("disabled: material_is_default,"));
    assert!(!pages_source.contains("range-disabled-note"));
    assert!(
        pages_source.contains("next.material_style = value;")
            || pages_source.contains("next.apply_material_preset(&value);")
    );
    assert!(!pages_source.contains("next.transparency=value.min(100);"));
    assert!(!pages_source.contains("MaterialStyle::from_str(&settings.material_style)"));
    assert!(
        !pages_source.contains("let material_is_default = material == MaterialStyle::Default;")
    );
    // The searchable settings follow the rows exactly.
    assert!(search_source.contains("(t.material_style_label, \"appearance\", \"material-style\")"));
    assert!(!search_source.contains("(t.transparency_label, \"appearance\", \"transparency\")"));

    // ── Item 5: the labels — EN + FA ─────────────────────────────────
    assert!(i18n_source.contains("material_style_label: \"Material style\","));
    assert!(i18n_source.contains("opt_material_default: \"Default\","));
    assert!(i18n_source.contains("opt_material_aero: \"Aero\","));
    assert!(i18n_source.contains("opt_material_aqua: \"Aqua\","));
    // v0.9.54: the Transparency labels retired with the slider (the
    // waterfall animation family labels arrive — pinned by the v0954
    // contract below).
    assert!(!i18n_source.contains("transparency_label: \"Transparency\","));
    assert!(i18n_source.contains("material_style_label: \"سبک متریال\","));
    assert!(i18n_source.contains("opt_material_default: \"پیش‌فرض\","));
    assert!(i18n_source.contains("opt_material_aero: \"آئرو\","));
    assert!(i18n_source.contains("opt_material_aqua: \"آکوا\","));
    assert!(!i18n_source.contains("transparency_label: \"شفافیت\","));

    // ── Item 6: the CSS materials ────────────────────────────────────
    // Aero: the frosted sidebar (backdrop blur, a FIXED material
    // property distinct from transparency), translucent islands with the
    // luminous upper rim, a STRONGER-blurred floating dropdown and glass
    // floating chrome. Aqua: glossy multi-stop enamel gradients, specular
    // top reflections, reflective rims, NEVER a backdrop blur (enamel,
    // not frosted). v0.9.80: the materials paint SURFACES ONLY — the
    // button/field/toggle/checkbox repaints and the window-controls ×
    // material ladder retired (the report: «دیگه تنظیمات دیگه رو عوض
    // نکنه … با عوض کردن متریال به aero میاد استایل دکمه هارو هم عوض
    // میکنه») — the v0980 battery pins the retirements.
    let material_css = css_source
        .split("THE MATERIAL STYLE SYSTEM")
        .nth(1)
        .expect("the material CSS section exists");
    // Aero's key surfaces.
    assert!(material_css.contains("[data-material=\"aero\"] .sidebar-background-layer {"));
    assert!(material_css.contains("[data-material=\"aero\"] .sidebar-background-layer {\n  background: var(--aero-island);\n  backdrop-filter: blur(12px);"));
    assert!(
        material_css
            .contains("[data-material=\"aero\"] .island {\n  background: var(--aero-island);")
    );
    assert!(material_css.contains("[data-material=\"aero\"] .sakura-select-list {\n  background: var(--aero-menu);\n  border-color: var(--aero-rim-strong);\n  backdrop-filter: blur(14px);"));
    // Aqua's key surfaces — the enamel gradient vocabulary in use.
    // v0.9.50: the sheen band rides over every gel and the panel body
    // became a three-stop ladder (--aqua-panel-c shades the base).
    assert!(material_css.contains("[data-material=\"aqua\"] .island {\n  background: linear-gradient(180deg, var(--aqua-sheen-a), var(--aqua-sheen-b) 44%), linear-gradient(180deg, var(--aqua-panel-a), var(--aqua-panel-b) 62%, var(--aqua-panel-c));"));
    // ── The material purity guards, on WHOLE RULE BLOCKS ─────────────
    // Parse every [data-material] rule (selector line(s) → body → closing
    // brace; comma-continuation selectors and one-line rules included) and
    // hold each block to the brief:
    //   · Aqua never frosts — no backdrop-filter in any aqua block;
    //   · the Aero islands never blur (the fixed-position shield);
    //   · transparency NEVER rides the CSS opacity property;
    //   · no material rule ever touches a geometry property;
    //   · v0.9.80: no material rule ever repaints a CONTROL (buttons,
    //     fields, toggles, checkboxes, window controls, selected rows) —
    //     the surfaces-only rule.
    let mut blocks: Vec<(bool, bool, String)> = Vec::new();
    let mut current: Option<(bool, bool, String)> = None;
    for line in material_css.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("[data-material=") {
            let is_aqua = trimmed.starts_with("[data-material=\"aqua\"]");
            let is_aero_island = trimmed.starts_with("[data-material=\"aero\"] .island");
            if let Some((aqua_flag, island_flag, body)) = current.as_mut() {
                // comma-separated selector continuation — re-select the
                // material flags, keep accumulating the shared body.
                *aqua_flag = is_aqua;
                *island_flag = is_aero_island;
                body.push_str(trimmed);
                body.push('\n');
                if trimmed.contains('{') && trimmed.contains('}') {
                    blocks.push(current.take().expect("rule block"));
                }
                continue;
            }
            let mut body = trimmed.to_string();
            body.push('\n');
            if trimmed.contains('{') && trimmed.contains('}') {
                blocks.push((is_aqua, is_aero_island, body));
            } else {
                current = Some((is_aqua, is_aero_island, body));
            }
            continue;
        }
        if let Some((_, _, body)) = current.as_mut() {
            body.push_str(trimmed);
            body.push('\n');
            if trimmed == "}" {
                blocks.push(current.take().expect("rule block"));
            }
        }
    }
    assert!(
        blocks.len() >= 24,
        "the material section parses into rule blocks (found {})",
        blocks.len()
    );
    for (is_aqua, is_aero_island, body) in &blocks {
        assert!(
            !body.contains("opacity:"),
            "a material rule rode the CSS opacity property:\n{body}"
        );
        if *is_aqua {
            assert!(
                !body.contains("backdrop-filter"),
                "an Aqua rule frosted with backdrop-filter:\n{body}"
            );
        }
        if *is_aero_island {
            assert!(
                !body.contains("backdrop-filter"),
                "the Aero island carries backdrop-filter (the dropdown shield):\n{body}"
            );
        }
        // v0.9.80: every control-geometry exception retired with the
        // control repaints themselves — no material block may carry ANY
        // geometry property now, window controls included.
        for forbidden in [
            "width:",
            "height:",
            "padding",
            "margin",
            "min-height",
            "gap:",
            "flex",
            "display:",
            "border-radius",
            "font-size",
        ] {
            assert!(
                !body.contains(forbidden),
                "a material rule changed geometry ({forbidden}):\n{body}"
            );
        }
        // v0.9.80: the surfaces-only guard — no material rule repaints a
        // control. The two window-controls-island SURFACE blocks (the
        // dock plate) are the one sanctioned chrome-surface mention.
        for forbidden_selector in [
            ".action-button",
            ".sakura-select-trigger",
            ".sakura-select-option",
            ".text-input",
            ".select-input",
            ".toggle-track",
            ".toggle-setting",
            ".nav-item",
            ".window-control ",
            ".window-control {",
            ".window-control:",
            ".window-control-glyph",
            ".install-option",
            ".install-choose-folder",
            ".update-icon-button",
            ".update-destination",
            ".uninstall-check",
            ".uninstall-row",
            ".uninstall-option",
            ".finding-row",
            ".window-dock-search",
            ".sidebar-collapse-toggle",
        ] {
            assert!(
                !body.contains(forbidden_selector),
                "a material rule repainted a control ({forbidden_selector}):\n{body}"
            );
        }
    }
    // Default is the ABSENCE of a material — no rule keys off it.
    assert!(!css_source.contains("[data-material=\"default\"]"));
    // v0.9.54: the retired Transparency slider took its scope-note class
    // with it — the base inert rule stays for any future disabled
    // slider, the note itself is gone.
    assert!(css_source.contains(".range-input:disabled { opacity: .42; cursor: not-allowed; }"));
    assert!(!css_source.contains(".range-disabled-note"));

    // ── Item 7: the resolver's own battery lives in material.rs ──────
    // 24 themes × Dark/Light × the three materials, the alpha walk with
    // the clamped floor, the palette-driven tint, dark-stays-dark /
    // light-stays-light, Aqua's glossy non-frosted spans and the
    // transparency blend — all pinned by the in-file unit tests.
    assert!(
        material_source.contains("fn every_theme_resolves_every_material_in_both_appearances()")
    );
    assert!(
        material_source
            .contains("fn aero_surfaces_are_translucent_and_transparency_walks_the_alpha()")
    );
    assert!(material_source.contains("fn aero_glass_follows_the_palette_and_dark_stays_dark()"));
    assert!(material_source.contains("fn aqua_is_glossy_enamel_not_frosted_glass()"));
    assert!(
        material_source.contains("fn aqua_dark_bodies_stay_dark_and_light_bodies_stay_light()")
    );
    assert!(material_source.contains("fn aqua_transparency_blends_enamel_toward_the_surface()"));
}

/// v0.9.50 — the field report: "very good, but aqua didn't quite come out
/// (aero's glassy feel is good) — polish aqua more; the search page needs
/// the material too; the window controls should follow the style — three
/// different window controls (sakura default / aqua: the mac mode, but
/// polished / aero: the Windows style), sizes unchanged and the
/// window-control setting never removed; and the drag handle's hover text
/// box should only show when the pointer is ON the handle".
#[test]
fn v0950_gel_controls_material_search_and_grip_hint_scoping() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let material_source = include_str!("../src/theme/material.rs");

    // ── Item 1: the grip's hint bubble rides the grip ITSELF ──────────
    // The data-tip/aria pair moved OFF the 28px strip onto the 120×7
    // line — the strip's empty shoulders never float the bubble; exactly
    // TWO hint attributes exist (the main shell's grip and the setup
    // screen's grip), and neither strip div carries one.
    assert_eq!(
        app_source
            .matches("\"data-tip\": \"{t.window_drag_hint}\",")
            .count(),
        2,
        "the drag hint rides exactly the two .drag-grip pills"
    );
    assert!(app_source.contains(
        "div {\n                                class: \"drag-grip\",\n                                \"data-tip\": \"{t.window_drag_hint}\",\n                                aria_label: \"{t.window_drag_hint}\","
    ));
    assert!(app_source.contains(
        "div {\n                        class: \"drag-grip\",\n                        \"data-tip\": \"{t.window_drag_hint}\",\n                        aria_label: \"{t.window_drag_hint}\","
    ));
    assert!(
        !app_source
            .contains("class: \"content-drag-strip\",\n                            \"data-tip\"")
    );
    assert!(
        !app_source.contains("class: \"content-drag-strip\",\n                    \"data-tip\"")
    );

    // ── Item 2 (v0.9.80 re-cut): the window controls NEVER speak the
    // material. The v0.9.50/v0.9.51 per-family × per-material repaint
    // ladder is RETIRED by the report: «الان تغیر متریال باعث تغیر چندتا
    // تنظیمات دیگه میشه اینو هم عوض کن که دیگه تنظیمات دیگه رو عوض
    // نکنه مثلا الان با عوض کردن متریال به aero میاد استایل دکمه هارو
    // هم عوض میکنه — اینو عوضش کن» — the PERSISTED setting picks the
    // family alone and owns the buttons' WHOLE look under every
    // material; the dock's plate alone keeps dressing (the CSS keys off
    // the root's data-material, no prop needed). The 21px hit targets,
    // the 8px gap, the dock box and the glyph span ride are untouched.
    let dock_block = &shell_source[shell_source.find("pub fn WindowControlsIsland").unwrap()..];
    assert!(!dock_block.contains("MaterialStyle::from_str"));
    assert!(!dock_block.contains("MaterialStyle::Aero => \"windows\","));
    assert!(!dock_block.contains("MaterialStyle::Aqua => \"mac\","));
    assert!(dock_block.contains("let effective_style = match control_style.as_str() {"));
    assert!(
        dock_block
            .contains("let row_class = format!(\"window-controls-row style-{effective_style}\");")
    );
    // v0.9.80: the dock takes NO material prop — the whole chain
    // (WindowControlsIsland / SidebarForegroundLayer / Sidebar) dropped
    // it with the repaints.
    assert!(
        shell_source
            .contains("pub fn WindowControlsIsland(t: Texts, control_style: String) -> Element {")
    );
    assert!(!shell_source.contains("material_style: material_style,"));
    assert!(!app_source.contains("material_style: current_settings.material_style.clone(),"));
    // The persisted SETTING stays: the model field, its three families
    // and its Settings row keep speaking — never removed.
    assert!(settings_source.contains("pub window_control_style: String,"));
    assert!(settings_source.contains("\"normal\" | \"classic\" | \"traffic\""));
    assert!(pages_source.contains("\"data-setting-id\": \"window-control-style\""));
    assert!(pages_source.contains("next.window_control_style=value;"));

    // NO material rule repaints ANY window-control family — the whole
    // ladder (aero × classic/normal/traffic, aqua × classic/normal/
    // traffic, the v0.9.53 gel circle) is gone.
    let material_css = css_source
        .split("THE MATERIAL STYLE SYSTEM")
        .nth(1)
        .expect("the material CSS section exists");
    for family in ["style-classic", "style-normal", "style-traffic"] {
        for material in ["aero", "aqua"] {
            assert!(
                !material_css.contains(&format!(
                    "[data-material=\"{material}\"] .window-controls-row.{family}"
                )),
                "a material rule repaints the {family} window-control family"
            );
        }
    }
    // The sizes never change: the base hit-target rules stay byte-for-byte.
    assert!(css_source.contains(".window-control { width: 21px; height: 21px;"));
    assert!(css_source.contains(".window-controls-island .window-controls-row { display: flex; align-items: center; gap: 8px; }"));

    // ── Item 3: Aqua's polish — the sheen vocabulary ──────────────────
    // The resolver gains the third panel stop (--aqua-panel-c) and the
    // SHEEN pair (--aqua-sheen-a/b — white-family at both ends, gloss
    // strength never walking with transparency), and the gel ladder's
    // own contrast opens wider; every major Aqua surface wears the sheen
    // over its body gradient.
    assert!(material_source.contains("--aqua-panel-c:{panel_c};"));
    assert!(
        material_source.contains("--aqua-sheen-a:{aqua_sheen_a};--aqua-sheen-b:{aqua_sheen_b};")
    );
    // v0.9.108: the v0.9.107 opaque-Aqua experiment is REVERTED — the
    // field report: «استایل aqua الان انیمیشن‌ها رو رد نمی‌کنه مثل
    // aero یعنی opeq شده قرار بود اینوطوری نشه». The gel ladder rides
    // `gel_colour` for EVERY stop (the primary/button repaints AND the
    // whole SURFACE family — panels, menus, control states), so under
    // Aqua the waterfall reads through the islands exactly like the
    // Aero glass does, while the v0.9.107 LAYERING fix (particles stay
    // UNDER the panels) is untouched.
    assert!(material_source.contains("gel_colour(lighten(base, 0.19), under),"));
    assert!(material_source.contains("gel_colour(darken(base, 0.30), under),"));
    assert!(!material_source.contains("surface_colour"));
    assert!(material_source.contains("let panel_b = gel_colour(panel_base, island);"));
    assert!(material_source.contains("let aqua_hover = gel_colour(hover, hover);"));
    assert!(material_source
        .contains("fn aqua_surfaces_stay_translucent_so_the_waterfall_shows_through()"));
    assert!(material_source.contains("fn aqua_gains_a_sheen_and_a_three_stop_panel_ladder()"));
    assert!(
        material_css.matches("var(--aqua-sheen-a)").count() >= 12,
        "the sheen band rides every major Aqua surface (found {})",
        material_css.matches("var(--aqua-sheen-a)").count()
    );
    assert!(material_css.contains("[data-material=\"aqua\"] .sidebar-background-layer {\n  background: linear-gradient(180deg, var(--aqua-sheen-a), var(--aqua-sheen-b) 44%), linear-gradient(180deg, var(--aqua-panel-a), var(--aqua-panel-b) 64%, var(--aqua-panel-c));"));

    // ── Item 4 (v0.9.80 re-cut): the finding menu's PLATES speak the
    // material — the input row and the kind-filter footer. The SELECTED
    // result row keeps its flat token fill (a row state is a control
    // state; controls never repaint).
    assert!(material_css.contains("[data-material=\"aero\"] .finding-input-row {\n  background: var(--aero-elevated);\n  box-shadow: inset 0 1px 0 var(--aero-top-rim);\n}"));
    assert!(!material_css.contains(".finding-row.selected {"));
    assert!(material_css.contains("[data-material=\"aqua\"] .finding-input-row {\n  background: linear-gradient(180deg, var(--aqua-sheen-a), var(--aqua-sheen-b) 42%), linear-gradient(180deg, var(--aqua-heading-a), var(--aqua-heading-b));"));
    assert!(material_css.contains("[data-material=\"aqua\"] .finding-kinds {\n  background: linear-gradient(180deg, var(--aqua-heading-a), var(--aqua-heading-b));"));
}

/// v0.9.51 — the field report: "after the last updates RAM usage has gone
/// way up — it suddenly went from 100 MB to a gigabyte, it's very important
/// you check it"; "in control style we should have three modes — normal /
/// classic / traffic light — and the material restyles each (normal + aqua
/// takes a glossy button look); the style changes the buttons' MODE, not
/// itself; in the classic (Windows 7-like) family the close and minimise
/// marks are small but the maximise mark is big — make them bigger";
/// "make the install and uninstall pages match these styles too, make the
/// setup page match too — add a style dropdown next to the setup dropdowns
/// and add the waterfall animation to setup".
#[test]
fn v0951_ram_controls_families_setup_and_install_material() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");

    // ── Item 1: the RAM regression — the per-frame DOM flush is GONE ──
    // v0.9.51 halved the per-frame churn with the dom_tick flush toggle;
    // v0.9.53 SUPERSEDED it: the field report's waterfalls still read a
    // 5–10 fps crawl, so the flight itself moved into CSS (the baked
    // waypoints + the petal-fall/petal-spin keyframes on the compositor)
    // and the flush toggle retired with the physics — there is no
    // per-frame inline-style write LEFT to halve. The emitter writes the
    // span list only when the population changes.
    let emitter_block = &shell_source[shell_source.find("fn PetalEmitter").unwrap()..];
    assert!(
        !emitter_block.contains("dom_tick"),
        "the retired v0.9.51 half-rhythm flush toggle is gone"
    );
    assert!(
        emitter_block.contains("let changed = state.advance(dt, &mut rng, &control.palette);"),
        "the tick reports only population membership changes"
    );
    assert!(
        emitter_block
            .contains("let wants_write = changed || mode_turned || kind_turned || resume_emit;"),
        "the span list is written only when the rendered population changed"
    );
    // The soft-shadow skirt is thinned (the five-stop read stays, the
    // extents shrink: 88px → 64px max blur) and the Aero backdrop
    // filters lose their saturate pass and soften their radii — the
    // per-frame allocation churn under the GPU/compositing path drops
    // with them.
    assert!(
        css_source.contains("0 32px 64px color-mix(in srgb, var(--card-shadow) 16%, transparent)")
    );
    assert!(
        !css_source.contains("0 44px 88px color-mix(in srgb, var(--card-shadow) 16%, transparent)")
    );
    assert!(!css_source.contains("backdrop-filter: blur(18px) saturate(1.35);"));
    assert!(!css_source.contains("backdrop-filter: blur(24px) saturate(1.4);"));
    assert!(!css_source.contains("backdrop-filter: blur(22px) saturate(1.35);"));
    assert!(!css_source.contains("backdrop-filter: blur(12px) saturate(1.3);"));
    assert!(css_source.contains("backdrop-filter: blur(12px);"));
    assert!(css_source.contains("backdrop-filter: blur(14px);"));
    // The sidebar island's background layer is composited (will-change)
    // so its expensive paint (the shadow skirt, Aero's backdrop filter)
    // happens once instead of on every petal-frame damage.
    assert!(css_source.contains(".sidebar-background-layer { position: absolute; inset: 0; z-index: 0; pointer-events: none; will-change: transform;"));

    // ── Item 2: the three control families under the Default material ─
    // "normal shows the buttons in the normal state, classic shows them
    // like the Windows buttons, traffic light shows them like macOS."
    // The classic optical fix rides the Default-material family AND the
    // Aero/Aqua repaints: the close × and minimise – read at 15px (the
    // v0.9.53 square mark carries the maximise button — see the v0953
    // contract — so the retired □ 12px text read is gone).
    assert!(css_source.contains(
        ".window-controls-row.style-classic .window-control.close .window-control-glyph,\n.window-controls-row.style-classic .window-control.minimise .window-control-glyph { font-size: calc(15px * var(--font-scale, 1)); }"
    ));
    // The traffic family keeps the v0.9.45 paint (renamed from style-mac).
    assert!(
        css_source
            .contains(".window-controls-row.style-traffic .window-control { border-radius: 50%; }")
    );
    // The normal family under the DEFAULT material needs NO rule of its
    // own — the base .window-control rules ARE its paint; only its
    // material repaints exist (Aero glass / Aqua gel), never a
    // bare-material rule (line-anchored check).
    assert!(!css_source.lines().any(|line| {
        line.trim_start()
            .starts_with(".window-controls-row.style-normal .window-control {")
    }));

    // ── Item 3: the setup screen ─────────────────────────────────────
    // The waterfall rides the setup: the CONTENT-surface midground mounts
    // as the app-body's first child (the requirements screen gained
    // position: relative so it paints above), the control maps the whole
    // viewport (no sidebar in flow) and the SAME settings speak (the
    // level's OFF rung, the content waterfall toggle, the physics feed).
    let setup_block = &app_source[app_source.find("fn RequirementsScreen").unwrap()..];
    assert!(setup_block.contains("let setup_petal_control = PetalControl {"));
    assert!(setup_block.contains("surface: PetalSurface::Content,"));
    assert!(setup_block.contains("sidebar_in_flow: false,"));
    assert!(setup_block.contains("setup_level_all_off"));
    assert!(setup_block.contains("!settings.content_waterfall"));
    // The midground rides INSIDE the island as its blossom stage — the
    // sidebar's exact three-layer reading, with every content block above.
    assert!(setup_block.contains("ContentMidgroundLayer { control: setup_petal_control.clone() }"));
    assert!(setup_block.contains("div { class: \"setup-blossom-stage\","));
    assert!(css_source.contains(".setup-blossom-stage { position: relative; display: flex; flex-direction: column; flex: 1; }"));
    assert!(css_source.contains(".setup-blossom-stage > .content-midground-layer { z-index: 1; }"));
    assert!(css_source.contains(".setup-blossom-stage > .env-columns,\n.setup-blossom-stage > .setup-footer,\n.setup-blossom-stage > .install-note { position: relative; z-index: 2; }"));
    assert!(css_source.contains(".requirements-screen { max-width: none; width: 100%; min-height: 100%; margin: 0; padding: 20px 24px 24px; position: relative; }"));
    // The STYLE dropdown: the fourth setup choice next to Language /
    // Theme / Default interface, applying the material LIVE through the
    // same preference writer (re-themes this screen in place).
    assert!(setup_block.contains("let material_options: Vec<(String, String)> = vec![\n        (\"default\".to_string(), t.opt_material_default.to_string()),"));
    assert!(
        setup_block.contains("next.apply_material_preset(&value);")
            || setup_block.contains("next.material_style = value;")
    );
    assert!(setup_block.contains("apply_preference(next);"));

    // ── Item 4 (v0.9.80 re-cut): the install & update SURFACES speak the
    // material; the checkbox faces and every other control keep their
    // theme paint (the surfaces-only rule).
    assert!(
        css_source.contains(
            "[data-material=\"aero\"] .install-dialog {\n  background: var(--aero-menu);"
        )
    );
    assert!(css_source.contains("[data-material=\"aqua\"] .install-dialog {\n  background: linear-gradient(180deg, var(--aqua-sheen-a), var(--aqua-sheen-b) 42%), linear-gradient(180deg, var(--aqua-menu-a), var(--aqua-menu-b));"));
    assert!(
        !css_source
            .contains("[data-material=\"aero\"] .install-option input:checked + span::before {")
    );
    assert!(
        !css_source
            .contains("[data-material=\"aqua\"] .install-option input:checked + span::before {")
    );
    assert!(!css_source.contains("[data-material=\"aero\"] .uninstall-check {"));
    assert!(!css_source.contains("[data-material=\"aqua\"] .uninstall-check {"));
    assert!(
        !css_source
            .contains("[data-material=\"aqua\"] .uninstall-row input:checked + .uninstall-check {")
    );
}

/// v0.9.52 — the field report: "build.sh puts the compiled files into a
/// path called SakuraDevInv which is right — but something happens:
/// every time I compile it seems to COPY the files, its libraries or
/// its crates — after 10 builds 50GB of disk is gone. Fix this."
/// Diagnosis (reproduced on a toy workspace under cargo 1.100): a build
/// of the SAME version+lockfile replaces its artifacts in place (≈0
/// growth), but every VERSION BUMP and every Cargo.lock drift orphans
/// the previous artifact generation in the target dir — new hashes in,
/// old files never out — and cargo garbage-collects nothing. Ten
/// delivered releases therefore piled gigabytes per build into the
/// inventory. The fix ships as four build-script behaviours, all locked
/// here: the generation gate (marker + surgical cleans that keep the
/// untouched dependency cache), the trap-cleaned fixed staging dir (the
/// old `mktemp -d` staging leaked one full AppDir per build), the
/// free-disk preflight and the end-of-build inventory budget report.
#[test]
fn v0952_bounded_dev_inventory() {
    let build_source = include_str!("../../../build.sh");

    // ── Item 1: the generation gate ───────────────────────────────────
    // The marker records workspace version · rustc id · Cargo.lock sha.
    // While it matches the current build, nothing is cleaned (the
    // incremental fast path); when it changes the stale generations go.
    assert!(build_source.contains("GEN_KEY=\"${VERSION}|${RUSTC_ID}|${LOCK_SHA}\""));
    assert!(build_source.contains("GEN_FILE=\"$CARGO_TARGET_DIR/.sakura-generation\""));
    assert!(build_source.contains("LOCK_SNAP=\"$CARGO_TARGET_DIR/.sakura-lock-snapshot\""));
    assert!(build_source.contains("Inventory generation matches"));
    // The first bounded build on an existing inventory (the ~50GB pile)
    // or a toolchain change takes the one-time full clean.
    assert!(build_source.contains("cargo clean -q 2>/dev/null || true"));
    // A version bump is cleaned SURGICALLY — every generation of OUR
    // crates goes, the compiled dependency cache stays (so the next
    // build only recompiles the four workspace crates).
    assert!(build_source.contains("cargo clean --workspace -q 2>/dev/null || true"));
    // A Cargo.lock drift is diffed package-by-package against the
    // recorded lock snapshot: only the packages whose version changed
    // (or that entered/left) are cleaned — `cargo clean -p` per package
    // with a direct build-dir removal fallback. Our OWN four crates are
    // excluded from the drift lists (a version bump is the workspace
    // clean's job, not a per-package dependency clean) — the filter
    // knows the crate family is `sakura-netscope-*`.
    assert!(build_source.contains("cargo clean -p \"$P\" -q 2>/dev/null \\"));
    assert!(build_source.contains("lock_pkg_lines"));
    assert!(build_source.contains("comm -13"));
    assert!(build_source.contains("comm -23"));
    assert!(build_source.contains("grep -vE '^(sakura-)?netscope-' || true"));
    // The manual big red button: wipe the compile cache on demand.
    assert!(build_source.contains("--prune-inventory"));
    assert!(build_source.contains("PRUNE_INVENTORY=\"yes\""));

    // ── Item 2: the staging dir no longer leaks ───────────────────────
    // The old `STAGE="$(mktemp -d)"` left one full AppDir (three
    // binaries + bundled libs) in /tmp on EVERY build forever. The
    // staging dir now lives INSIDE the inventory, wiped before the
    // assembly and trap-cleaned on exit — success or failure.
    assert!(!build_source.contains("STAGE=\"$(mktemp -d)\""));
    assert!(build_source.contains("STAGE=\"$DEV_INV/appimage-staging\""));
    assert!(build_source.contains("rm -rf \"$STAGE\""));
    assert!(build_source.contains("trap 'rm -rf \"$STAGE\"' EXIT"));

    // ── Item 3: the free-disk preflight ───────────────────────────────
    // Running out of disk mid-compile is the classic "ld: bus error"
    // crash; the build now warns before it happens.
    assert!(build_source.contains("df -Pm \"$DEV_INV\""));

    // ── Item 4: the inventory budget report ──────────────────────────
    // Every build ends by SHOWING what the inventory costs, with a
    // threshold warning (SAKURA_DEV_INV_MAX_GB, default 12GB).
    assert!(build_source.contains("Inventory budget"));
    assert!(build_source.contains("SAKURA_DEV_INV_MAX_GB:-12"));
    assert!(build_source.contains("--prune-inventory wipes the compile cache"));

    // The packaging promises that v0.9.51+ fixed keep holding: the small
    // runtime libs are still bundled (v0.9.53 grew the allowlist to the
    // libssl/libcrypto pair the Mint X11 field report named), the
    // heavyweight platform libs stay system-provided.
    assert!(build_source.contains(
        "BUNDLE_LIB_PATTERNS=(\"libxdo.so.*\" \"libssl.so.*\" \"libcrypto.so.*\" \"libz.so.*\")"
    ));
    assert!(!build_source.contains("libwebkit2gtk.so"));
    assert!(!build_source.contains("libgtk-3.so"));
}

/// v0.9.53 — the field report: "let's go back to the next update:
/// ./SakuraNetScope-0.9.42…AppImage --appimage-extract && ldd | grep
/// 'not found' says libxdo.so.4, libssl.so.4 and libcrypto.so.4 — my
/// friend on Mint X11 can't use it. Second: the waterfall animation is
/// VERY laggy, like 5–10 fps — you fixed the animation, now remove the
/// physics from it, both in the settings and in the code; it's useless,
/// it just makes things heavy. Then the control docks: under Aqua the
/// normal-family buttons sit in a glass circle that's right — but they
/// lean a bit LEFT and the circle is a bit SMALL for them — make it a
/// bit bigger and centre them nicely inside it. The classic maximise
/// mark isn't centred in its button (sits a bit HIGH) and reads a bit
/// BIG. And under Aqua all three classic buttons' marks don't take
/// their colour."
/// Four workstreams, one contract each.
#[test]
fn v0953_bundled_tls_css_flight_bigger_gel_circles_and_the_classic_square() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let search_source = include_str!("../src/search.rs");
    let build_source = include_str!("../../../build.sh");

    // ── Item 1: the missing Mint X11 libraries ride INSIDE the AppImage ─
    // The allowlist grows libssl/libcrypto (tungstenite's native-tls
    // carries them into the GUI binary; the build machine's soname —
    // .so.4 there, .so.3 on Mint-era stacks — must travel with the
    // app), plus libz for the recursion, and the bundling walks one
    // recursion deep into the bundled libs' own needs.
    assert!(build_source.contains(
        "BUNDLE_LIB_PATTERNS=(\"libxdo.so.*\" \"libssl.so.*\" \"libcrypto.so.*\" \"libz.so.*\")"
    ));
    assert!(build_source.contains("libssl.so.4"));
    assert!(build_source.contains("libcrypto.so.4"));
    assert!(build_source.contains("bundle_needed_libs \"$BUNDLED\""));
    assert!(build_source.contains("cp -L \"$1\" \"$APPDIR/usr/lib/$2\""));
    // The heavyweight platform libs stay OUT (AppRun's LD_LIBRARY_PATH
    // prepend keeps resolving them from the host).
    assert!(!build_source.contains("libwebkit2gtk.so"));
    assert!(!build_source.contains("libgtk-3.so"));

    // ── Item 2: the waterfall's physics is GONE, the flight is CSS ───
    // The petal_physics setting, the PetalSwing spring, the window
    // outer_position poll, the per-tick DOM flush — all retired.
    assert!(!settings_source.contains("pub petal_physics"));
    assert!(!settings_source.contains("petal_physics: true,"));
    assert!(settings_source.contains("self.extra.remove(\"petal_physics\");"));
    assert!(!i18n_source.contains("petal_physics_label"));
    assert!(!search_source.contains("petal-physics"));
    assert!(!pages_source.contains("petal_physics"));
    assert!(!petals_source.contains("PetalSwing"));
    assert!(!shell_source.contains("outer_position"));
    assert!(!shell_source.contains("dom_tick"));
    // The settings model still round-trips and a stored v0.9.52 file
    // with the retired switch self-heals on its next save.
    assert!(
        settings_source.contains("fn v0946_blossom_switches_default_on_and_survive_round_trips()")
    );
    // The CSS flight: the emitter bakes the whole trajectory once
    // (eleven waypoints as custom properties) and the shared keyframes
    // animate it on the compositor; the flock wrapper carries the pause
    // switch; a re-emitted mid-flight blossom resumes through the
    // NEGATIVE --age delay.
    assert!(petals_source.contains("pub const PETAL_WAYPOINTS: usize = 11;"));
    assert!(petals_source.contains(
        "pub fn petal_css(motion: &PetalMotion, age: Duration, palette: &PetalPalette) -> String {"
    ));
    assert!(petals_source.contains("--d:{:.3}s;--age:-{:.3}s;--size:{:.1}px;--fill:{};--glow:{};"));
    assert!(petals_source.contains("pub fn span_list(&self) -> &[PetalSpan] {"));
    assert!(petals_source.contains("pub fn rebake_spans(&mut self, palette: &PetalPalette) {"));
    assert!(css_source.contains("animation: petal-fall var(--d) linear both;"));
    assert!(css_source.contains("animation: petal-spin var(--d) linear both;"));
    assert!(css_source.contains("animation-delay: var(--age);"));
    assert!(css_source.contains("animation-play-state: var(--petal-play-state, running);"));
    assert!(css_source.contains(".petal-flock { position: absolute; inset: 0; pointer-events: none; }"));
    // v0.9.104: the weather colours live in the RUST-baked ink now —
    // the stylesheet only READS `--weather-ink` (see the v0104
    // contract below); the retired CSS-side snow mix never ships back.
    assert!(!css_source.contains("--snow-ink"));
    assert!(css_source.contains(".petals-paused { --petal-play-state: paused; }"));
    // The RENDER PUMP: while blossoms fly, a 1px 16ms-infinite animation
    // keeps WebKit's rendering-update clock ticking — the idle webview
    // otherwise painted the CSS flight at a ~4 Hz crawl (measured here
    // under Xvfb; the field report's "5–10 fps" waterfall).
    assert!(css_source.contains("animation: petal-pump 16ms steps(2, jump-none) infinite;"));
    assert!(css_source.contains(".petal-flock.flying::after {"));
    assert!(css_source.contains(
        "100% { transform: translate3d(var(--p10x), var(--p10y), 0); opacity: var(--o10); }"
    ));
    assert!(css_source.contains(
        "100% { transform: translate(-50%, -50%) rotate(var(--r10)) scale(var(--s10)); }"
    ));
    assert!(shell_source.contains("let population = use_signal(Vec::<PetalSpan>::new);"));
    assert!(shell_source.contains("let changed = state.advance(dt, &mut rng, &control.palette);"));
    // The churn fix: a NEW petal's css is baked ONCE at spawn and never
    // rewritten while it lives (the v0.9.53 first cut recomputed every
    // span's --age on every population write — restarting ~45 animations
    // per spawn and drifting the WebProcess at ~58MB/min, measured).
    assert!(petals_source.contains("css: petal_css(&motion, Duration::ZERO, palette),"));
    assert!(shell_source.contains(
        "let resume_emit = !rendered_any\n                    && (!state.petals.is_empty()\n                        || !state.garden.is_empty()\n                        || state.snowbank.is_some());"
    ));
    assert!(shell_source.contains("state.rebake_spans(&control.palette);"));
    assert!(shell_source.contains("flock_class.push_str(\" flying\");"));
    assert!(shell_source.contains("flock_class.push_str(\" petals-paused\");"));
    assert!(shell_source.contains("span { class: \"sidebar-petal-glyph\", \"{PETAL_GLYPH}\" }"));
    // The lazy cadence: the loop only schedules and culls — ~120ms when
    // idle, and the ~16ms RENDER HEARTBEAT (request_redraw, no IPC, no
    // DOM writes) while blossoms fly, because the desktop webview only
    // paints when the tao event loop pumps.
    assert!(shell_source.contains("let wait = if flying {\n                    Duration::from_millis(16)\n                } else {\n                    Duration::from_millis(120)\n                };"));
    assert!(shell_source.contains(
        "if !state.petals.is_empty()\n                    || !state.garden.is_empty()\n                    || state.snowbank.is_some()\n                {\n                    desktop.window.request_redraw();\n                }"
    ));
    assert!(!shell_source.contains("Duration::from_millis(33)"));
    // The control plane carries no physics flag any more.
    assert!(!petals_source.contains("pub physics: bool,"));
    assert!(!app_source.contains("physics: current_settings.petal_physics,"));
    // The in-file battery locks the baking, the resume and the emitter's
    // membership-only reports.
    assert!(petals_source.contains("fn the_flight_bakes_to_css_waypoints_that_track_the_model()"));

    // ── Item 3 (v0.9.80 re-cut): the gel circle's growth is RETIRED ──
    // The v0.9.53 24px Aqua circles and the half-pixel glyph nudge left
    // with the whole material-scoped window-control repaint ladder (the
    // report: controls never repaint); the normal family rides its base
    // 21px targets under every material, and the glyph keeps its plain
    // centring.
    assert!(
        !css_source
            .contains("[data-material=\"aqua\"] .window-controls-row.style-normal .window-control")
    );
    // The base hit target stays 21px under every material.
    assert!(css_source.contains(".window-control { width: 21px; height: 21px;"));

    // ── Item 4: the classic maximise mark is a CSS SQUARE ─────────────
    // The U+25A1 text glyph retired (its optical placement wanders with
    // the fallback font — the field report read it "a bit high and a bit
    // big"); the shell renders the pure-CSS square for the classic
    // family's maximise button and the mark rides the glyph-centring
    // span: geometrically centred in EVERY font, one notch smaller.
    assert!(shell_source.contains("let maximise_mark_is_square = effective_style == \"classic\";"));
    assert!(shell_source.contains(
        "span { class: \"window-control-glyph glyph-mark-square\", aria_hidden: \"true\" }"
    ));
    assert!(css_source.contains(
        ".window-controls-row.style-classic .window-control.maximise .window-control-glyph {\n  font-size: calc(11px * var(--font-scale, 1));\n}"
    ));
    assert!(css_source.contains(
        ".window-controls-row.style-classic .window-control.maximise .glyph-mark-square::after {\n  content: \"\";\n  box-sizing: border-box;\n  display: block;\n  width: 0.78em;\n  height: 0.78em;\n  border: 1.5px solid currentColor;\n  border-radius: 1px;\n}"
    ));
    // The retired text glyph is gone from the shell.
    assert!(!shell_source.contains("WINDOW_CONTROL_CLASSIC_MAXIMISE"));

    // ── Item 5: Aqua × Classic — the three marks TAKE THEIR COLOUR ────
    // "under Aqua all three buttons' marks don't take their colour" —
    // the gel captions painted every mark in the flat --text ink; each
    // mark rides its own semantic token like the normal family's ✿ ink
    // (close red / maximise green / minimise yellow). v0.9.55 promoted
    // the fix to EVERY material (a field report: "they are coloured
    // under Aqua but not under Aero and Default — colour those the same
    // way"), so the Aqua-scoped arms retired in favour of the unscoped
    // trio. v0.9.80: the material-scoped classic PAINT blocks retired
    // with the whole window-controls × material ladder — the UNSCOPED
    // trio alone paints the marks, under every material.
    assert!(css_source.contains(
        ".window-controls-row.style-classic .window-control.close { color: var(--error); }"
    ));
}

/// v0.9.54 — TWO field reports in one release:
///
///   1. "put a dropdown for the waterfall animations too, so you can
///      choose between different animations — one flower, the current
///      animation; one bubble, bubbles coming up from the bottom of the
///      screen to the top; and one blink, things like stars and meteors
///      lighting up and going out at random places across the screen,
///      randomly."
///
///   2. "then do something: remove that transparency slider in the
///      settings and instead apply its 50% to both Aqua and Aero — I
///      think it turns out better."
///
/// The waterfall therefore grew THREE ANIMATION FAMILIES (Flower /
/// Bubble / Blink, one persisted choice for BOTH waterfall surfaces),
/// all riding the SAME baked-waypoint flight so the CSS contract never
/// branches; and the v0.9.49 Transparency slider retired with its
/// setting — both shells resolve Aero and Aqua at the FIXED 50%
/// (the v0949 contract above pins the retirement in detail).
#[test]
fn v0954_waterfall_animation_families_and_the_fixed_half_material_transparency() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let search_source = include_str!("../src/search.rs");

    // ── Item 1: the THREE FAMILIES ride ONE waypoint contract ─────────
    // The typed enum with the Flower default and the unknown-value fold,
    // the dispatcher that draws each family's parameter set, and the
    // dedicated Bubble/Blink spawn functions. petal_css never branches
    // on the family — the baking stays family-agnostic.
    assert!(petals_source.contains("pub enum WaterfallKind {"));
    assert!(petals_source.contains("#[default]\n    Flower,\n    Ocean,\n    Blink,"));
    assert!(petals_source.contains("\"bubble\" => Self::Ocean,"));
    assert!(petals_source.contains("\"blink\" => Self::Blink,"));
    assert!(petals_source.contains("pub fn spawn_waterfall("));
    assert!(petals_source.contains(
        "WaterfallKind::Flower => spawn_petal(id, rng, geometry, profile),\n        WaterfallKind::Ocean => spawn_bubble(id, rng, geometry, profile),\n        WaterfallKind::Blink => spawn_blink(id, rng, geometry, profile),"
    ));
    assert!(petals_source.contains("pub fn spawn_bubble("));
    assert!(petals_source.contains("pub fn spawn_fish("));
    assert!(petals_source.contains("pub fn spawn_blink("));
    // The Bubble: detaches BELOW the bottom edge and exits ABOVE the top.
    assert!(petals_source.contains("let start_y = geometry.height + rng.between(4.0, 26.0);"));
    assert!(
        petals_source.contains(
            "let end_y = -rng.between(geometry.spawn_above_min, geometry.spawn_above_max);"
        )
    );
    // The Blink: the star holds one point; the meteor streaks downhill
    // with the baked opposite-the-travel rotation (v0.9.62: the draw
    // rides 24% and the lifetime is the RANDOM 1–3 s).
    assert!(petals_source.contains("let meteor = rng.chance(0.24);"));
    assert!(petals_source.contains("rng.between(1.0, 3.0),"));
    assert!(petals_source.contains("flight_angle + 180.0,"));
    // The motion carries the family (and the meteor flag) for the spans.
    assert!(
        petals_source.contains("pub kind: WaterfallKind,\n    /// The Blink family's meteor flag")
    );
    assert!(
        petals_source
            .contains("kind: WaterfallKind::Flower,\n        meteor: false,\n        fish: false,")
    );
    assert!(petals_source.contains("kind: WaterfallKind::Ocean,"));
    assert!(
        petals_source
            .contains("kind: WaterfallKind::Blink,\n        meteor,\n        fish: false,")
    );
    // The emitter regenerates on a family switch; the spans carry the
    // family; the control plane speaks for BOTH surfaces. (v0.9.103: the
    // call grew the `bank_depth` leg — the standing snowbank's live depth
    // rides every spawn so the flakes land ON the drift.)
    assert!(petals_source.contains("pub fn set_kind(&mut self, kind: WaterfallKind) {"));
    assert!(petals_source.contains("let bank_depth = self"));
    assert!(petals_source.contains("bank_depth,\n                );"));
    assert!(petals_source.contains("pub kind: WaterfallKind,\n    /// The Blink family's meteor flag — a streak rather than a star.\n    pub meteor: bool,\n    /// v0.9.62: the Ocean family's fish flag — a swimming cruiser\n    /// rather than a rising bubble. False for every other family.\n    pub fish: bool,\n    /// v0.9.97: the Rain family's LIGHTNING flag — a full-surface\n    /// flash: the outer span swaps to the `.petal-lightning` anchor\n    /// (never the `petal-fall` waypoint flight) and the body paints\n    /// the bolt. False for every other member.\n    pub lightning: bool,\n    /// v0.9.68: the PERENNIAL GARDEN flag — this span is a seaweed\n    /// strand, not a transient flight: the renderer swaps the outer\n    /// span's class to the bottom-anchored `.seaweed-perennial` anchor\n    /// (never the `petal-fall` waypoint flight) and the body to the\n    /// looping blade. False for every member of the spawn stream.\n    pub perennial: bool,\n    /// v0.9.100: the SNOWBANK flag — this span is the storm's settled\n    /// snow at the bottom of the surface, not a transient flight: the\n    /// renderer swaps the outer span's class to the bottom-anchored\n    /// `.snowbank` anchor (never the `petal-fall` waypoint flight) and\n    /// the body paints nothing (the bank is its own layered gradient).\n    /// False for every member of the spawn stream.\n    pub snowbank: bool,\n    pub css: String,"));
    assert!(
        petals_source.contains("pub kind: WaterfallKind,\n    /// Whether the island is on screen")
    );
    assert_eq!(
        app_source
            .matches("kind: WaterfallKind::from_str(&current_settings.waterfall_animation),")
            .count(),
        2,
        "the sidebar's and the content's controls carry the family"
    );
    // The in-file battery locks the three families' own contracts.
    assert!(petals_source.contains("fn bubbles_start_below_the_bottom_and_exit_above_the_top()"));
    assert!(
        petals_source.contains("fn blink_stars_hold_their_point_and_meteors_streak_downhill()")
    );
    assert!(
        petals_source.contains("fn a_kind_switch_regenerates_the_population_under_the_new_look()")
    );

    // ── Item 2: the RENDER side — the look picks the family ───────────
    // The emitter follows the family through set_kind; the span rewrite
    // carries the kind mirror; the member's body renders per family
    // (the blossom glyph / the bubble core / the star or the meteor
    // streak) while the outer anchor class stays the one historical
    // .sidebar-petal rule.
    let emitter_block = &shell_source[shell_source.find("fn PetalEmitter").unwrap()..];
    assert!(emitter_block.contains("state.set_kind(control.kind);"));
    assert!(emitter_block.contains("let kind_turned = rendered_kind != control.kind;"));
    assert!(emitter_block.contains("rendered_kind = control.kind;"));
    assert!(shell_source.contains(
        "fn PetalBody(\n    kind: WaterfallKind,\n    meteor: bool,\n    fish: bool,\n    seaweed: bool,\n    lightning: bool,\n    snowbank: bool,\n) -> Element {"
    ));
    assert!(shell_source.contains(
        "PetalBody { kind: span.kind, meteor: span.meteor, fish: span.fish, seaweed: span.perennial, lightning: span.lightning, snowbank: span.snowbank }"
    ));
    // The Flower arm keeps the historical glyph line byte-for-byte.
    assert!(shell_source.contains("span { class: \"sidebar-petal-glyph\", \"{PETAL_GLYPH}\" }"));
    assert!(shell_source.contains("span { class: \"sidebar-petal-bubble\" }"));
    assert!(shell_source.contains("span { class: \"sidebar-petal-fish\" }"));
    assert!(shell_source.contains("span { class: \"sidebar-petal-star\" }"));
    assert!(shell_source.contains("span { class: \"sidebar-petal-meteor\" }"));

    // ── Item 3: the CSS bodies ────────────────────────────────────────
    // All three families ride the SAME shared keyframes (petal-fall +
    // petal-spin) — no family-specific keyframes exist, only the bodies'
    // own paint. The bubble is a glossy translucent sphere with the
    // palette glow; the star is a bright palette dot with a halo; the
    // meteor is a gradient hairline the baked rotation aims; the fish
    // (v0.9.62) is the tinted elliptical silhouette with the forked
    // caudal fin and the eye dot.
    assert!(css_source.contains(".sidebar-petal-bubble {\n  position: absolute;"));
    assert!(css_source.contains("border-radius: 50%;\n  pointer-events: none;\n  user-select: none;\n  line-height: 1;\n  background: radial-gradient(circle at 32% 28%,"));
    assert!(css_source.contains(".sidebar-petal-star {\n  position: absolute;"));
    assert!(css_source.contains(".sidebar-petal-meteor {\n  position: absolute;"));
    assert!(css_source.contains(".sidebar-petal-fish {\n  position: absolute;"));
    assert!(css_source.contains("width: calc(var(--size) * 12);"));
    assert!(css_source.contains("linear-gradient(to right,\n      var(--fill) 0%,"));
    assert!(css_source.contains("width: calc(var(--size) * 2.6);"));
    assert!(css_source.contains("clip-path: polygon(0% 50%, 100% 0%, 72% 50%, 100% 100%);"));
    for selector in [
        ".sidebar-petal-bubble",
        ".sidebar-petal-star",
        ".sidebar-petal-meteor",
        ".sidebar-petal-fish",
    ] {
        let block = &css_source[css_source.find(selector).unwrap()..];
        let block = &block[..block.find("}\n").unwrap()];
        assert!(block.contains("animation: petal-spin var(--d) linear both;"));
        assert!(block.contains("animation-delay: var(--age);"));
        assert!(block.contains("animation-play-state: var(--petal-play-state, running);"));
    }
    // No family-specific keyframes exist — the shared pair is the whole
    // flight vocabulary.
    assert!(!css_source.contains("@keyframes bubble-"));
    assert!(!css_source.contains("@keyframes blink-"));

    // ── Item 4: the settings model + the picker row ────────────────────
    // ONE choice speaks for BOTH waterfall surfaces; flower is the
    // shipped default and unknown values fold onto it; the Animations
    // island carries the picker under the per-surface toggles.
    assert!(settings_source.contains("pub waterfall_animation: String,"));
    assert!(settings_source.contains("waterfall_animation: \"flower\".into(),"));
    assert!(settings_source.contains("\"flower\" | \"bubble\" | \"blink\""));
    assert!(pages_source.contains("\"data-setting-id\": \"waterfall-animation\""));
    assert!(pages_source.contains(
        "aria_label: \"Background animation\".to_string(), value: settings.waterfall_animation.clone(), options: waterfall_animation_options"
    ));
    assert!(pages_source.contains("next.waterfall_animation = value;"));
    assert!(pages_source.contains("t.opt_waterfall_flower.to_string()"));
    assert!(pages_source.contains("t.opt_waterfall_bubble.to_string()"));
    assert!(pages_source.contains("t.opt_waterfall_blink.to_string()"));
    // The picker is a searchable setting.
    assert!(
        search_source
            .contains("(t.waterfall_animation_label, \"appearance\", \"waterfall-animation\")")
    );

    // ── Item 5: the labels — EN + FA ──────────────────────────────────
    // v0.9.62: the picker renamed BACKGROUND ANIMATION and the Bubble
    // family renamed OCEAN (a field report).
    assert!(i18n_source.contains("waterfall_animation_label: \"Background animation\","));
    assert!(i18n_source.contains("opt_waterfall_flower: \"Flower\","));
    assert!(i18n_source.contains("opt_waterfall_bubble: \"Ocean\","));
    assert!(i18n_source.contains("opt_waterfall_blink: \"Blink\","));
    assert!(i18n_source.contains("waterfall_animation_label: \"انیمیشنِ پس‌زمینه\","));
    assert!(i18n_source.contains("opt_waterfall_flower: \"گلبرگ\","));
    assert!(i18n_source.contains("opt_waterfall_bubble: \"اقیانوس\","));
    assert!(i18n_source.contains("opt_waterfall_blink: \"چشمک\","));
    // The i18n battery covers both languages.
    assert!(i18n_source.contains(
        "fn v0949_material_labels_and_v0954_waterfall_animation_labels_exist_in_both_languages()"
    ));

    // ── Item 6: the fixed half-and-half material transparency ─────────
    // The setup screen's waterfall flies the SAME family (one choice, one
    // waterfall system) and the setup shell resolves the material at the
    // same fixed 50%.
    let setup_block = &app_source[app_source.find("fn RequirementsScreen").unwrap()..];
    assert!(setup_block.contains("kind: WaterfallKind::from_str(&settings.waterfall_animation),"));
    // The settings model's own battery pins the round trip and the
    // default, and the schema stays 8 (additive field, no migration).
    assert!(settings_source.contains("fn v0954_waterfall_animation_round_trips()"));
    assert!(settings_source.contains(
        "fn v0949_material_style_round_trips_and_v0954_retires_the_transparency_slider()"
    ));
}

/// v0.9.55 — the ninth field-report battery. Six holds:
/// (1) the Bubble and Blink families fly ~10% denser — the population
///     cap lifts (18→20 / 6→7) AND the spawn cadence tightens by the
///     same factor, the Flower baseline untouched ("raise the bubbles'
///     and the blinks/meteors' count a little — around ten percent more,
///     maybe less, careful not to crowd the screen");
/// (2) the settings islands follow ONE control rhythm — dropdowns,
///     then sliders, then buttons/toggles — everywhere, including the
///     Animations island whose waterfall picker joined the ladder select
///     ABOVE the toggle rows;
/// (3) the UI-density dropdown and the UI-scale slider moved into the
///     Font & language island;
/// (4) the Animations island swapped places with the Font & language
///     island (Theme & surfaces → Animations → Font & language);
/// (5) the material picker is a PRESET WRITER — picking a material
///     restyles the waterfall family and the window-control family that
///     ride it (Default → flower + normal, Aero → bubble + classic,
///     Aqua → blink + traffic), in Settings AND on the setup screen;
/// (6) the classic family's ×/–/□ marks take their semantic colour
///     (red / green / yellow) under EVERY material — the v0.9.54 Aqua
///     scope retired with the field report's "colour the other two the
///     same way".
#[test]
fn v0955_denser_families_island_rhythm_material_preset_and_the_coloured_classic_marks() {
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── Item 1: the ~10% density bump ─────────────────────────────────
    // The factor method itself, the cap multiplication and the cadence
    // division — the Flower arm is the untouched 1.0 baseline.
    assert!(petals_source.contains("pub fn population_factor(self) -> f32 {"));
    assert!(
        petals_source
            .contains("Self::Flower => 1.0,\n            Self::Ocean | Self::Blink => 1.45,")
    );
    // v0.9.97: the density factor now COMPOSES with the family's
    // time-of-day weather (the Rain curve; every other family's weather
    // is the constant 1.0, so the maths is bit-for-bit the v0.9.62
    // stream for them). v0.9.99: the factor is MUT now — the Rain
    // family's live SHOWER composes on top of it a few lines later.
    assert!(petals_source.contains(
        "let kind_factor = self.kind.population_factor() * mood_factor;"
    ));
    assert!(petals_source.contains(
        "let max_petals = (profile.max_petals as f32 * density * kind_factor).round() as usize;"
    ));
    assert!(
        petals_source.contains("let base = ((base as f32 / kind_factor).round() as u32).max(1);")
    );
    // The in-file battery holds the factors AND the steady-state
    // behaviour (more members, never a quarter more).
    assert!(
        petals_source.contains("fn the_ocean_and_blink_families_fly_the_v0962_density_report()")
    );

    // ── Item 2: the island rhythm — dropdowns, sliders, buttons ─────────
    // The Animations island: the waterfall family picker stands BESIDE
    // the ladder select at the head of the island, the three toggle rows
    // follow — never the old picker-after-the-toggles order.
    let animations_at = pages_source
        .find("Island { title: t.animation_label.to_string(),")
        .unwrap();
    let animations_tail = &pages_source[animations_at..];
    let animations_block = &animations_tail[..animations_tail
        .find("// v0.9.34: the Window & title bar island")
        .unwrap()];
    let ladder_at = animations_block
        .find("\"data-setting-id\": \"animation-level\"")
        .unwrap();
    let family_at = animations_block
        .find("\"data-setting-id\": \"waterfall-animation\"")
        .unwrap();
    let toggles_at = animations_block
        .find("id: Some(\"reduced-motion\".to_string())")
        .unwrap();
    assert!(
        ladder_at < toggles_at,
        "the ladder select leads the toggles"
    );
    assert!(
        family_at < toggles_at,
        "the family picker leads the toggles"
    );

    // ── Item 3: the density + scale rows moved islands ─────────────────
    // The Font & language island owns the UI-density dropdown and the
    // UI-scale slider now; the Theme & surfaces island keeps neither.
    let surfaces_at = pages_source
        .find("Island { title: t.theme_surfaces.to_string(),")
        .unwrap();
    let font_at = pages_source
        .find("// v0.9.55: the FONT & LANGUAGE island")
        .unwrap();
    let surfaces_block = &pages_source[surfaces_at..font_at];
    assert!(!surfaces_block.contains("\"data-setting-id\": \"density\""));
    assert!(!surfaces_block.contains("min: \"80\", max: \"140\""));
    let font_block = &pages_source[font_at
        ..pages_source
            .find("#[component]\nfn MonitoringSettings(")
            .unwrap()];
    assert!(font_block.contains("\"data-setting-id\": \"density\""));
    assert!(font_block.contains("min: \"80\", max: \"140\", step: \"5\""));
    // Inside the Font & language island the rhythm holds: the two
    // dropdowns (language, density) lead the three sliders (font size,
    // line height, UI scale).
    let language_at = font_block
        .find("\"data-setting-id\": \"language\"")
        .unwrap();
    let density_at = font_block.find("\"data-setting-id\": \"density\"").unwrap();
    let font_size_at = font_block
        .find("\"data-setting-id\": \"font-size\"")
        .unwrap();
    let line_height_at = font_block
        .find("\"data-setting-id\": \"line-height\"")
        .unwrap();
    let ui_scale_at = font_block.find("min: \"80\", max: \"140\"").unwrap();
    assert!(language_at < font_size_at && density_at < font_size_at);
    assert!(font_size_at < line_height_at && line_height_at < ui_scale_at);
    // The English island title matches the Persian one's meaning — the
    // island has always been "فونت و زبان" in Persian.
    assert!(i18n_source.contains("typography: \"Font & language\","));
    assert!(i18n_source.contains("typography: \"فونت و زبان\","));

    // ── Item 4: the island swap ───────────────────────────────────────
    // Theme & surfaces → Animations → Font & language (the animation
    // island traded places with the font & language one).
    assert!(surfaces_at < animations_at && animations_at < font_at);

    // ── Item 5 (v0.9.80 re-cut): the material writes the material ALONE ──
    // The model's ONE defensive writer survives (the Settings island's
    // picker and the setup screen's picker both route through it), but
    // the v0.9.55 trio mapping is RETIRED (the report: «الان تغیر متریال
    // باعث تغیر چندتا تنظیمات دیگه میشه اینو هم عوض کن که دیگه تنظیمات
    // دیگه رو عوض نکنه»): no waterfall/control riders, ever.
    assert!(settings_source.contains("pub fn apply_material_preset(&mut self, material: &str) {"));
    assert!(!settings_source.contains("\"aero\" => (\"bubble\", \"classic\"),"));
    assert!(!settings_source.contains("\"aqua\" => (\"blink\", \"traffic\"),"));
    assert!(settings_source.contains("fn v0980_material_choice_touches_the_material_alone()"));
    assert!(pages_source.contains("next.apply_material_preset(&value);"));
    let setup_block = &app_source[app_source.find("fn RequirementsScreen").unwrap()..];
    assert!(setup_block.contains("next.apply_material_preset(&value);"));
    // The waterfall and control rows stay freely re-tunable, and neither
    // ever moves with a material choice again.
    assert!(pages_source.contains("next.waterfall_animation = value;"));
    assert!(pages_source.contains("next.window_control_style=value;"));

    // ── Item 6: the coloured classic marks, every material ─────────────
    // The v0.9.54 Aqua-scoped colour rules are UNSCOPED — the trio rides
    // the semantic tokens (close red / maximise green / minimise yellow)
    // under Default and Aero too, and no aqua-scoped colour arm survives.
    assert!(css_source.contains(
        ".window-controls-row.style-classic .window-control.close { color: var(--error); }"
    ));
    assert!(css_source.contains(
        ".window-controls-row.style-classic .window-control.maximise { color: var(--ok); }"
    ));
    assert!(css_source.contains(
        ".window-controls-row.style-classic .window-control.minimise { color: var(--warn); }"
    ));
    assert!(!css_source.contains(
        "[data-material=\"aqua\"] .window-controls-row.style-classic .window-control.close { color: var(--error); }"
    ));
    // The rules land AFTER every material's own classic block, so the
    // late plain-specificity rules win under every material. v0.9.80
    // deleted the material-scoped blocks, so the position comparison
    // retired — the UNSCOPED rule's EXISTENCE is what proves the paint.
    assert!(css_source
        .contains(".window-controls-row.style-classic .window-control.close { color: var(--error); }"));
    // v0.9.80: the material-scoped classic blocks are gone (controls
    // never repaint) — the UNSCOPED colour trio alone paints the marks;
    // the sheet's own fix-3 note re-tells the unscoping story.
    assert!(css_source.contains("rule is therefore UNSCOPED now"));
    assert!(
        !css_source.contains(
            "[data-material=\"aero\"] .window-controls-row.style-classic .window-control {"
        )
    );
    assert!(
        !css_source.contains(
            "[data-material=\"aqua\"] .window-controls-row.style-classic .window-control {"
        )
    );
    // The maximise square keeps drawing in currentColor — it greens with
    // the trio — and the shell still paints the marks through the same
    // glyph span.
    assert!(css_source.contains("border: 1.5px solid currentColor;"));
    assert!(shell_source.contains("fn WindowControlsIsland("));
}

/// v0.9.56 field report, six items:
///
/// 1. the NORMAL control family's button colours under the LIGHT
///    appearance — the theme resolver darkens the semantic tokens for
///    4.5:1 text contrast, which made the ✿ florettes read heavy on the
///    bright island; the root now carries the canonical
///    `data-appearance` attribute and the light rules lift the ink
///    toward the app's fixed vivid traffic palette (dark appearances
///    keep the token ink);
/// 2. the SETUP screen gains the window-control dock — maximise /
///    minimise / close on the first-run screen too, anchored against
///    its own island;
/// 3. the traffic classifier recognises the OS-LEVEL system proxy
///    (GNOME/KDE/session variables) and policy-routed TUNs;
/// 4. the Prefixes island — the structured Make-prefix flow with the
///    per-field editor dialog, the pencil edit affordance and the
///    in-dialog delete;
/// 5. the traffic heading's manual Refresh rides to the auto-refresh
///    toggle's LEFT while sampling is off, and the toggle's label is
///    constant (its colour carries the state);
/// 6. the usage-measurement session accumulates stepwise increments
///    (the retired baseline-delta starved socket-replacing processes).
#[test]
fn v0956_light_controls_setup_dock_system_proxy_prefixes_and_usage() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let _shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let i18n_source = include_str!("../../netscope-core/src/i18n.rs");
    let css_source = include_str!("../../../assets/main.css");
    let traffic_model = include_str!("../../netscope-core/src/model/traffic.rs");
    let environment_source = include_str!("../../netscope-core/src/services/environment.rs");
    let traffic_service = include_str!("../../netscope-core/src/services/traffic.rs");
    let usage_source = include_str!("../../netscope-core/src/services/usage.rs");
    let persistence_source = include_str!("../../netscope-core/src/persistence/mod.rs");
    let tui_app = include_str!("../../netscope-tui/src/app.rs");

    // ── Item 1: the light-appearance normal-family ink ─────────────────
    assert!(app_source.contains("\"data-appearance\": \"{appearance_slug}\""));
    assert!(app_source.contains("\"data-appearance\": \"{setup_appearance_slug}\""));
    assert!(css_source.contains(
        "[data-appearance=\"light\"] .window-controls-row.style-normal .window-control.close"
    ));
    assert!(css_source.contains(
        "[data-appearance=\"light\"] .window-controls-row.style-normal .window-control.maximise"
    ));
    assert!(css_source.contains(
        "[data-appearance=\"light\"] .window-controls-row.style-normal .window-control.minimise"
    ));
    // The classic and traffic families never ride these rules.
    assert!(!css_source.contains("[data-appearance=\"light\"] .window-controls-row.style-classic"));
    assert!(!css_source.contains("[data-appearance=\"light\"] .window-controls-row.style-traffic"));

    // ── Item 2: the setup screen's window-control dock ─────────────────
    assert!(
        app_source
            .contains("WindowControlsIsland { t: *t, control_style: setup_control_style.clone() }")
    );
    assert!(app_source.contains("shell::{AppPage, ContentMidgroundLayer, Sidebar, WindowControlsIsland, WindowResizeHandles}"));
    assert!(css_source.contains(".requirements-screen .island { position: relative; }"));
    assert!(
        css_source
            .contains(".requirements-screen .island-heading { padding-inline-start: 126px; }")
    );
    assert!(css_source.contains(
        ".requirements-screen .window-controls-island { border-radius: var(--radius) 0 11px 0; }"
    ));

    // ── Item 3: the system proxy + policy-routed TUN recognition ──────
    assert!(
        environment_source
            .contains("pub async fn system_proxy_endpoint() -> Option<(String, u16)>")
    );
    assert!(environment_source.contains("\"route\", \"show\", \"table\", \"all\""));
    assert!(traffic_service.contains("use crate::services::environment::system_proxy_endpoint;"));
    assert!(traffic_service.contains("system_proxy_port.is_some_and(|port| ports.contains(port))"));
    assert!(traffic_service.contains("return (RouteClass::Proxy, \"system proxy\".into());"));
    // The custom-named tunnel interfaces: substring + sysfs tun_flags.
    assert!(traffic_model.contains("lowered.contains(\"tun\")"));
    assert!(traffic_model.contains("lowered.contains(\"tap\")"));
    assert!(traffic_model.contains("lowered.contains(\"vpn\")"));
    assert!(traffic_model.contains("/sys/class/net/{name}/tun_flags\""));

    // ── Item 4: the structured Prefixes island ────────────────────────
    assert!(traffic_model.contains("pub struct TrafficPrefix {"));
    assert!(traffic_model.contains("pub const PREFIX_KINDS: [&str; 4]"));
    assert!(traffic_model.contains("pub const PREFIX_ICONS: [&str; 8]"));
    assert!(traffic_model.contains("pub fn from_legacy(value: &str) -> Self"));
    assert!(persistence_source.contains("TrafficPrefix::from_legacy(value)"));
    // The Make-prefix button rides the island heading; the editor dialog
    // asks for the five pieces; the pencil replaces the ×; the delete
    // lives in the dialog.
    assert!(pages_source.contains("label: t.make_prefix.to_string()"));
    assert!(pages_source.contains("let mut prefix_editor_open = use_signal(|| false);"));
    assert!(pages_source.contains("let mut prefix_editor_index = use_signal(|| None::<usize>);"));
    assert!(pages_source.contains("class: \"prefix-editor\""));
    assert!(pages_source.contains("class: \"prefix-editor-input\""));
    assert!(pages_source.contains("prefix-icon-pick picked"));
    assert!(pages_source.contains("\"✎\""));
    assert!(pages_source.contains("let mut delete_prefix_at = move |index: usize| {"));
    assert!(pages_source.contains("label: t.delete_prefix.to_string()"));
    assert!(!pages_source.contains("class: \"prefix-chip-remove\""));
    assert!(!pages_source.contains("class: \"prefix-input\""));
    assert!(!pages_source.contains("prefix-saved-label"));
    // The chip carries the icon beside the name.
    assert!(pages_source.contains("span { class: \"prefix-chip-icon\", \"{chip.icon}\" }"));
    assert!(pages_source.contains("span { class: \"prefix-chip-name\", \"{chip.name}\" }"));
    assert!(css_source.contains(".prefix-editor {"));
    assert!(css_source.contains(".prefix-icon-pick.picked {"));
    // The copy exists in both languages.
    assert!(i18n_source.contains("make_prefix: \"Make prefix\""));
    assert!(i18n_source.contains("make_prefix: \"ساخت پیشوند\""));
    assert!(i18n_source.contains("prefix_island: \"Prefixes\""));
    assert!(i18n_source.contains("prefix_island: \"پیشوندها\""));

    // ── Item 5: the traffic heading's refresh pairing ───────────────────
    assert!(pages_source.contains("let mut save_prefix_editor = move || {"));
    assert!(i18n_source.contains("auto_refresh_toggle: \"Auto-refresh\""));
    assert!(i18n_source.contains("auto_refresh_toggle: \"رفرش خودکار\""));
    assert!(pages_source.contains("\"{t.auto_refresh_toggle}\""));
    // The manual Refresh rides BEFORE the toggle in the heading row.
    let refresh_button_at = pages_source
        .find("ActionButton { label: t.refresh.to_string()")
        .unwrap();
    let auto_toggle_at = pages_source
        .find("class: if paused { \"action-button auto-refresh-toggle off\" }")
        .unwrap();
    let measure_at = pages_source.find("class: if measuring").unwrap();
    assert!(refresh_button_at < auto_toggle_at);
    assert!(auto_toggle_at < measure_at);

    // ── Item 6: the usage session's incremental accumulation ───────────
    assert!(usage_source.contains("pub fn usage_increments("));
    assert!(usage_source.contains("pub fn usage_session_accumulate("));
    assert!(!usage_source.contains("pub fn usage_delta("));
    assert!(!usage_source.contains("pub fn usage_session_fold("));
    // The 600-line sample cap is gone — busy proxy systems' socket
    // tables parse whole.
    assert!(usage_source.contains("take(80_000)"));
    assert!(!usage_source.contains("take(600)"));
    // Both frontends run the incremental walk.
    assert!(app_source.contains("let increments = usage_increments(&current, &previous);"));
    assert!(
        app_source
            .contains("let accumulated = usage_session_accumulate(&session.read(), increments);")
    );
    assert!(tui_app.contains("let increments = usage_increments(&current, &previous);"));
    assert!(tui_app.contains("usage_session_accumulate(&state.usage.session, increments)"));
    assert!(app_source.contains("let mut previous = sample_process_usage().await;"));
    assert!(tui_app.contains("let mut previous = sample_process_usage().await;"));
}

/// v0.9.58 field report, verbatim: "proxy works, a bit buggy; TUN still
/// shows nothing — and a pile of weird processes flood the table; the
/// fixes from the last update read as reverted". Four items:
///
/// 1. the relay verdict is EVIDENCE-based (another local app must
///    actually ride the listener; "has any outbound socket" used to
///    brand the monitor itself, kdeconnectd and every root daemon a
///    proxy provider, and the UPSTREAM relabel swallowed the very TUN
///    rows v0.9.57's per-socket work had begun to surface);
/// 2. the unnamed `unknown` aggregate never takes the UPSTREAM relabel
///    (the root-run VPN engine cannot be NAMED by the unprivileged
///    socket table, so its two hundred sockets must not all read
///    UPSTREAM PROXY — they keep their own per-socket classes, and the
///    provider graph still names the aggregate's inbound and clients);
/// 3. IPv4-mapped IPv6 peers normalise to plain IPv4, and the whole
///    127.0.0.0/8 range reads loopback (127.0.0.53 resolver rows are
///    LOCAL service rows, not leaked device fallbacks);
/// 4. the PREFIX system stays exactly as v0.9.56 shipped it — the
///    report read the prefix UI as "reverted", which was a stale
///    binary, not the tree: the structured editor (name / address /
///    port / kind / icon) must still be there, byte for byte.
#[test]
fn v0958_evidence_based_relay_no_unknown_flood_and_the_prefix_ui_intact() {
    let traffic_source = include_str!("../../netscope-core/src/services/traffic.rs");
    let traffic_model = include_str!("../../netscope-core/src/model/traffic.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let persistence_source = include_str!("../../netscope-core/src/persistence/mod.rs");
    let manifest_source = include_str!("../../../Cargo.toml");

    // ── Item 1: the evidence-based relay verdict ──────────────────────
    // The behavioural path needs inter-app inbound USE plus onward
    // forwarding, with the DNS family exempt.
    assert!(traffic_source.contains("let used_internally = ports.iter().any(|port| {"));
    assert!(traffic_source.contains("row.process != *process"));
    assert!(traffic_source.contains("let forwards_onward = !unknowable"));
    assert!(traffic_source.contains("let dns_family = ports"));
    assert!(traffic_source.contains("matches!(port.as_str(), \"53\" | \"5353\" | \"5355\")"));
    assert!(traffic_source.contains("|| (used_internally && forwards_onward && !dns_family);"));
    // The named signals survive on their own.
    assert!(
        traffic_source.contains("ports.iter().any(|port| listener_proxy_kind(port).is_some())")
    );
    assert!(traffic_source.contains("system_proxy_port.is_some_and(|port| ports.contains(port))"));
    assert!(traffic_source.contains("is_proxy_engine(process)"));
    assert!(traffic_source.contains("tun_engines.contains(*process)"));

    // ── Item 2: the `unknown` aggregate never relabels UPSTREAM ──────
    assert!(traffic_source.contains("connection.process != \"unknown\""));
    // The regression tests live in the service's own unit suite.
    assert!(traffic_source.contains("fn a_plain_listener_with_outbound_sockets_is_not_a_relay()"));
    assert!(traffic_source.contains("fn the_unnamed_root_aggregate_never_floods_upstream_rows()"));

    // ── Item 3: address normalisation + the whole loopback range ─────
    assert!(traffic_source.contains("fn normalise_ip(ip: IpAddr) -> String {"));
    assert!(traffic_source.contains("segments[..5] == [0, 0, 0, 0, 0] && segments[5] == 0xffff"));
    assert!(traffic_source.contains(".ok().map(normalise_ip)"));
    assert!(traffic_source.contains("if is_loopback_ip(peer) {"));
    assert!(!traffic_source.contains("if peer == \"127.0.0.1\" || peer == \"::1\" {"));

    // ── Item 4: the v0.9.56 prefix system, byte for byte ──────────────
    // The structured record and its catalog.
    assert!(traffic_model.contains("pub struct TrafficPrefix {"));
    assert!(traffic_model.contains(
        "pub const PREFIX_KINDS: [&str; 4] = [\"all\", \"socks\", \"http\", \"https\"];"
    ));
    assert!(traffic_model.contains("pub const PREFIX_ICONS: [&str; 8] = [\"✿\", \"●\", \"♞\", \"⚓\", \"☂\", \"✈\", \"❄\", \"★\"];"));
    assert!(traffic_model.contains("pub fn from_legacy(value: &str) -> Self"));
    assert!(
        persistence_source
            .contains("pub fn load_traffic_prefixes(&self) -> Result<Vec<TrafficPrefix>>")
    );
    // The editor dialog asks for the five pieces.
    assert!(pages_source.contains("let mut prefix_editor_open = use_signal(|| false);"));
    assert!(pages_source.contains("let mut prefix_editor_name = use_signal(String::new);"));
    assert!(pages_source.contains("let mut prefix_editor_address = use_signal(String::new);"));
    assert!(pages_source.contains("let mut prefix_editor_port = use_signal(String::new);"));
    assert!(
        pages_source.contains("let mut prefix_editor_kind = use_signal(|| \"all\".to_string());")
    );
    assert!(pages_source.contains(
        "let mut prefix_editor_icon = use_signal(|| crate::model::PREFIX_ICONS[0].to_string());"
    ));
    assert!(
        pages_source
            .contains("let prefix_icon_row: Vec<(String, bool)> = crate::model::PREFIX_ICONS")
    );
    assert!(pages_source.contains("class: \"prefix-editor\""));
    assert!(pages_source.contains("label: t.make_prefix.to_string()"));
    assert!(pages_source.contains("let mut save_prefix_editor = move || {"));
    assert!(pages_source.contains("let mut delete_prefix_at = move |index: usize| {"));
    // The matching rules the report called good are untouched.
    assert!(
        traffic_model
            .contains("pub fn matches_connection(&self, connection: &TrafficConnection) -> bool")
    );
    assert!(traffic_model.contains("pub fn normalise(&mut self)"));

    // ── The version is bumped so a stale binary is recognisable ──────
    // v0.9.59 CORRECTION: the report's "reverted prefix" was NOT a stale
    // binary — the v0.9.58-a build really was cut from the v0.9.55 base
    // (two diverged v0.9.58 trees); v0.9.59 is the merge that carries the
    // v0.9.56/57 prefix system and the v0.9.58 listener fixes together.
    // v0.9.61: the historical version pins relax to the line's presence —
    // the ONE tree bumps forward; only each delivery's own test pins its
    // exact number. v1.0.0: the prefix itself relaxes away — the tree left
    // the 0.9. era behind, so the pin is any quoted version line.
    assert!(manifest_source.contains("version = \""));
}

/// v0.9.59: the consolidation release — ONE tree again. The field
/// report: "I feel you went back several previous versions and are
/// editing one of them — which version are you editing, and what
/// versions do you have?" The answer lived on disk: TWO v0.9.58 trees
/// had diverged (one built on v0.9.57, one on v0.9.55), each missing
/// the other's fixes. This contract holds the merge and the three
/// field-report fixes that came with it.
#[test]
fn v0959_one_tree_policy_routing_and_privileged_attribution() {
    let traffic_source = include_str!("../../netscope-core/src/services/traffic.rs");
    let manifest_source = include_str!("../../../Cargo.toml");

    // ── The merge: BOTH v0.9.58 lines live in ONE file ────────────────
    // From the v0.9.57-based line: the per-socket prefix evidence.
    assert!(traffic_source.contains("fn parse_interface_routes("));
    assert!(traffic_source.contains("fn prefix_contains("));
    assert!(traffic_source.contains("fn normalise_ip(ip: IpAddr) -> String {"));
    // From the v0.9.55-based line: the privileged attribution.
    assert!(traffic_source.contains("fn active_tunnel_interfaces() -> Vec<String> {"));
    assert!(traffic_source.contains(
        "fn privileged_engine_hints(tunnel_interfaces: &[String]) -> HashMap<String, String> {"
    ));
    assert!(traffic_source.contains("fn privileged_listener_identity("));
    assert!(traffic_source.contains("fn root_run_proxy_engine_is_attributed_by_name()"));

    // ── `ss -a`: the LISTEN rows must reach the pipeline ─────────────
    assert!(traffic_source.contains("const SS_ARGUMENTS: &[&str]"));
    assert!(traffic_source.contains(".args(SS_ARGUMENTS)"));
    assert!(traffic_source.contains("fn ss_invocation_must_include_listening_sockets()"));

    // ── Policy routing: TUN routes in NON-MAIN tables ────────────────
    assert!(traffic_source.contains("fn parse_policy_routes("));
    assert!(traffic_source.contains("table\", \"all\"]"));
    assert!(
        traffic_source
            .contains("fn policy_device_for(&self, address: &IpAddr) -> Option<String> {")
    );
    assert!(
        traffic_source.contains("fn physical_prefix_contains(&self, address: &IpAddr) -> bool {")
    );
    assert!(
        traffic_source.contains("fn policy_routed_full_tunnel_classifies_internet_rows_as_tun()")
    );

    // ── Root-run engines + TIME-WAIT noise ──────────────────────────
    assert!(traffic_source.contains(
        "let privileged_identity = privileged_listener_identity(engine_hints, tunnel_interfaces);"
    ));
    assert!(traffic_source.contains("|| (row.process == \"unknown\" && listener.privileged)"));
    assert!(traffic_source.contains("row.state != \"TIME-WAIT\""));
    assert!(traffic_source.contains("fn time_wait_kernel_rows_are_dropped()"));

    // ── The route-show fallback for the default device ──────────────
    assert!(
        traffic_source
            .contains("fn lowest_metric_default_device(route_show: &str) -> Option<String> {")
    );
    assert!(traffic_source.contains("fn default_route_device(family: &str) -> Option<String> {"));

    // v0.9.61: the historical version pins relax to the line's presence —
    // the ONE tree bumps forward; only each delivery's own test pins its
    // exact number. v1.0.0: the same prefix relaxation as the v0958 pin
    // above — the version line's presence is the invariant, never its
    // 0.9. prefix.
    assert!(manifest_source.contains("version = \""));
}

/// v0.9.60 → v0.9.61: the Traffic Watch field-report pass — (1) the VPN/proxy
/// provider summary moved OUT of the connection inventory and now — after
/// the v0.9.61 correction — lives in its OWN island directly BELOW the
/// prefixes island (not nested inside it); (2) the Find box stays beside the
/// route chips on ONE row at every window size; (3) the meaningless arrow
/// left the dropdown group headers (single rows and the rows INSIDE a
/// dropdown keep theirs); (4) the usage measurement is keyed PER SOCKET —
/// exact monotonic steps, no starvation after a process replaces its
/// sockets, no history re-count after a transient sample miss — and the
/// main-row chip sums every dropdown sub-row of the process into its one
/// value.
#[test]
fn v0960_sub_island_toolbar_pin_arrowless_headers_and_per_socket_usage() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let usage_source = include_str!("../src/services/usage.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let manifest_source = include_str!("../../../Cargo.toml");

    // ── 1. The provider island is a STANDALONE island BELOW the prefixes
    // island (the v0.9.61 correction of the v0.9.60 nesting).
    assert!(pages_source.contains("Island { title: t.traffic_providers_title.to_string(),"));
    assert!(pages_source.contains("class: Some(\"traffic-provider-island\".to_string()),"));
    assert!(pages_source.contains("div { class: \"traffic-provider-list\","));
    // The retired inventory placement (the v0.9.57 panel) is gone from
    // the markup AND from the stylesheet; the v0.9.60 nested sub-island
    // shell is retired too.
    assert!(!pages_source.contains("div { class: \"traffic-providers\""));
    assert!(!css_source.contains(".traffic-providers {"));
    assert!(!pages_source.contains("traffic-sub-island"));
    assert!(!css_source.contains(".traffic-sub-island {"));
    assert!(!css_source.contains(".traffic-sub-island-title {"));
    assert!(css_source.contains(".traffic-provider-list {"));
    // It renders between the prefix island and the Make/Edit dialog —
    // i.e. its own island AFTER the prefixes island closes.
    let prefix_island = pages_source
        .find("Island { title: t.prefix_island.to_string()")
        .expect("prefix island present");
    let provider_island = pages_source
        .find("Island { title: t.traffic_providers_title.to_string()")
        .expect("provider island present");
    let prefix_dialog = pages_source
        .find("// v0.9.56: the Make/Edit-prefix DIALOG")
        .expect("prefix dialog present");
    assert!(prefix_island < provider_island && provider_island < prefix_dialog);
    // The privacy gate + the three-line cap travel with the island.
    assert!(pages_source.contains("if !privacy && !snapshot.providers.is_empty()"));
    assert!(pages_source.contains("snapshot.providers.iter().take(3)"));

    // ── 2. The toolbar: one nowrap row at ANY window size ───────────
    assert!(css_source.contains(
        ".traffic-toolbar { display: flex; align-items: center; gap: 10px; flex-wrap: nowrap; direction: ltr; margin-bottom: 10px; }"
    ));
    assert!(css_source.contains(
        ".traffic-toolbar .traffic-search { flex: 0 1 30%; max-width: 34%; min-width: 64px; }"
    ));
    assert!(css_source.contains(
        ".traffic-toolbar .filter-chips { flex: 1 1 auto; min-width: 0; justify-content: flex-end; }"
    ));
    // The old 720px column override (the field report's "the Find box
    // jumps onto its own line above") is retired.
    assert!(!css_source.contains(".traffic-toolbar { flex-direction: column;"));

    // ── 3. The arrow leaves the dropdown group headers ─────────────
    // The header's arrow + target icon are gated on the single-row case;
    // the sub-rows inside the dropdown keep their own arrow + target.
    assert!(pages_source.contains("// v0.9.60: the arrow rides"));
    assert!(pages_source.contains("if group.rows.len() == 1 {"));
    assert!(pages_source.contains("class: \"peer-arrow\""));
    assert!(pages_source.contains("fn TargetAppIcon("));

    // ── 4. The usage measurement is keyed PER SOCKET ────────────────
    assert!(
        usage_source.contains("pub type UsageSample = HashMap<(String, String, String), u64>;")
    );
    assert!(usage_source.contains(
        "pub fn usage_increments(\n    current: &UsageSample,\n    previous: &UsageSample,\n) -> HashMap<String, u64> {"
    ));
    // Per-socket INSERT (a duplicated row never double counts).
    assert!(usage_source.contains("sockets.insert(socket, bytes);"));
    // The session map the main-row chip reads stays PER PROCESS — every
    // socket (every dropdown sub-row) of one process sums into it.
    assert!(usage_source.contains("*per_process.entry(socket.0.clone()).or_insert(0) += step;"));
    assert!(app_source.contains("let increments = usage_increments(&current, &previous);"));
    assert!(app_source.contains("// v0.9.60: the samples are PER SOCKET"));
    // The regression locks: socket replacement, multi-socket aggregation
    // and the session-start seeding all have unit tests.
    assert!(usage_source.contains("fn per_socket_increments_survive_socket_replacement()"));
    assert!(usage_source.contains("fn increments_aggregate_every_socket_of_one_process()"));
    assert!(usage_source.contains("fn session_start_sample_seeds_pre_existing_sockets()"));
    // The chip rides ONLY the main process row (the traffic-row-side of
    // the group header), never a dropdown sub-row.
    assert!(pages_source.contains("// v0.9.60: the usage chip rides ONLY the"));

    assert!(manifest_source.contains("version = \"1.1.1\""));
}

/// v0.9.61: the tab-parking + heading-consistency pass — (1) leaving a
/// tab parks its automatic background work after a 30-second grace (the
/// field report: "only the tab I'm on should work; after the tab changes
/// run a timer, and when it ends switch the previous tab off") while the
/// user-owned background jobs (a started speed test, SSH server actions,
/// the usage-measurement session) are deliberately exempt; (2) the four
/// dashboard network islands park their scanning/paused pill BESIDE the
/// island title while the prefix dropdown keeps the far end; (3) the
/// Speed Test endpoint-health island's Refresh button and WORKING/ALL
/// chips ride its heading; (4) the SSH page retires its SECURE SHELL
/// eyebrow and moves the server + connect actions into the island
/// headings; (5) every diagnostics tool row carries a four-line hover
/// card (tool / use / importance / which app part needs it).
#[test]
fn v0961_tab_parking_and_heading_consistency() {
    let core_pages_source = include_str!("../src/pages.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let i18n_source = include_str!("../src/i18n.rs");
    let diagnostics_source = include_str!("../src/services/diagnostics.rs");

    // ── 1. The tab-away parking clock ────────────────────────────────
    assert!(core_pages_source.contains("pub const PAGE_PARK_GRACE_SECS: u64 = 30;"));
    assert!(core_pages_source.contains("pub fn page_alive_within("));
    // The scheduler marks the active page each tick and gates the three
    // automatic cadences on the alive rule.
    assert!(app_source.contains("// v0.9.61: the tab-away parking clock."));
    assert!(app_source.contains("let page_seen = use_signal("));
    assert!(app_source.contains("scans_have_a_viewer"));
    assert!(app_source.contains("environment_has_a_viewer"));
    assert!(
        app_source.contains(
            "if scan_due && scan_allowed && !current.is_running && scans_have_a_viewer {"
        )
    );
    assert!(app_source.contains("&& environment_has_a_viewer"));
    assert!(app_source.contains("let traffic_page_active = alive(AppPage::TrafficWatch);"));
    // The user-owned background jobs are untouched: the speed-test run,
    // the usage sampler and the SSH refreshes keep their own spawns with
    // no page gate.
    assert!(app_source.contains("match run_speed_test("));
    assert!(app_source.contains("let mut previous = sample_process_usage().await;"));
    assert!(app_source.contains("fn refresh_ssh("));
    // Exactly the three intended cadences are gated — Dashboard ×2 and
    // Mirrors (scans), TrafficWatch ×2 (environment + traffic refresh);
    // nothing else in the shell consults the parking clock.
    assert_eq!(app_source.matches("alive(AppPage::").count(), 5);

    // ── 2. The dashboard pill beside the title ─────────────────────
    assert!(components_source.contains("heading_after_title: Option<Element>,"));
    assert!(
        components_source
            .contains("if let Some(after_title) = &heading_after_title { {after_title.clone()} }")
    );
    // All four network islands use heading_after_title for the scan pill
    // and keep the dropdown alone in heading_extra.
    assert_eq!(
        pages_source.matches("heading_after_title: rsx! {").count(),
        4
    );
    for flag in [
        "scan_global_providers",
        "scan_inside_providers",
        "scan_global_sites",
        "scan_inside_sites",
    ] {
        let pill_at = pages_source
            .find(&format!("ScanToggle {{ running: settings.{flag},"))
            .unwrap_or_else(|| panic!("pill island missing for {flag}"));
        let window_start = pill_at.saturating_sub(80);
        assert!(pages_source[window_start..pill_at].contains("heading_after_title: rsx! {"));
    }

    // ── 3. The endpoint-health heading actions ─────────────────────
    assert!(
        pages_source.contains("div { class: \"island-heading-actions endpoint-health-actions\",")
    );
    assert!(pages_source.contains("label: t.refresh_health.to_string()"));
    assert!(pages_source.contains("(t.mode_working.to_string(), \"WORKING\".to_string())"));
    assert!(!pages_source.contains("endpoint-health-toolbar"));
    assert!(!css_source.contains(".endpoint-health-toolbar {"));
    assert!(css_source.contains(".endpoint-health-island .island-heading { flex-wrap: wrap; }"));
    assert!(
        css_source
            .contains(".endpoint-health-actions { flex-wrap: wrap; justify-content: flex-end; }")
    );

    // ── 4. The SSH page: no eyebrow, actions in the headings ───────
    assert!(!pages_source.contains("{t.ssh_eyebrow}"));
    assert!(pages_source.contains("div { class: \"island-heading-actions ssh-server-actions\","));
    assert!(pages_source.contains("label: server_action_label"));
    assert!(pages_source.contains("label: boot_action_label"));
    assert!(pages_source.contains("class: Some(\"ssh-server-island\".to_string()),"));
    assert!(
        css_source.contains(".ssh-server-actions { flex-wrap: wrap; justify-content: flex-end; }")
    );
    // The Connect-in-new-terminal button rides the connect island
    // heading; its old in-content row is gone from the page body.
    let connect_island = pages_source
        .find("Island { title: t.connect_island.to_string(),")
        .expect("connect island present");
    let connect_button = pages_source
        .find("label: t.connect_terminal.to_string(),")
        .expect("connect button present");
    assert!(connect_island < connect_button);
    let server_island = pages_source
        .find("Island { title: t.ssh_server.to_string()")
        .expect("server island present");
    let sessions_island = pages_source
        .find("Island { title: t.sessions_devices.to_string()")
        .expect("sessions island present");
    assert!(server_island < connect_island && connect_island < sessions_island);

    // ── 5. The diagnostics hover card ───────────────────────────────
    assert!(i18n_source.contains("pub fn tool_hover(&self, tool: &ToolStatus) -> String"));
    assert!(
        i18n_source.contains("pub fn tool_importance(&self, group: ToolGroup) -> &'static str")
    );
    assert!(i18n_source.contains("fn english_tool_note(name: &str)"));
    // The card's shape: tool / use / importance / note, both languages.
    assert!(i18n_source.contains("ابزار {}\\nکاربرد: {}\\nاهمیت: {}"));
    assert!(i18n_source.contains("Tool {}\\nUse: {}\\nImportance: {}"));
    // The row carries the card through the data-tip bubble, and the
    // bubble goes multi-line for the diag-tools list only.
    assert!(pages_source.contains("for (tool, hover) in tool_rows"));
    assert!(pages_source.contains("\"data-tip\": \"{hover}\","));
    assert!(css_source.contains(".table-list.diag-tools [data-tip]::after {"));
    assert!(css_source.contains("white-space: pre-line;"));
    // The requirement groups exist to feed the importance line.
    assert!(diagnostics_source.contains("pub enum ToolGroup"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.62 field report, three items:
///
/// 1. the OCEAN family — the Bubble family renamed (a field report:
///    "rename bubble to ocean; add some fish that swim, plus more
///    bubbles — say fifteen percent more bubbles; raise the twinkle
///    count thirty percent; raise the meteors ten percent and randomise
///    their lifetime between one and three seconds"): the persisted
///    slug stays `"bubble"` so no stored setting migrates, ~12% of the
///    family's spawns become FISH — horizontal whole-surface cruisers
///    nose-first through a baked constant 0°/180° rotation — the
///    family density lifts to 1.45× (netting the bubbles their +15%
///    over the v0.9.55 count even after the fish take their slice, and
///    the twinkles their +30%), the meteor draw rides 22%→24% and the
///    meteor lifetime is a RANDOM 1–3 s;
/// 2. the animation rows RENAMED — the picker is "Background animation"
///    (انیمیشنِ پس‌زمینه) and the per-surface toggles are "Sidebar
///    backdrop" / "Content backdrop" (پس‌زمینهٔ سایدبار / پس‌زمینهٔ محتوا);
/// 3. the SSH page's Refresh rides the server island's heading BESIDE
///    the Start/Stop-server button (never between the two server
///    actions) and Advanced-settings rides the connect island's heading
///    at the Connect-in-new-terminal button's own right; the action
///    buttons' vertical size shrank 15% (34px → 29px).
#[test]
fn v0962_ocean_fish_the_backdrop_renames_and_the_ssh_heading_moves() {
    let css_source = include_str!("../../../assets/main.css");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let search_source = include_str!("../src/search.rs");

    // ── Item 1: the Ocean family and its two members ───────────────────
    // The slug never migrated: an existing install's stored "bubble"
    // still selects the Ocean family; the fish draw is a probability
    // inside spawn_bubble; the fish's own spawn function, the whole-
    // surface crossing and the constant nose live in the in-file
    // battery (v0961's contract test above already pins the enum, the
    // dispatcher and the CSS bodies).
    assert!(petals_source.contains("\"bubble\" => Self::Ocean,"));
    assert!(petals_source.contains(
        "if rng.chance(0.20) {\n        return spawn_fish(id, rng, geometry, profile);\n    }"
    ));
    assert!(petals_source.contains("pub fn spawn_fish("));
    assert!(petals_source.contains("let nose = if dir > 0.0 { 180.0 } else { 0.0 };"));
    assert!(petals_source.contains("sway_h: 0.0,\n        sway_h2: 0.0,"));
    // The Blink arm: the meteor draw and its RANDOM lifetime.
    assert!(petals_source.contains("let meteor = rng.chance(0.24);"));
    assert!(petals_source.contains("rng.between(1.0, 3.0),"));
    // The density factors: 1.45 for both families, the blossom baseline
    // untouched — and the in-file battery holds them.
    assert!(
        petals_source
            .contains("Self::Flower => 1.0,\n            Self::Ocean | Self::Blink => 1.45,")
    );
    assert!(
        petals_source.contains("fn the_ocean_and_blink_families_fly_the_v0962_density_report()")
    );
    // The renderer picks the fish's own span class through the flag.
    assert!(shell_source.contains(
        "PetalBody { kind: span.kind, meteor: span.meteor, fish: span.fish, seaweed: span.perennial, lightning: span.lightning, snowbank: span.snowbank }"
    ));
    assert!(shell_source.contains("if seaweed {\n                rsx! { span { class: \"sidebar-petal-seaweed\" } }\n            } else if fish {\n                rsx! { span { class: \"sidebar-petal-fish\" } }"));
    // The fish CSS silhouette: the elliptical body, the forked caudal
    // fin, the eye dot.
    assert!(css_source.contains(".sidebar-petal-fish {"));
    assert!(css_source.contains("clip-path: polygon(0% 50%, 100% 0%, 72% 50%, 100% 100%);"));
    assert!(css_source.contains("width: calc(var(--size) * 2.6);"));

    // ── Item 2: the renamed animation rows ─────────────────────────────
    assert!(i18n_source.contains("waterfall_animation_label: \"Background animation\","));
    assert!(i18n_source.contains("opt_waterfall_bubble: \"Ocean\","));
    assert!(i18n_source.contains("waterfall_animation_label: \"انیمیشنِ پس‌زمینه\","));
    assert!(i18n_source.contains("opt_waterfall_bubble: \"اقیانوس\","));
    assert!(i18n_source.contains("sidebar_waterfall_label: \"Sidebar backdrop\","));
    assert!(i18n_source.contains("content_waterfall_label: \"Content backdrop\","));
    assert!(i18n_source.contains("sidebar_waterfall_label: \"پس‌زمینهٔ سایدبار\","));
    assert!(i18n_source.contains("content_waterfall_label: \"پس‌زمینهٔ محتوا\","));
    // The search index rides the same labels — no stale "waterfall"
    // wording leaks into the settings search.
    assert!(
        search_source
            .contains("(t.waterfall_animation_label, \"appearance\", \"waterfall-animation\")")
    );
    assert!(
        search_source
            .contains("(t.sidebar_waterfall_label, \"appearance\", \"sidebar-waterfall\")")
    );
    assert!(
        search_source
            .contains("(t.content_waterfall_label, \"appearance\", \"content-waterfall\")")
    );

    // ── Item 3: the SSH heading moves + the shorter buttons ──────────
    // The page-header band is GONE from the SSH page (both of its
    // buttons moved into the islands' own headings) — and with it the
    // page's own header-actions cluster, the only one the file carried.
    assert!(!pages_source.contains("header-actions"));
    assert!(pages_source.contains("v0.9.62: the header row"));
    assert!(pages_source.contains("retired with its last duties"));
    // The Refresh action rides the server island's heading actions,
    // DOM-first — ADJACENT to the Start/Stop-server button and never
    // between the two server actions.
    let server_actions = pages_source
        .find("div { class: \"island-heading-actions ssh-server-actions\",")
        .unwrap();
    let server_block = &pages_source[server_actions
        ..pages_source
            .find("div { class: \"server-grid\",")
            .expect("the server grid follows")];
    let refresh_at = server_block
        .find("label: t.refresh.to_string()")
        .expect("refresh beside the server action");
    let start_at = server_block
        .find("label: server_action_label")
        .expect("the server action button");
    let boot_at = server_block
        .find("label: boot_action_label")
        .expect("the boot action button");
    assert!(
        refresh_at < start_at,
        "refresh must sit at the start button's own side"
    );
    assert!(start_at < boot_at, "the server pair keeps its order");
    // The Advanced-settings action rides the connect island's heading,
    // DOM-first again — at the connect button's own RIGHT in the RTL row.
    let connect_actions = pages_source
        .find("Island { title: t.connect_island.to_string(),")
        .unwrap();
    let connect_block = &pages_source[connect_actions
        ..pages_source
            .find("SectionLabel { title: t.quick_connect.to_string(),")
            .unwrap()];
    let advanced_at = connect_block
        .find("label: t.advanced_settings.to_string()")
        .expect("advanced settings beside connect");
    let connect_at = connect_block
        .find("label: t.connect_terminal.to_string(),")
        .expect("the connect button");
    assert!(
        advanced_at < connect_at,
        "advanced settings sits at connect's right (RTL)"
    );
    // The action buttons shrank 15% vertically — the text untouched.
    assert!(css_source.contains(".action-button { min-height: 29px;"));
    assert!(!css_source.contains(".action-button { min-height: 34px;"));
}

/// v0.9.63 field report — the self-update system, five steps:
///
/// 1. at startup the app reads its OWN version (`CURRENT_VERSION`) and the
///    AppImage it runs from (`running_app_image`), and discovers every
///    installed copy the Install button can have created — the ~/Applications
///    and ~/AppImages folder copies, the .desktop entry's `Exec=` target and
///    the `~/.local/bin` wrapper's target (`find_update_plan`);
/// 2. an older installed copy raises ONE popup with two ICON buttons — ✓
///    update and ✗ decline (`UpdateDialog` / `UpdateDialogPhase`);
/// 3. accepting copies the running AppImage EXACTLY into the old install's
///    directory under its canonical versioned name and rebuilds the .desktop
///    entry from scratch for the new file (`perform_update` +
///    `write_entry_files_at`), refreshing the desktop shortcut and PATH
///    wrapper wherever they exist;
/// 4. every older copy moves to the freedesktop trash — `gio trash` first,
///    the spec's `files/` + `.trashinfo` pair otherwise — never a hard delete;
/// 5. declining hides the popup for THIS session only; the next launch
///    checks again. The Install flow stays the one explicit desktop-writing
///    action — the startup check itself only READS.
#[test]
fn v0963_the_self_update_popup_and_the_precise_replacement() {
    let css_source = include_str!("../../../assets/main.css");
    let main_source = include_str!("../../netscope-gui/src/main.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let updater_source = include_str!("../src/services/updater.rs");
    let services_source = include_str!("../src/services/mod.rs");
    let desktop_entry_source = include_str!("../src/platform/desktop_entry.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── Step 1: the version check and the discovery sources ──────────────
    assert!(
        updater_source.contains("pub const CURRENT_VERSION: &str = env!(\"CARGO_PKG_VERSION\");")
    );
    assert!(updater_source.contains("pub fn running_app_image()"));
    assert!(updater_source.contains("pub fn find_update_plan()"));
    // The discovery reads the two Install-flow home folders, the entry's
    // Exec target and the PATH wrapper's target — the exact places the
    // Install button writes.
    assert!(updater_source.contains("HomeFolder::Applications, HomeFolder::AppImages"));
    assert!(updater_source.contains("fn entry_exec_target()"));
    assert!(updater_source.contains("fn path_command_target()"));
    // The version comes out of the FILE NAME; the comparison is numeric.
    assert!(updater_source.contains("pub fn parse_version_from_stem"));
    assert!(updater_source.contains("pub fn is_older_than"));
    // The new file keeps the canonical versioned name so the NEXT update
    // can date it again from its name alone.
    assert!(updater_source.contains("fn canonical_file_name(version: &str)"));
    assert!(updater_source.contains("pub fn perform_update(plan: &UpdatePlan)"));
    // v0.9.70: the re-export carries the remote half's entries too
    // (is_installed, perform_update_from, remote_update_plan).
    assert!(services_source.contains("pub use updater::{"));
    assert!(services_source.contains("is_installed, perform_update,"));
    assert!(services_source.contains("perform_update_from, remote_update_plan,"));

    // ── Step 2: the startup check rides a one-shot hook in the shell ────
    // Read-only at startup: the discovery call only finds a plan; the
    // desktop entry is never written automatically at launch.
    assert!(app_source.contains("spawn_blocking(services::updater::find_update_plan)"));
    assert!(!main_source.contains("install_desktop_integration"));
    assert!(!app_source.contains("install_desktop_integration()"));
    // The dialog is mounted at the SHELL level — the question belongs to
    // no single page — and only when a plan exists.
    assert!(app_source.contains("UpdateDialog {"));
    // Accepting runs the plan through the blocking pool like every other
    // filesystem-heavy flow; declining only hides it for this session.
    assert!(app_source.contains("services::updater::perform_update(&plan)"));
    assert!(app_source.contains("update_dialog.set(UpdateDialogPhase::Hidden);"));

    // ── Step 3: the exact replacement + the entry rebuilt from scratch ──
    // The update writes the entry through the SAME parameterised writer
    // the install flow owns — one canonical entry writer, two callers.
    // v0.9.67: `exec` is the full Exec command line now (&str) — the
    // updater passes the new AppImage path's line.
    assert!(
        desktop_entry_source
            .contains("pub(crate) fn write_entry_files_at(entry: &Path, icon: &Path, exec: &str)")
    );
    assert!(
        desktop_entry_source
            .contains("write_entry_files_at(&desktop_entry_path()?, &desktop_icon_path()?, exec)")
    );
    assert!(updater_source.contains("desktop_entry::write_entry_files_at("));
    // The shortcut and PATH wrapper are REFRESHED, never invented.
    // v0.9.65: the shortcut step grew into the DISCOVERY + delete + rebuild
    // (a field report: "the desktop shortcut stops working after the update —
    // detect it too, delete it, build it again for the new version").
    assert!(updater_source.contains("shortcuts: discover_desktop_shortcuts(),"));
    assert!(
        updater_source
            .contains("fn discover_desktop_shortcuts_in(roots: &[PathBuf]) -> Vec<PathBuf> {")
    );
    assert!(updater_source.contains("fn shortcut_is_ours(path: &Path) -> bool {"));
    assert!(updater_source.contains("let _ = std::fs::remove_file(shortcut);"));
    assert!(updater_source.contains("desktop_entry::mark_desktop_trusted(shortcut);"));
    assert!(updater_source.contains("targets.command.as_ref().filter(|path| path.exists())"));

    // ── Step 4: the trash, never the shredder ────────────────────────────
    assert!(updater_source.contains("pub fn trash_file(path: &Path)"));
    assert!(updater_source.contains(".arg(\"trash\")"));
    assert!(
        updater_source.contains("fn trash_info_contents(original: &Path, deletion_date: &str)")
    );
    assert!(updater_source.contains("[Trash Info]"));
    assert!(updater_source.contains("DeletionDate="));

    // ── The popup itself: the two icon buttons ──────────────────────────
    assert!(components_source.contains("pub enum UpdateDialogPhase"));
    assert!(components_source.contains("pub fn UpdateDialog("));
    // ✓ carries the ok role, ✗ the error role — the question's grammar.
    assert!(components_source.contains("class: \"update-icon-button ok\""));
    assert!(components_source.contains("class: \"update-icon-button no\""));
    assert!(components_source.contains("span { class: \"update-icon\", \"✓\" }"));
    assert!(components_source.contains("span { class: \"update-icon\", \"✗\" }"));
    // The destination line shows exactly where the new build will land.
    assert!(components_source.contains("class: \"update-destination\", dir: \"ltr\""));

    // ── The strings, both languages ─────────────────────────────────────
    // The exact pairs, so a drift in either language fails loudly.
    for (field, en, fa) in [
        (
            "update_title",
            "Update the installed version",
            "به‌روزرسانی نسخهٔ نصب‌شده",
        ),
        ("update_confirm", "Update", "به‌روزرسانی"),
        ("update_decline", "No", "نه"),
        ("update_busy", "Updating…", "در حال به‌روزرسانی…"),
        ("update_close", "Close", "بستن"),
        (
            "update_failed",
            "The update could not run.",
            "به‌روزرسانی انجام نشد.",
        ),
    ] {
        assert!(
            i18n_source.contains(&format!("{field}: \"{en}\"")),
            "missing En string for {field}"
        );
        assert!(
            i18n_source.contains(&format!("{field}: \"{fa}\"")),
            "missing Fa string for {field}"
        );
    }
    assert!(i18n_source.contains("pub fn update_prompt(&self, old: &str, new: &str)"));
    // v0.9.74 rewrote this signature: the done note gained the
    // `source_trashed` clause (the running copy follows the old ones into
    // the trash after the update's copy lands).
    assert!(i18n_source.contains(
        "pub fn update_done_note(\n        &self,\n        old: &str,\n        new: &str,\n        path: &str,\n        shortcut_refreshed: bool,\n        path_command_refreshed: bool,\n        source_trashed: bool,\n    )"
    ));
    assert!(i18n_source.contains("به سطل زباله رفت"));
    assert!(i18n_source.contains("moved to the trash"));

    // ── The paint: base family + both materials ─────────────────────────
    assert!(css_source.contains(".update-dialog {"));
    assert!(css_source.contains(".update-icon-button.ok .update-icon"));
    assert!(css_source.contains(".update-icon-button.no .update-icon"));
    assert!(css_source.contains("[data-material=\"aero\"] .update-dialog"));
    assert!(css_source.contains("[data-material=\"aqua\"] .update-dialog"));
    // The icon buttons ride the compact 29px body size family.
    assert!(css_source.contains(".update-icon-button { display: inline-flex; align-items: center; gap: 8px; min-height: 29px;"));
}

/// v0.9.64 field reports — three asks:
///
/// 1. the update popup carries a MINI CHANGE SUMMARY ("the popup should
///    also simply list what the new version adds — a tiny summary:
///    performance, animations, bug fixes");
/// 2. the Ocean animation grew alive fish ("not only left-to-right —
///    let them rise or dip mid-way, let their speed change, or suddenly
///    turn 180 degrees") and SEAWEED on the seabed ("seaweed at the
///    bottom that slowly sways left and right at random, with random
///    sizes, small and big — keep the counts low, nothing crowded");
/// 3. the update's desktop integrations must be refreshed AND reported
///    ("it updates the .desktop file but not the desktop shortcut —
///    and the add-to-path should be updated too, so its execution never
///    hits a problem": the flow already refreshes both wherever they
///    exist; the DONE NOTE now names every integration it rewrote).
#[test]
fn v0964_the_update_notes_the_living_ocean_and_the_reported_integrations() {
    let css_source = include_str!("../../../assets/main.css");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── Item 1: the popup's mini change summary ───────────────────────
    // The heading exists in both languages; the localized notes list is
    // one method every release re-cuts beside its CHANGELOG entry.
    assert!(i18n_source.contains("update_notes_heading: \"What's new\","));
    assert!(i18n_source.contains("update_notes_heading: \"تازه‌های این نسخه\","));
    assert!(i18n_source.contains("pub fn update_notes(&self) -> Vec<String> {"));
    // The dialog renders the notes between the question and the
    // destination line. v0.9.70: the heading and the list are SUBJECT-
    // derived now (the running build's own notes for a local plan, the
    // GitHub release's own body for a remote one) — the literals live in
    // the Local arm's tuple.
    assert!(components_source.contains("div { class: \"update-notes\","));
    assert!(components_source.contains("t.update_notes_heading,"));
    // v0.9.74: the Local arm takes the live changelog cut — the static
    // `t.update_notes(),` list is the fallback inside that method now,
    // so this assertion follows the arm to `update_notes_between`.
    assert!(
        components_source.contains("t.update_notes_between(&plan.old_version, &plan.new_version),")
    );
    // v0.9.76: the loop keys the items by INDEX — the changelog can
    // repeat a bullet's text across version sections and duplicate
    // `key: "{note}"` broke the popup's list.
    assert!(components_source.contains("for (index, note) in notes.iter().enumerate() {"));
    // The paint: the notes card.
    assert!(css_source.contains(".update-notes {"));
    assert!(css_source.contains(".update-notes-heading {"));
    assert!(css_source.contains(".update-notes li {"));

    // ── Item 2a: the living fish ─────────────────────────────────────
    // The Pulse easing — the speed swells that never stall or backtrack.
    assert!(petals_source.contains("Pulse,"));
    assert!(petals_source.contains("Self::Pulse => {"));
    assert!(petals_source.contains("progress - 0.30 * (std::f32::consts::TAU * progress).sin()"));
    // The fish split: the explorers (the out-and-back 180°-turn fish)
    // fell to ONE IN EVERY HUNDRED fish in v0.9.66 (a field report:
    // "reduce the turners — every 100 fish, 1 should turn"), the rest
    // crossers with the deeper dives, the stronger bobbing, the
    // tail flutter and the Pulse in the pool.
    assert!(petals_source.contains("if rng.chance(0.01) {\n        return spawn_explorer_fish(id, rng, geometry, profile);\n    }\n    spawn_crosser_fish(id, rng, geometry, profile)"));
    assert!(petals_source.contains("fn explorers_turn_one_in_every_hundred_fish()"));
    assert!(petals_source.contains("fn spawn_crosser_fish("));
    assert!(petals_source.contains("fn spawn_explorer_fish("));
    // The crosser's deeper mid-way dives and climbs (±38px control jitter).
    assert!(petals_source.contains("rng.between(-38.0, 38.0)"));
    // The explorer's REAL 180° turn — the full half-turn baked into the
    // rotation, banking through the apex and ending facing the way it
    // swims home.
    assert!(petals_source.contains("let rotation_total = rng.sign() * 180.0;"));
    // Both fish wag their tails (±5–9°) — a fish that swims, not tumbles.
    assert!(petals_source.contains("flutter_amplitude: rng.between(5.0, 9.0),"));

    // ── Item 2b: the seaweed ──────────────────────────────────────────
    // v0.9.68 SUPERSEDES the transient draw: the strand that this
    // battery pinned as a spawn-stream member (the ~8% budget draw, the
    // 2.4× life, the cap walk) is RETIRED — the seaweed is the PERENNIAL
    // GARDEN now (see the v0968 battery for its full contract): exactly
    // 2 strands on the Sidebar island and 3 on the content panel, planted
    // once, never re-rolled, never expired, anchored to the seabed
    // through CSS so a resize never moves them. What SURVIVES from this
    // battery's own contract: the blade renders through its own rooted
    // class and pivot, and the in-file garden battery holds the rest.
    assert!(shell_source.contains(
        "if seaweed {\n                rsx! { span { class: \"sidebar-petal-seaweed\" } }"
    ));
    assert!(shell_source.contains(
        "PetalBody { kind: span.kind, meteor: span.meteor, fish: span.fish, seaweed: span.perennial, lightning: span.lightning, snowbank: span.snowbank }"
    ));
    assert!(css_source.contains(".sidebar-petal-seaweed {"));
    assert!(css_source.contains("transform-origin: 50% 100%;"));
    // The retired transient draw is really gone: no budget flag, no cap
    // walk, no spawned strand inside the stream dispatcher.
    assert!(!petals_source.contains("allow_seaweed"));
    assert!(!petals_source.contains("fn spawn_seaweed("));
    // The in-file battery holds the garden's own contract.
    assert!(
        petals_source
            .contains("fn the_perennial_garden_plants_the_exact_count_and_never_lets_go()")
    );

    // ── Item 3: the update's reported integrations ────────────────────
    // The done note names every integration the run refreshed — the
    // entry, the desktop shortcut, the PATH command — in both languages.
    assert!(i18n_source.contains("\"شورتکات دسکتاپ از نو نوشته شد\".to_string()"));
    assert!(i18n_source.contains("\"فرمان sakura-netscope به فایل جدید اشاره می‌کند\".to_string()"));
    assert!(i18n_source.contains("\"the desktop shortcut was refreshed\".to_string()"));
    assert!(
        i18n_source
            .contains("\"the sakura-netscope command now points at the new file\".to_string()")
    );
    // The shell passes the report's own refresh flags into the note.
    assert!(app_source.contains("report.shortcut_refreshed,"));
    assert!(app_source.contains("report.path_command_refreshed,"));
}

/// v0.9.65 field reports — two asks:
///
/// 1. the update's desktop shortcut must be DETECTED, DELETED and REBUILT
///    for the new version ("the shortcut the Install flow drops into the
///    Desktop folder is never deleted and rebuilt by the update — that
///    .desktop stops working after updating; it should find that one too,
///    remove it and build it again for the new version");
/// 2. the AppImage must carry the runtime libraries from the PROJECT
///    FOLDER ("the libraries added before are still missing on my
///    friend's machine … put them in the project folder this time, and
///    build.sh puts them into the .appimage from there") — plus the
///    glibc portability wall the same friend's `GLIBC_2.43` error exposed.
///    v0.9.67 SUPERSEDES the wall's conclusion: the preflight warning and
///    its container recipe are retired because glibc now rides along
///    through the bundled runtime loader (see the v0967 battery); this
///    battery's build.sh pins were rewritten to the surviving truth.
#[test]
fn v0965_the_shortcut_rebuild_and_the_project_libraries() {
    let updater_source = include_str!("../src/services/updater.rs");
    let desktop_entry_source = include_str!("../src/platform/desktop_entry.rs");
    let build_source = include_str!("../../../build.sh");
    let vendor_readme = include_str!("../../../vendor/appimage-libs/README.md");

    // ── Item 1: the discovery + delete + rebuild ──────────────────────
    // Every desktop launcher the Install flow can have left is discovered —
    // the XDG desktop folder AND ~/Desktop, matched by the product's name
    // OR by an Exec line that names the product (so even a DEAD shortcut,
    // its target already trashed, is found); a foreign .desktop never is.
    assert!(updater_source.contains("shortcuts: Vec<PathBuf>,"));
    assert!(updater_source.contains("shortcuts: discover_desktop_shortcuts(),"));
    assert!(
        updater_source
            .contains("fn discover_desktop_shortcuts_in(roots: &[PathBuf]) -> Vec<PathBuf> {")
    );
    assert!(updater_source.contains("fn shortcut_is_ours(path: &Path) -> bool {"));
    assert!(updater_source.contains("lower.contains(\"sakuranetscope\")"));
    // The delete-and-rebuild the report asked for, letter by letter:
    // removed, then written fresh (the entry contents for the new
    // destination), 0o755, and the best-effort trust bit.
    assert!(updater_source.contains("let _ = std::fs::remove_file(shortcut);"));
    // v0.9.67: the updater feeds the writer the full Exec command line
    // (the destination is an AppImage FILE — the bare path line).
    assert!(updater_source.contains(
        "desktop_entry::desktop_entry_contents(&destination.display().to_string(), icon)"
    ));
    assert!(updater_source.contains("desktop_entry::mark_desktop_trusted(shortcut);"));
    // The trust helper lives in the platform module and the INSTALL flow
    // stamps it on a fresh shortcut too (so it never needs a manual
    // "Allow launching" on the desktops that gate behind one).
    assert!(desktop_entry_source.contains("pub(crate) fn mark_desktop_trusted(path: &Path) {"));
    assert!(desktop_entry_source.contains(".arg(\"metadata::trusted\")"));
    let install_shortcut_block = desktop_entry_source
        .find("if std::fs::copy(&entry, &shortcut).is_ok() {")
        .expect("the install shortcut block");
    let install_block = &desktop_entry_source[install_shortcut_block
        ..desktop_entry_source
            .find("// 4. v0.9.22: the `sakura-netscope` terminal command")
            .expect("the PATH command section follows")];
    assert!(install_block.contains("mark_desktop_trusted(&shortcut);"));
    // The in-file battery holds the field report's own scenario: a stale,
    // RENAMED shortcut whose target is gone is found, deleted and rebuilt,
    // while the foreign launcher survives.
    assert!(
        updater_source.contains("fn a_stale_desktop_shortcut_is_discovered_deleted_and_rebuilt()")
    );

    // ── Item 2: the project-carried libraries + the glibc wall ─────────
    // build.sh merges vendor/appimage-libs/*.so* into the AppDir BEFORE
    // the build-host walk, and can harvest the bundled set back into the
    // folder with SAKURA_VENDOR_LIBS=1.
    assert!(build_source.contains("VENDOR_LIBS=\"$ROOT/vendor/appimage-libs\""));
    assert!(build_source.contains("cp -L \"$VLIB\" \"$APPDIR/usr/lib/\""));
    assert!(build_source.contains("vendored from the project:"));
    assert!(build_source.contains("SAKURA_VENDOR_LIBS"));
    assert!(build_source.contains("cp -L \"$BUNDLED\" \"$VENDOR_LIBS/\""));
    // v0.9.67 SUPERSEDES the glibc wall: the friend's GLIBC_2.43 error was
    // real (the HOST loader rejects a binary built on a newer glibc), and
    // the v0.9.65 answer — warn + "build inside ubuntu:22.04" — is retired
    // in favour of carrying the build host's loader and glibc. The retired
    // claims must be GONE (a stale docker recipe would send the user to a
    // container for a problem the AppImage no longer has); the full new
    // contract lives in the v0967 battery.
    assert!(build_source.contains("the bundled runtime loader — glibc RIDES ALONG"));
    assert!(!build_source.contains("host_glibc_too_new()"));
    assert!(!build_source.contains("PORTABLE_GLIBC_BASELINE"));
    assert!(!build_source.contains("docker run"));
    // The vendor folder itself ships with its contract written down.
    assert!(vendor_readme.contains("SAKURA_VENDOR_LIBS=1"));
    assert!(vendor_readme.contains("glibc"));
    assert!(vendor_readme.contains("ldd"));
}

/// v0.9.66 field reports — three small asks, one hidden bug:
///
/// 1. the Ocean animation "was supposed to have seaweed and it doesn't" —
///    the strand was there all along, but its keyframes were SHADOWED:
///    the seaweed's `@keyframes petal-sway` (v0.9.64) shared its name
///    with the old blossom sway near the bottom of the stylesheet, and
///    the LAST definition of a name wins — so the blade never received
///    its bottom-anchored fold `translate(-50%, -100%)` and rendered
///    hanging BELOW its seabed anchor, fully outside the clip: invisible
///    since the day it shipped. The fix: the seaweed keyframes are
///    RENAMED `petal-sway-root` (an @keyframes name must be unique);
/// 2. the fish turn rate: "reduce the percentage of the fish that turn
///    180 degrees — every 100 fish, 1 should turn" — the explorer draw
///    falls 0.35 → 0.01, one in every hundred fish;
/// 3. the Traffic Watch "Make prefix" button must sit ACROSS from the
///    "Prefixes" title ("put it across from the prefixes text — right
///    now it sits on its right side") — the bare button hugged the
///    title in the flex row through v0.9.65; the .island-heading-actions
///    wrapper now parks it at the opposite end of the heading row,
///    mirrored in RTL like every other island's heading actions.
#[test]
fn v0966_the_visible_seaweed_the_rare_turn_and_the_facing_button() {
    let css_source = include_str!("../../../assets/main.css");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");

    // ── Item 1: the seaweed's keyframes own their name again ─────────
    // CSS comments are stripped first — the sheet documents the very
    // rules it ships, and a comment must never count as a definition.
    let mut bare = String::with_capacity(css_source.len());
    {
        let mut rest = css_source;
        while let Some(start) = rest.find("/*") {
            bare.push_str(&rest[..start]);
            let end = rest.find("*/").map(|end| end + 2).unwrap_or(rest.len());
            rest = &rest[end..];
        }
        bare.push_str(rest);
    }
    // v0.9.68 carries the rename forward into the perennial garden: the
    // strand's animation is the looping `petal-sway-perennial` pair with
    // the one-shot `seaweed-wake`, and the retired `petal-sway-root`
    // flight keyframes are GONE (the transient strand left the spawn
    // stream). The uniqueness lesson stays pinned below.
    assert!(bare.contains("animation: seaweed-wake var(--waked) ease-out both,"));
    assert!(bare.contains(
        "petal-sway-perennial var(--swayd) ease-in-out var(--swaydelay) infinite alternate;"
    ));
    assert!(bare.contains("@keyframes petal-sway-perennial {"));
    assert!(bare.contains("@keyframes seaweed-wake {"));
    assert!(!bare.contains("petal-sway-root"));
    // The fold that hangs the blade ABOVE its seabed anchor is on the
    // strand's own legs.
    assert!(bare.contains("translate(-50%, -100%) rotate(var(--swaymin));"));
    // The old blossom sway keeps the shadowed name — exactly ONE
    // definition of it remains, and it is the empty-flower's own.
    let sway_defs = bare.matches("@keyframes petal-sway {").count();
    assert_eq!(
        sway_defs, 1,
        "the old petal-sway must be defined exactly once"
    );
    let sway_root_defs = bare.matches("@keyframes petal-sway-perennial {").count();
    assert_eq!(
        sway_root_defs, 1,
        "the seaweed keyframes must be defined exactly once"
    );
    // No keyframes name is duplicated anywhere in the sheet — the class
    // of bug that hid the seaweed cannot recur silently.
    {
        let mut names: Vec<&str> = Vec::new();
        let mut rest = bare.as_str();
        while let Some(start) = rest.find("@keyframes ") {
            let after = &rest[start + "@keyframes ".len()..];
            let name = after.split([' ', '{']).next().unwrap_or("");
            names.push(name);
            rest = after;
        }
        let total = names.len();
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(
            total,
            unique.len(),
            "a duplicated @keyframes name shadows the earlier rules: {names:?}"
        );
    }
    // The docs name the perennial sway wherever the seaweed is
    // described (v0.9.68: the strand's keyframes are the looping
    // petal-sway-perennial pair).
    assert!(shell_source.contains("petal-sway-perennial"));
    assert!(petals_source.contains("petal-sway-perennial"));

    // ── Item 2: one explorer in every hundred fish ────────────────────
    assert!(petals_source.contains("if rng.chance(0.01) {"));
    assert!(!petals_source.contains("if rng.chance(0.35) {"));
    assert!(petals_source.contains("fn explorers_turn_one_in_every_hundred_fish()"));
    // The turn itself is untouched — the full half-turn still rides the
    // explorer's baked rotation.
    assert!(petals_source.contains("let rotation_total = rng.sign() * 180.0;"));

    // ── Item 3: the Make-prefix button faces the title ────────────────
    // The prefixes island's heading extra is the standard far-end
    // cluster — the wrapper whose margin-inline-start: auto parks the
    // button across from the title (mirrored in RTL).
    let prefix_island = pages_source
        .find("Island { title: t.prefix_island.to_string(),")
        .expect("the prefixes island is present");
    let make_button = pages_source[prefix_island..]
        .find("label: t.make_prefix.to_string(),")
        .expect("the Make prefix button is present");
    let heading_block =
        &pages_source[prefix_island..(prefix_island + make_button + 400).min(pages_source.len())];
    assert!(
        heading_block.contains("div { class: \"island-heading-actions\","),
        "the Make prefix button must ride the far-end heading cluster"
    );
    // The bare-button arrangement is gone: no ActionButton directly in
    // the heading_extra of the prefixes island.
    assert!(!heading_block.contains("heading_extra: rsx! {\n                    ActionButton"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.67 field report — "این هنوز مشکل داره. چیکارش کنم؟ من روی ارچ
/// لینوکسم دوستم روی mint. جدای از اون باید جوری باشه که appimage خودکار
/// کار کنه روی همچیز" (the friend's Mint still dies: `GLIBC_2.43 not
/// found`, `libxdo.so.4 / libssl.so.4 / libcrypto.so.4 => not found`).
///
/// Diagnosis: the leaf libraries were bundled all along, but a BINARY
/// BUILT ON ARCH records the build glibc's symbol versions and the HOST's
/// loader on Mint rejects it — no `LD_LIBRARY_PATH` can fix a loader that
/// refuses the file, and the v0.9.65 answer (warn + build in an
/// ubuntu:22.04 container) put the burden on the user. The fix: the
/// AppImage carries the BUILD MACHINE's dynamic loader and its matched
/// glibc (`usr/lib/rtld/`) and AppRun execs the payload THROUGH that
/// loader, so the host's ld.so and libc are never consulted — the
/// AppImage "just works" on any x86_64 host old or new.
///
/// This battery pins the whole route:
/// 1. build.sh harvests the loader + glibc family into `usr/lib/rtld`,
///    AppRun execs through it with `--library-path`, and a build-time
///    self-check resolves every binary through the bundled loader;
/// 2. the loader handshake (`SAKURA_RTLD` / `SAKURA_RTLD_LIBRARY_PATH` /
///    `SAKURA_RTLD_TARGET` — the third because `/proc/self/exe` names the
///    LOADER under this exec style) and `product_exe()` replacing every
///    `current_exe()` site that locates a sibling or an install target;
/// 3. every spawn of one of OUR binaries rides the loader — the launcher's
///    frontend exec, the interface-switch restart, the TUI bootstrap's GUI
///    handoff and the terminal adapter (SSH sessions, service actions,
///    desktop-entry TUI launches) — while host programs and the AppImage
///    FILE itself never do;
/// 4. the desktop entry and the `~/.local/bin` wrapper route an
///    extracted-AppDir launch through the loader line too, so a shortcut
///    built from `--appimage-extract` does not die on the host loader.
#[test]
fn v0967_the_bundled_runtime_loader_makes_the_appimage_host_blind() {
    let rtld_source = include_str!("../src/platform/rtld.rs");
    let platform_source = include_str!("../src/platform/mod.rs");
    let desktop_entry_source = include_str!("../src/platform/desktop_entry.rs");
    let handoff_source = include_str!("../src/services/handoff.rs");
    let ssh_source = include_str!("../src/services/ssh.rs");
    let launcher_source = include_str!("../../netscope-launcher/src/main.rs");
    let tui_bootstrap_source = include_str!("../../netscope-tui/src/bootstrap.rs");
    let icon_source = include_str!("../src/platform/icon.rs");
    let cleaner_source = include_str!("../src/services/cleaner.rs");
    let build_source = include_str!("../../../build.sh");

    // ── Item 1: build.sh carries the loader, glibc and a self-check ────
    // The harvest: the build host's interpreter + glibc family into
    // usr/lib/rtld, and the family the binaries NEED comes from this
    // machine's own resolver (loader and libc stay a matched pair).
    assert!(build_source.contains("RTLD_DIR=\"$APPDIR/usr/lib/rtld\""));
    assert!(build_source.contains("Requesting program interpreter:"));
    assert!(
        build_source.contains("RTLD_LIBPATTERNS=(\"libc.so.6\" \"libm.so.6\" \"libgcc_s.so.1\"")
    );
    // AppRun execs THROUGH the bundled loader with --library-path — never
    // LD_LIBRARY_PATH (an env path leaks into host children like ssh, gio
    // and terminals, poisoning them with our libc).
    assert!(build_source.contains("RTLD=\"\\$HERE/usr/lib/rtld/"));
    assert!(build_source.contains("exec \"\\$RTLD\" --library-path \"\\$SAKURA_RTLD_LIBRARY_PATH\" \"\\$SAKURA_RTLD_TARGET\" \"\\$@\""));
    // The AppRun heredoc is UNQUOTED (the loader basename embeds at BUILD
    // time), so every RUNTIME-side $ must be backslash-escaped. The first
    // v0.9.67 cut shipped the HERE line unescaped — the build machine's
    // CWD got baked into the AppRun as a literal path and the AppImage
    // died with "No such file or directory" on every host that did not
    // happen to own the build directory. The regression was caught by
    // extracting the REALLY-built AppImage and reading its AppRun (the
    // test harness's own heredoc was escaped, so it never saw the bug) —
    // hence both pins: the escaped form present, the broken one absent.
    assert!(build_source.contains("HERE=\"\\$(dirname \"\\$(readlink -f \"\\$0\")\")\""));
    assert!(!build_source.contains("HERE=\"$(dirname \"$(readlink -f \"\\$0\")\")\""));
    assert!(build_source.contains("--library-path — NOT\n# LD_LIBRARY_PATH"));
    // The build-time self-check: every binary resolved through the bundled
    // loader, FATAL for the bundled families, warning for system ones.
    // v0.9.70: the loader invocation moved into `self_check_list` (the
    // check grew a second failure shape — the loader ABORTS with
    // "cannot open shared object file" when a DIRECT dependency resolves
    // nowhere, a line the v0.9.67 "not found" grep never saw).
    assert!(build_source.contains("self_check_list() {"));
    assert!(build_source.contains("--library-path \"$SELF_CHECK_PATH\" --list \"$1\""));
    assert!(build_source.contains("*\"cannot open shared object file\"*"));
    assert!(build_source.contains("NOT self-contained through the bundled loader"));
    // The classic v0.9.46 fallback survives for loader-less dev trees.
    assert!(build_source.contains("Fallback (no bundled loader"));

    // ── Item 2: the handshake and product_exe ─────────────────────────
    assert!(rtld_source.contains("pub const RTLD_ENV: &str = \"SAKURA_RTLD\";"));
    assert!(
        rtld_source
            .contains("pub const RTLD_LIBRARY_PATH_ENV: &str = \"SAKURA_RTLD_LIBRARY_PATH\";")
    );
    assert!(rtld_source.contains("pub const RTLD_TARGET_ENV: &str = \"SAKURA_RTLD_TARGET\";"));
    assert!(rtld_source.contains("pub fn product_exe() -> PathBuf {"));
    assert!(rtld_source.contains("ld-linux-x86-64.so.2 /bin/readlink /proc/self/exe"));
    // Only OUR binaries ride the loader — the AppImage file and host
    // programs never do.
    assert!(rtld_source.contains("pub fn is_product_binary(path: &Path) -> bool {"));
    assert!(rtld_source.contains("pub fn wrapped(binary: &Path) -> Option<WrappedLaunch> {"));
    // Every current_exe site that locates a sibling or an install target
    // goes through product_exe — a loader-context process must never
    // mistake the LOADER for the product.
    assert!(handoff_source.contains("crate::platform::rtld::product_exe()"));
    assert!(ssh_source.contains("crate::platform::rtld::product_exe()"));
    assert!(desktop_entry_source.contains("super::rtld::product_exe()"));
    assert!(icon_source.contains("crate::platform::rtld::product_exe()"));
    assert!(cleaner_source.contains("crate::platform::rtld::product_exe()"));

    // ── Item 3: every spawn of OUR binaries rides the loader ──────────
    assert!(launcher_source.contains("sakura_netscope_core::platform::rtld::command(binary)"));
    assert!(handoff_source.contains("crate::platform::rtld::command(binary)"));
    assert!(
        tui_bootstrap_source.contains("sakura_netscope_core::platform::rtld::command(&binary)")
    );
    // The terminal adapter: [loader, --library-path, <path>, binary] rides
    // inside the terminal's command line, and the child's target env rides
    // the terminal's environment.
    assert!(platform_source.contains("let launch = rtld::wrapped(executable);"));
    assert!(platform_source.contains("prefix.extend(program_argv.clone());"));
    assert!(platform_source.contains("command.env(rtld::RTLD_TARGET_ENV, launch.target_env());"));

    // ── Item 4: desktop entry + PATH wrapper in an extracted AppDir ───
    assert!(desktop_entry_source.contains("fn vehicle_command_line(vehicle: &Path) -> String {"));
    assert!(
        desktop_entry_source.contains("fn vehicle_shell_exec_line(vehicle: &Path) -> String {")
    );
    assert!(desktop_entry_source.contains("fn launch_exec_line() -> Option<String> {"));
    // The signature change: desktop_entry_contents takes the FULL command
    // line now, and the updater feeds it the new AppImage path.
    assert!(
        desktop_entry_source
            .contains("pub fn desktop_entry_contents(exec: &str, icon: Option<&Path>) -> String {")
    );
    // The in-file batteries pin the live behaviour (argv shape, wrapper
    // quoting, AppImage-file exclusion, no-context fallback).
    assert!(
        desktop_entry_source.contains("fn loader_context_launch_lines_ride_the_bundled_rtld()")
    );
    assert!(rtld_source.contains("fn the_bundled_loader_matrix()"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.68 field report — "خیلی خب اولین تغیر درست کردن اون علف های دریاییه…
/// برای پنل side bar باید کلا دوتا از این علف ها وجود داشته باشه برای پنل
/// محتوا هم ۳ تا؛ وقتی هم اسپاون شدن نباید دیگه ناپدید بشن؛ باید با تغیر
/// اندازه ی پنجره هم جاشون عوض نشه… تعداد ماهی‌ها هم ۲ تا بیشتر کن؛ از روی
/// تمی که هست رنگ های مختلف بگیرن هر ماهی رنگ خودشو داشته باشه ولی ۴۰ درصد
/// ماهی ها رنگ دیفالت تم رو داشته باشن… برای علف ها ۷۰ درصدشون رنگ عادی تم
/// رو داشته باشن؛ الان فقط رنگشون سبزه که اشتباهه… توی build.sh چندتا مود
/// برای کامپایل بزاری (همه‌چیز توی appimage / کامپایل روی کامپیوتر خودت)…
/// اگه سیستم هم [لایبری] نداشت سویچ میکنه مستقیم روی tui و یدونه صفحه ی
/// جدید باز میکنه به اسم library errors" — three asks: the seaweed
/// becomes a fixed, persistent, resize-immune garden; the fish gain two
/// heads and theme-derived colour variety with the report's own splits;
/// and the build gains BUNDLE/NATIVE modes plus the runtime
/// bundled→system→TUI library fallback with its Library errors recovery
/// page and the TUI-usable setup.
#[test]
fn v0968_the_perennial_garden_the_theme_school_and_the_library_fallback() {
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let css_source = include_str!("../../../assets/main.css");
    let build_source = include_str!("../../../build.sh");
    let libprobe_source = include_str!("../src/services/libprobe.rs");
    let launcher_source = include_str!("../../netscope-launcher/src/main.rs");
    let cli_source = include_str!("../src/cli.rs");
    let liberrors_source = include_str!("../../netscope-tui/src/liberrors.rs");
    let tui_main_source = include_str!("../../netscope-tui/src/main.rs");
    let tui_app_source = include_str!("../../netscope-tui/src/app.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── Item 1: the PERENNIAL GARDEN ────────────────────────────────────
    // Exactly 2 strands on the Sidebar island, 3 on the content panel —
    // planted ONCE, never re-rolled, never expired.
    assert!(petals_source.contains("pub struct SeaweedStrand {"));
    assert!(petals_source.contains("pub garden: Vec<SeaweedStrand>,"));
    assert!(petals_source.contains("pub fn garden_count(surface: PetalSurface) -> usize {"));
    assert!(petals_source.contains("PetalSurface::Sidebar => 2,"));
    // v0.9.80: the content panel grew 3 → 8 (the report: «به جای ۳ تا
    // علف ۸ تا علف باید داشته باشه»).
    assert!(petals_source.contains("PetalSurface::Content => 8,"));
    assert!(petals_source.contains("pub fn set_surface(&mut self, surface: PetalSurface) {"));
    // The strand's identity: a FIXED root x and a height — no trajectory,
    // no expiry, no spawn-stream membership.
    assert!(petals_source.contains("pub root_x: f32,"));
    assert!(petals_source.contains("pub height: f32,"));
    assert!(!petals_source.contains("fn spawn_seaweed("));
    assert!(!petals_source.contains("allow_seaweed"));
    assert!(!petals_source.contains("pub seaweed: bool,"));
    // The plant path stratifies the roots so the fixed count never reads
    // as a crowd; the css bakes the anchor, the sway window and the phase.
    assert!(petals_source.contains("fn plant_seaweed("));
    assert!(petals_source.contains("fn seaweed_css("));
    assert!(petals_source.contains("--rootx:{:.1}px;"));
    assert!(petals_source.contains("--swaydelay:-{:.3}s;"));
    assert!(petals_source.contains("--waked:{}s;"));
    // The garden's own clock freezes with the surface, so a re-emit after
    // the off-screen clear resumes each sway at its exact phase; the wake
    // happens exactly once.
    assert!(petals_source.contains("garden_clock: Duration,"));
    assert!(petals_source.contains("const WAKE_SECS: Duration"));
    assert!(petals_source.contains("garden_woken: bool,"));
    // The garden rides the SAME span cache and the same rebake.
    assert!(petals_source.contains("pub perennial: bool,"));
    assert!(petals_source.contains("spans.extend(self.garden.iter().map(|strand| {"));
    // The shell: the surface feeds the emitter; the garden keeps the
    // render heartbeat and the resume re-emission alive on its own.
    assert!(shell_source.contains("state.set_surface(control.surface);"));
    assert!(shell_source.contains(
        "if !state.petals.is_empty()\n                    || !state.garden.is_empty()\n                    || state.snowbank.is_some()\n                {\n                    desktop.window.request_redraw();\n                }"
    ));
    assert!(shell_source.contains(
        "let resume_emit = !rendered_any\n                    && (!state.petals.is_empty()\n                        || !state.garden.is_empty()\n                        || state.snowbank.is_some());"
    ));
    // The render: garden strands ride the bottom-anchored anchor class,
    // never the petal-fall waypoint flight.
    assert!(
        shell_source.contains(
            "\"seaweed-perennial\"\n                    } else if span.snowbank {\n                        // v0.9.100: the snowstorm's own settled ground —\n                        // a bottom-anchored bank, never the waypoint\n                        // flight.\n                        \"snowbank\"\n                    } else if span.lightning {"
        )
    );
    // The CSS: the anchor parks the blade at its own x ON the seabed (top:
    // 100% recomputes with every height change), the sway loops forever
    // through the alternate keyframes, and the blade's colour is the
    // THEME's own fill — the hardcoded kelp greens are GONE.
    assert!(css_source.contains(".seaweed-perennial {"));
    assert!(css_source.contains("left: var(--rootx);"));
    assert!(css_source.contains("top: 100%;"));
    assert!(css_source.contains("@keyframes petal-sway-perennial {"));
    assert!(css_source.contains("@keyframes seaweed-wake {"));
    assert!(css_source.contains(
        "petal-sway-perennial var(--swayd) ease-in-out var(--swaydelay) infinite alternate;"
    ));
    assert!(css_source.contains("seaweed-wake var(--waked) ease-out both,"));
    assert!(!css_source.contains("#21c47f"));
    assert!(!css_source.contains("#0c5a38"));
    assert!(!css_source.contains("#2ed98c"));
    assert!(!css_source.contains("#1fae6e"));
    // The in-file batteries hold the model's own contract.
    assert!(
        petals_source
            .contains("fn the_perennial_garden_plants_the_exact_count_and_never_lets_go()")
    );

    // ── Item 2: the fish school and the theme palette ──────────────────
    // The fish draw grew 0.12 → 0.20 (the report's "+2 fish").
    assert!(petals_source.contains("if rng.chance(0.20) {"));
    assert!(!petals_source.contains("if rng.chance(0.12) {"));
    // The palette widened to TEN theme-derived entries — the default first,
    // the historical mixes, and hue-shifted derivatives of the theme's own
    // tokens (light and dark appearances both keep working).
    assert!(petals_source.contains("pub const COLOURS: usize = 10;"));
    assert!(
        petals_source.contains("fn hue_shift(rgb: (u8, u8, u8), degrees: f32) -> (u8, u8, u8) {")
    );
    assert!(petals_source.contains("hue_shift(p, 28.0),"));
    assert!(petals_source.contains("hue_shift(p, -28.0),"));
    assert!(petals_source.contains("hue_shift(s, 36.0),"));
    // The colour splits: 40% of the fish keep the theme default, 60% the
    // varied entries; 70% of the strands keep it.
    assert!(petals_source.contains("fn fish_colour(rng: &mut PetalRng) -> u8 {"));
    assert!(petals_source.contains("if rng.chance(0.40) {"));
    assert!(petals_source.contains("fn seaweed_colour(rng: &mut PetalRng) -> u8 {"));
    assert!(petals_source.contains("if rng.chance(0.70) {"));
    assert!(petals_source.contains("colour: fish_colour(rng),"));
    assert!(petals_source.contains("fn fish_and_seaweed_roll_the_theme_colour_splits()"));
    assert!(petals_source.contains("fn the_palette_derives_ten_theme_variations()"));

    // ── Item 3a: the build modes ───────────────────────────────────────
    // --bundle (the default) keeps the v0.9.67 everything-rides-along
    // route; --native compiles for THIS machine only.
    assert!(build_source.contains("BUILD_MODE=\"bundle\""));
    assert!(build_source.contains("    --bundle)   BUILD_MODE=\"bundle\"; shift ;;"));
    assert!(build_source.contains("    --native)   BUILD_MODE=\"native\"; shift ;;"));
    // Native: nothing bundles — the leaf walk, the vendor merge, the loader
    // harvest and the self-check all sit behind the BUNDLING gate.
    assert!(build_source.contains("BUNDLING=\"yes\""));
    assert!(
        build_source.contains("if [[ \"$BUNDLING\" == \"yes\" && -d \"$VENDOR_LIBS\" ]]; then")
    );
    assert!(
        build_source.contains("if [[ \"$BUNDLING\" == \"yes\" && -n \"${APPINTERP_BASENAME:-}\"")
    );
    assert!(build_source.contains(
        "if [[ \"${SAKURA_VENDOR_LIBS:-0}\" == \"1\" && \"$BUNDLING\" == \"yes\" ]]; then"
    ));
    // The native AppRun is the plain classic exec — quoted heredoc, no
    // loader, no library path — and the artifact carries the -native
    // suffix so it can never masquerade as the portable one.
    assert!(build_source.contains("cat > \"$APPDIR/AppRun\" <<'APPRUN_NATIVE'"));
    assert!(build_source.contains("exec \"$HERE/usr/bin/sakura-netscope\" \"$@\"\nAPPRUN_NATIVE"));
    assert!(build_source.contains("MODE_SUFFIX=\"-native\""));
    // The help documents both philosophies.
    assert!(build_source.contains("v0.9.68 BUILD MODES"));

    // ── Item 3b: the library fallback chain ────────────────────────────
    // The PROBE asks the loader that would really start the GUI binary
    // (the bundled one under the AppImage, the binary's own PT_INTERP
    // otherwise) through --list; a miss on both sides names the missing
    // libraries; a probe that cannot run declines (None) instead of
    // guessing.
    assert!(
        libprobe_source
            .contains("pub fn missing_libraries(binary: &Path) -> Option<Vec<MissingLibrary>> {")
    );
    assert!(libprobe_source.contains("pub struct MissingLibrary {"));
    assert!(libprobe_source.contains("command.arg(\"--list\").arg(binary);"));
    assert!(libprobe_source.contains("fn elf_interpreter(binary: &Path) -> Option<PathBuf> {"));
    assert!(libprobe_source.contains("rtld::bundled_loader()"));
    assert!(libprobe_source.contains("pub fn label(&self) -> String {"));
    // The LAUNCHER probes the GUI before starting it and hands the exact
    // sonames to the TUI's Library errors screen (a controlling TTY execs
    // it here; a graphical session opens a terminal for it).
    assert!(launcher_source.contains("launch_tui_library_errors"));
    assert!(
        launcher_source
            .contains("sakura_netscope_core::services::libprobe::missing_libraries(&gui_binary)")
    );
    assert!(launcher_source.contains("std::ffi::OsString::from(\"--lib-errors\")"));
    // The CLI passthrough carries the flag to the TUI binary.
    assert!(cli_source.contains("\"--lib-errors\" => {"));
    // The TUI screen: the report's own two options — open the SETUP in
    // the terminal interface, or keep the terminal interface from now on.
    assert!(liberrors_source.contains("pub enum LibErrorsOutcome {"));
    assert!(liberrors_source.contains("    Setup,"));
    assert!(liberrors_source.contains("    RunTui,"));
    assert!(liberrors_source.contains("pub fn run_library_errors("));
    assert!(liberrors_source.contains(
        "pub fn parse_lib_errors_flag(tui_passthrough: &[String]) -> Option<Vec<String>> {"
    ));
    assert!(liberrors_source.contains("settings.default_interface = \"tui\".to_string();"));
    // The wiring: main.rs parses the flag into RunOptions; run() chains
    // the Library errors screen (whose Setup option opens the SAME
    // requirements bootstrap the launcher's --requirements rides).
    assert!(tui_main_source.contains("parse_lib_errors_flag"));
    assert!(tui_app_source.contains("pub lib_errors: Option<Vec<String>>,"));
    assert!(tui_app_source.contains("crate::liberrors::run_library_errors("));
    assert!(tui_app_source.contains("crate::liberrors::LibErrorsOutcome::Setup => {"));
    assert!(tui_app_source.contains("crate::liberrors::LibErrorsOutcome::RunTui => {}"));
    // The strings exist in BOTH languages (the screen speaks the UI
    // language, like every other TUI screen).
    assert!(i18n_source.contains("tui_liberrors_title: \"Library errors\","));
    assert!(i18n_source.contains("tui_liberrors_title: \"خطاهای کتابخانه\","));
    assert!(i18n_source.contains("pub tui_liberrors_title: &'static str,"));
    assert!(
        i18n_source
            .contains("tui_liberrors_option_setup: \"Open setup in the terminal interface\",")
    );
    assert!(
        i18n_source
            .contains("tui_liberrors_option_run_tui: \"Use the terminal interface from now on\",")
    );
    // The in-file batteries hold the parsers and the settings write.
    assert!(liberrors_source.contains("fn the_lib_errors_flag_parses_the_launchers_handoff()"));
    assert!(libprobe_source.contains("fn the_miss_parsers_read_both_loader_dialects()"));
    assert!(libprobe_source.contains("fn the_elf_interpreter_reader_names_the_host_loader()"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.70 field report — «الان اپدیت local داریم که عالی کار میکنه ولی بهتره
/// کاری کنیم که دکمه ی install توی about اینطوری کار کنه… دکمه ی install
/// میتونه بین سه حالت update و install و installed عوض میشه… وقتی نصب کرد
/// میشه installed… یدونه منو باز میشه جدید که توش انیمیشن loading نشون میده
/// از گل ساکورا که میچرخه توی یه دایره و میگه looking for an update بعد میاد
/// گیتهاب منو نگاه میکنه بخش release رو… اگه بود میگه an update avalible
/// بعد اگه اونجا روی نوشته که نوشت کلیک شد اپدیت رو دانلود میکنه و نصب
/// میکنه… حالت update… یا حالت installed یدونه اپدیت پیدا کرده ولی کاربر
/// نخواسته اپدیت کنه اومده بیرون، یا برنامه جدید اجرا شده و نسخه اش با
/// نسخه ی قبلی فرق داره ولی کاربر توی اون پاپ اپ اپدیت گذینه update رو
/// نزده… زیر اینام مینوسه پچ لیست رو که چیا تغیر کرده و چیا اضافه شده» —
/// the update center: the three-face About button, the GitHub check with the
/// spinning blossom, the one-click download+install, the deferred update's
/// way back in, and the release's own patch list.
#[test]
fn v0970_the_update_center_the_three_face_button_and_the_github_check() {
    let release_check_source = include_str!("../src/services/release_check.rs");
    let updater_source = include_str!("../src/services/updater.rs");
    let services_source = include_str!("../src/services/mod.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── The remote half: release_check.rs ────────────────────────────────
    // The family's ONE shared repository, by name — the report's own
    // URL, asked through the release-LIST endpoint (v1.1.0, §23.12:
    // `releases/latest` answers for the whole shared repository and may
    // name a sibling product's release).
    assert!(release_check_source.contains(
        "\"https://api.github.com/repos/cherryCTL/SakuraSmollApps/releases?per_page=100\""
    ));
    // A real User-Agent (GitHub's API refuses anonymous clients), and the
    // 404 → NoReleases honesty (the repository starts EMPTY).
    assert!(release_check_source.contains("const USER_AGENT: &str = concat!(\"SakuraNetScope/\""));
    assert!(release_check_source.contains("reqwest::StatusCode::NOT_FOUND"));
    assert!(release_check_source.contains("return Ok(ReleaseCheckOutcome::NoReleases);"));
    assert!(release_check_source.contains("pub async fn check_latest_release()"));
    assert!(release_check_source.contains("pub async fn download_release_asset("));
    // The progress callback rides BY VALUE (a Dioxus Signal is neither Send
    // nor Sync) and the byte count is verified against the declared size.
    assert!(release_check_source.contains("mut on_progress: impl FnMut(u64, Option<u64>),"));
    assert!(release_check_source.contains("if received != expected"));
    // The arch-matching asset of OURS first, any of ours as the fallback
    // (v1.1.0: the AppID filter — the family repository is shared).
    assert!(release_check_source.contains("lower.contains(\"x86_64\")"));
    assert!(release_check_source.contains(".or(any_of_ours)"));
    assert!(release_check_source.contains("if !lower.contains(crate::APP_ID) {"));
    // The pure parsers are in-file tested (tags, note cleaning, fixtures).
    assert!(release_check_source.contains("fn tags_parse_with_and_without_the_v_prefix()"));
    assert!(release_check_source.contains("fn note_lines_strip_markdown_noise_and_stay_bounded()"));
    assert!(release_check_source.contains("fn a_newer_release_with_an_arch_asset_is_available()"));
    assert!(release_check_source.contains("fn a_repository_without_releases_says_so_honestly()"));

    // ── The updater's remote additions ──────────────────────────────────
    assert!(updater_source.contains("pub fn is_installed()"));
    assert!(updater_source.contains("pub fn remote_update_plan(target_version: &str)"));
    assert!(
        updater_source.contains("pub fn perform_update_from(source: &Path, plan: &UpdatePlan)")
    );
    // The remote walk keeps the very file the startup walk drops.
    assert!(
        updater_source.contains("fn collect_installed_copies_internal(exclude: Option<&Path>)")
    );
    assert!(updater_source.contains("collect_installed_copies_internal(None)"));
    // The fresh-install fallback when nothing on disk is older.
    assert!(
        updater_source
            .contains("fn default_remote_plan(target_version: &str, install_dir: PathBuf)")
    );
    assert!(services_source.contains("release_check::{RemoteRelease, ReleaseCheckOutcome,"));
    assert!(services_source.contains("is_installed, perform_update,"));
    assert!(services_source.contains("perform_update_from, remote_update_plan,"));

    // ── The three-face About button (pages.rs) ──────────────────────────
    assert!(pages_source.contains("pub enum AboutAction {"));
    assert!(pages_source.contains("about_action: AboutAction,"));
    // The three faces and their three clicks.
    assert!(pages_source.contains("AboutAction::Install => rsx!"));
    assert!(pages_source.contains("install_open.set(true)"));
    assert!(pages_source.contains("AboutAction::Installed => rsx!"));
    assert!(pages_source.contains("on_check_update.call(())"));
    assert!(pages_source.contains("AboutAction::Update => rsx!"));
    assert!(pages_source.contains("on_open_update.call(())"));
    assert!(pages_source.contains("class: \"action-button pending-update\""));

    // ── The shell's wiring (app/mod.rs) ─────────────────────────────────
    // The signals: installed, deferred release, subject.
    assert!(app_source.contains("let installed_present = use_signal(|| false);"));
    assert!(app_source.contains("use_signal(|| None::<RemoteRelease>);"));
    assert!(app_source.contains("use_signal(|| None::<UpdateSubject>);"));
    // The startup hook asks BOTH questions but never GitHub's — the check
    // is the Installed button's own click, exactly as the report flows.
    assert!(app_source.contains("spawn_blocking(services::updater::is_installed)"));
    assert!(
        app_source.contains("let outcome = services::release_check::check_latest_release().await;")
    );
    // The cancelled spinner never pops anything open afterwards.
    assert!(app_source.contains("if *dialog.read() != UpdateDialogPhase::Checking {"));
    // A successful install re-reads the disk so the button flips to
    // Installed honestly.
    assert!(app_source.contains("installed_flag.set(installed_now);"));
    // The Update face re-opens whichever subject waits.
    assert!(app_source.contains("update_subject.set(Some(UpdateSubject::Local(plan)));"));
    assert!(app_source.contains("update_subject.set(Some(UpdateSubject::Remote(release, plan)));"));
    // The remote accept downloads (byte progress) then installs through
    // the SAME updater contract, with the downloaded file as the source.
    assert!(app_source.contains("services::release_check::download_release_asset("));
    assert!(app_source.contains("UpdateDialogPhase::Downloading { received, total }"));
    assert!(app_source.contains("UpdateDialogPhase::Installing"));
    assert!(app_source.contains("services::updater::perform_update_from(&path, &install_plan)"));
    assert!(app_source.contains("let _ = std::fs::remove_file(&path);"));
    // Dismiss keeps the DECLINED subject (the Update face stays) but
    // clears the spent one after a finished run.
    assert!(
        app_source.contains("if matches!(*update_dialog.read(), UpdateDialogPhase::Done(_)) {")
    );
    // The three-face derivation.
    assert!(app_source.contains(
        "let about_action = if current_update_plan.is_some() || current_remote_release {"
    ));
    assert!(app_source.contains("AboutAction::Update"));
    assert!(app_source.contains("AboutAction::Installed"));
    assert!(app_source.contains("AboutAction::Install"));

    // ── The center's own dialog (components.rs) ─────────────────────────
    assert!(components_source.contains("Checking,"));
    assert!(components_source.contains("Available,"));
    assert!(components_source.contains("Downloading { received: u64, total: Option<u64> },"));
    assert!(components_source.contains("Installing,"));
    assert!(components_source.contains("pub enum UpdateSubject {"));
    assert!(components_source.contains("subject: Option<UpdateSubject>,"));
    // The spinning sakura blossom inside its circle.
    assert!(components_source.contains("class: \"update-check-spinner\""));
    assert!(components_source.contains("span { class: \"update-check-blossom\", \"\u{273f}\" }"));
    // The clickable headline IS the accept.
    assert!(components_source.contains("class: \"update-available-headline\","));
    assert!(components_source.contains("onclick: move |_| on_accept.call(()),"));
    // The remote offer's patch list rides the release's own body —
    // v0.9.77: filtered by the interface's language when the body is
    // bilingual (fa:/en: markers), passed through untouched when it is not.
    assert!(components_source.contains(
        "crate::services::release_notes::lines_for_language(\n                        &release.notes,"
    ));
    // Downloading/Installing have no way out mid-flight.
    assert!(components_source.contains("// Downloading/Installing: no way out mid-flight."));

    // ── The paint (main.css) ────────────────────────────────────────────
    assert!(css_source.contains(".update-check-spinner {"));
    assert!(css_source.contains(".update-check-blossom {"));
    assert!(css_source.contains("animation: spin 1.3s linear infinite;"));
    assert!(css_source.contains(".update-progress {"));
    assert!(css_source.contains(".update-progress-fill {"));
    assert!(css_source.contains(".update-available-headline {"));
    assert!(css_source.contains(".action-button.pending-update {"));

    // ── The copy, both languages ────────────────────────────────────────
    assert!(i18n_source.contains("pub about_button_installed: &'static str,"));
    assert!(i18n_source.contains("about_button_installed: \"Installed\","));
    assert!(i18n_source.contains("about_button_installed: \"نصب‌شده\","));
    assert!(i18n_source.contains("update_available_headline: \"An update is available\","));
    assert!(i18n_source.contains("update_available_headline: \"یک به‌روزرسانی در دسترس است\","));
    assert!(i18n_source.contains("update_check_looking: \"Looking for an update…\","));
    assert!(i18n_source.contains("update_check_looking: \"در حال جستجوی به‌روزرسانی…\","));
    assert!(
        i18n_source.contains("pub fn update_available_version(&self, version: &str) -> String")
    );
    assert!(
        i18n_source
            .contains("pub fn update_remote_offer(&self, installed: &str, remote: &str) -> String")
    );
    assert!(i18n_source.contains("pub fn update_progress_note(&self, received_bytes: u64, total_bytes: Option<u64>) -> String"));
    // The battery for the copy itself.
    assert!(i18n_source.contains("fn update_center_copy_exists_in_both_languages()"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.71 field report — «اپدیت ظاهر صفحه ی نصب… یکم انگار ظاهرش خرابه و
/// قدیمی ظاهرش رو به روز کن بر اساس دیزاینی که داریم خودمون الان برای
/// اپ… گذینه choose installation folder که فایل پیکر سیستم رو باز کنه…
/// تیک که دیفالت روشنه و نسخه ی در حال اجرا رو بندازه توی trash…
/// دراپ دون بین ۱ روز ۳ روز ۵ روز ۷ روز یا هیچ وقت». Four asks, one
/// contract:
///
/// 1. **The redesign** — the install dialog is ONE shared component now
///    (`InstallDialog`), wearing the update center's own shape: a blossom
///    medallion header, three labelled sections and the ✓/✗ icon buttons.
///    Both the About page and the Setup shell render the same component,
///    so the two flows can never drift apart again.
/// 2. **The custom folder** — `InstallFolder::Custom(PathBuf)` rides the
///    install options; the file picker is rfd's portal dialog (the same
///    dependency the VPN folder picker rides); a custom copy is found
///    again by the Uninstall page and the remote update's walk (the ONE
///    discovery the updater owns).
/// 3. **The tidy-up** — `trash_source` (ON by default in the dialog) moves
///    the RUNNING original to the freedesktop trash after a FRESH copy,
///    never when the copy was skipped, never the destination; the outcome
///    reports it so the done note says it in words.
/// 4. **The schedule** — `update_check_interval_days` (0 = never, else
///    1/3/5/7, snapped in `validate()`) plus the `update_last_checked_unix`
///    stamp; the dropdown persists immediately, and a launch whose stamp is
///    older than the interval asks GitHub quietly — a found release pops
///    the same clickable headline, every other answer stays silent.
#[test]
fn v0971_the_install_dialogs_second_bloom_the_picker_the_tidy_up_and_the_schedule() {
    let desktop_entry_source = include_str!("../src/platform/desktop_entry.rs");
    let updater_source = include_str!("../src/services/updater.rs");
    let cleaner_source = include_str!("../src/services/cleaner.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── The install options and the custom folder (desktop_entry.rs) ────
    // The three-folder choice, the custom path kept verbatim.
    assert!(desktop_entry_source.contains("pub enum InstallFolder {"));
    assert!(desktop_entry_source.contains("Custom(PathBuf),"));
    assert!(desktop_entry_source.contains("impl From<HomeFolder> for InstallFolder"));
    // The options carry the destination (renamed from copy_to_home) and
    // the tidy-up switch.
    assert!(desktop_entry_source.contains("pub copy_destination: Option<InstallFolder>,"));
    assert!(desktop_entry_source.contains("pub trash_source: bool,"));
    assert!(!desktop_entry_source.contains("copy_to_home"));
    // The tidy-up itself: only after a FRESH copy, never the destination,
    // through the updater's own freedesktop trash move.
    assert!(desktop_entry_source.contains("fn trash_running_original("));
    assert!(desktop_entry_source.contains("crate::services::updater::trash_file,"));
    assert!(desktop_entry_source.contains("if copied {"));
    // The outcome reports the trashed original so the note can say it.
    assert!(desktop_entry_source.contains("trashed_original: Option<String>,"));
    // The in-file batteries: the verbatim custom path, the tidy-up rules.
    assert!(
        desktop_entry_source.contains("fn install_folder_custom_keeps_the_picked_path_verbatim()")
    );
    assert!(
        desktop_entry_source
            .contains("fn the_tidy_up_moves_the_running_original_only_after_a_copy()")
    );

    // ── The ONE discovery (updater + cleaner) ────────────────────────────
    assert!(updater_source.contains("pub fn discover_installed_copies()"));
    assert!(updater_source.contains("collect_installed_copies_internal(None)"));
    assert!(cleaner_source.contains("crate::services::updater::discover_installed_copies()"));

    // ── The schedule (settings.rs) ───────────────────────────────────────
    assert!(settings_source.contains("pub update_check_interval_days: u64,"));
    assert!(settings_source.contains("pub update_last_checked_unix: i64,"));
    assert!(settings_source.contains("update_check_interval_days: 1,"));
    // The five rungs snap in validate(); the battery covers them.
    assert!(settings_source.contains("0 | 1 | 3 | 5 | 7 => self.update_check_interval_days,"));
    assert!(
        settings_source
            .contains("fn the_scheduled_update_check_defaults_to_daily_and_snaps_its_rungs()")
    );

    // ── The shared component (components.rs) ─────────────────────────────
    assert!(components_source.contains("pub fn InstallDialog("));
    assert!(components_source.contains("update_interval_days: u64,"));
    assert!(components_source.contains("on_set_update_interval: EventHandler<u64>,"));
    // The file picker rides the same rfd portal the VPN folders use.
    assert!(components_source.contains("rfd::AsyncFileDialog::new()"));
    assert!(components_source.contains(".pick_folder()"));
    assert!(components_source.contains("install_folder.set(InstallFolder::Custom(folder));"));
    // The tidy-up checkbox ships ON.
    assert!(components_source.contains("let mut trash_source = use_signal(|| true);"));
    // The dropdown's five rungs and the immediate persist.
    assert!(components_source.contains("[0u64, 1, 3, 5, 7]"));
    assert!(components_source.contains("t.update_interval_option(days)"));
    assert!(components_source.contains("on_set_update_interval.call(days);"));
    // The ✓/✗ actions are the update center's own buttons.
    assert!(components_source.contains("class: \"update-icon-button ok\","));
    // The medallion header.
    assert!(components_source.contains("class: \"install-medallion\","));
    assert!(components_source.contains("class: \"install-dialog-subtitle\","));
    // The choices are read AT CALL TIME, not the render snapshot.
    assert!(components_source.contains("let copy_now = *install_copy.read();"));

    // ── The About page renders the shared dialog (pages.rs) ─────────────
    assert!(pages_source.contains("InstallDialog {"));
    assert!(pages_source.contains("on_set_update_interval,"));
    assert!(pages_source.contains("update_interval_days,"));
    assert!(!pages_source.contains("copy_to_home"));
    assert!(!pages_source.contains("HomeFolder::Applications));"));

    // ── The shell's wiring (app/mod.rs) ──────────────────────────────────
    // Both flows render the same component (the About call lives in
    // pages.rs, the setup call here); both note the tidy-up.
    assert!(pages_source.matches("InstallDialog {").count() >= 1);
    assert!(app_source.matches("InstallDialog {").count() >= 1);
    assert!(app_source.contains("trashed_original.is_some()"));
    // The interval persists immediately, in both shells.
    assert!(app_source.contains("let on_set_update_interval = {"));
    assert!(app_source.contains("let on_set_update_interval_setup = {"));
    assert!(app_source.contains("next.update_check_interval_days = days;"));
    // The scheduled check at startup: the interval gate, the stamp, the
    // quiet popup for a found release only.
    assert!(
        app_source
            .contains("let interval_days = settings_signal.read().update_check_interval_days;")
    );
    assert!(app_source.contains("* 86_400;"));
    assert!(app_source.contains("next.update_last_checked_unix = now;"));
    assert!(app_source.contains("if *update_dialog.read() == UpdateDialogPhase::Hidden {"));

    // ── The paint (main.css) ────────────────────────────────────────────
    assert!(css_source.contains(".install-dialog-header {"));
    assert!(css_source.contains(".install-medallion {"));
    assert!(css_source.contains(".install-section-heading {"));
    assert!(css_source.contains(".install-option.sub.custom input + span {"));
    assert!(css_source.contains(".install-choose-folder {"));
    assert!(css_source.contains(".install-interval-row {"));
    assert!(css_source.contains(".install-interval-caption {"));
    assert!(css_source.contains(".install-option.tidy.dimmed {"));
    assert!(css_source.contains("[data-material=\"aero\"] .install-medallion {"));
    assert!(css_source.contains("[data-material=\"aqua\"] .install-medallion {"));

    // ── The copy, both languages ────────────────────────────────────────
    assert!(i18n_source.contains("pub install_choose_folder: &'static str,"));
    assert!(i18n_source.contains("install_choose_folder: \"Choose installation folder…\","));
    assert!(i18n_source.contains("install_choose_folder: \"انتخاب پوشهٔ نصب…\","));
    assert!(i18n_source.contains("pub install_option_trash_source: &'static str,"));
    assert!(i18n_source.contains("update_interval_never: \"Never\","));
    assert!(i18n_source.contains("update_interval_never: \"هیچ‌وقت\","));
    assert!(i18n_source.contains("update_interval_every_days: \"Every {days} days\","));
    assert!(i18n_source.contains("update_interval_every_days: \"هر {days} روز\","));
    assert!(i18n_source.contains("pub fn update_interval_option(&self, days: u64) -> String"));
    // The done note carries the tidy-up line; the battery covers both.
    assert!(
        i18n_source
            .contains("pub fn install_done_note(&self, path: &str, trashed: bool) -> String")
    );
    assert!(i18n_source.contains("fn install_dialog_second_bloom_copy_exists_in_both_languages()"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

#[test]
fn v0972_the_locked_npvs_passphrase_path_the_progress_island_and_the_launcher_copy() {
    let npvs_unlock_source = include_str!("../src/services/npvs_unlock.rs");
    let configs_source = include_str!("../src/services/configs.rs");
    let persistence_source = include_str!("../src/persistence/mod.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── The unlock port (npvs_unlock.rs) ─────────────────────────────────
    // The crypto is in-file: no new workspace dependency rides along.
    assert!(npvs_unlock_source.contains("fn poly1305(message: &[u8], key: &[u8; 32]) -> [u8; 16]"));
    assert!(
        npvs_unlock_source.contains(
            "fn chacha20_block(key: &[u8; 32], nonce: &[u8; 12], counter: u32) -> [u8; 64]"
        )
    );
    assert!(
        npvs_unlock_source
            .contains("fn pbkdf2_sha256_32(pass: &[u8], salt: &[u8], iterations: u32)")
    );
    assert!(npvs_unlock_source.contains("fn hkdf_sha256_32(ikm: &[u8], salt: &[u8], info: &[u8])"));
    assert!(npvs_unlock_source.contains("fn aead_open("));
    // The security boundary: only user-owned values, verbatim.
    assert!(npvs_unlock_source.contains("pub struct NpvPassphrase {"));
    assert!(npvs_unlock_source.contains("pub fn valid_secret(secret: &str) -> bool"));
    assert!(npvs_unlock_source.contains("pub const PASSPHRASE_LIST_MAX: usize = 128;"));
    assert!(npvs_unlock_source.contains("pub fn try_passphrases("));
    assert!(npvs_unlock_source.contains("unlock reports name the label, never the"));
    // The reference-generated fixtures (cross-checked, not self-checked).
    assert!(npvs_unlock_source.contains("pub(crate) mod test_vectors {"));
    assert!(npvs_unlock_source.contains("GEN1_HEX"));
    assert!(npvs_unlock_source.contains("GEN2_HEX"));
    assert!(npvs_unlock_source.contains("fn gen1_fixture_unlocks_with_the_right_passphrase()"));
    assert!(npvs_unlock_source.contains("fn gen2_fixture_unlocks_and_substitutes_fields()"));
    // The published vectors the primitives are pinned to.
    assert!(npvs_unlock_source.contains("a8061dc1305136c6c22b8baf0c0127a9"));
    assert!(
        npvs_unlock_source
            .contains("120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b")
    );

    // ── The scan integration (configs.rs) ────────────────────────────────
    assert!(configs_source.contains("pub passphrases: &'a [npvs_unlock::NpvPassphrase],"));
    assert!(configs_source.contains("pub fn convert_file_with_passphrases("));
    assert!(configs_source.contains("fn convert_locked_npvs("));
    assert!(configs_source.contains("pub author_info: Option<npvs_unlock::NpvsAuthorInfo>,"));
    assert!(configs_source.contains("pub unlocked_with: Option<String>,"));
    // The live trial progress + the promote-first walk order.
    assert!(configs_source.contains("pub passphrase_file: String,"));
    assert!(configs_source.contains("pub passphrase_attempts: usize,"));
    assert!(configs_source.contains("pub passphrase_total: usize,"));
    assert!(configs_source.contains("Promoted-first ordering:"));
    assert!(
        configs_source.contains("fn scan_unlocks_locked_files_with_the_list_and_promotes_first()")
    );
    assert!(configs_source.contains("fn locked_npvs_unlocks_with_the_reference_fixture()"));

    // ── The persistence (owner-only file) ────────────────────────────────
    assert!(persistence_source.contains("pub fn npv_passwords_file(&self) -> PathBuf"));
    assert!(persistence_source.contains("pub fn load_npv_passphrases(&self)"));
    assert!(persistence_source.contains(
        "pub fn save_npv_passphrases(&self, passphrases: &[NpvPassphrase]) -> Result<()>"
    ));
    assert!(persistence_source.contains("npv_passwords.json"));
    assert!(persistence_source.contains("fn npv_passphrases_round_trip_and_clamp()"));

    // ── The shell (app/mod.rs) ───────────────────────────────────────────
    // Cancel interrupts the in-flight request, not just between sources.
    assert!(app_source.contains("async fn wait_for_cancel(flag: &AtomicBool)"));
    assert!(app_source.contains("let result = tokio::select! {"));
    assert!(app_source.contains("let watcher = wait_for_cancel(&cancel_flag);"));
    // The fetch run's denominators and the persisted passphrase list.
    assert!(app_source.contains("let mut configs_sources_total = use_signal(|| 0usize);"));
    assert!(app_source.contains("total.set(sources.len());"));
    assert!(app_source.contains("let on_configs_passwords_change = {"));
    assert!(app_source.contains("paths.save_npv_passphrases(&next);"));
    assert!(app_source.contains("passphrases: &scan_passphrases,"));

    // ── The page (pages.rs) ──────────────────────────────────────────────
    // The toolbar order: NPV · Passwords · Copy all — the report's
    // "بین npv و copy all" placement.
    let toolbar = pages_source
        .split("div { class: \"island-heading-actions configs-toolbar\",")
        .nth(1)
        .expect("configs toolbar");
    let npv_at = toolbar
        .find("label: t.configs_scan_local.to_string()")
        .expect("NPV button");
    let passwords_at = toolbar
        .find("label: t.configs_passwords.to_string()")
        .expect("passwords button");
    let copy_all_at = toolbar
        .find("label: t.configs_copy_all.to_string()")
        .expect("copy all button");
    assert!(npv_at < passwords_at && passwords_at < copy_all_at);
    // The steady Ready face — the busy story moved to the progress island.
    assert!(pages_source.contains("span { class: \"configs-state\", \"{t.configs_ready}\" }"));
    // The progress island between output and file results, with the update
    // center's own spinning blossom.
    assert!(pages_source.contains("class: Some(\"configs-progress-island\".to_string())"));
    assert!(pages_source.contains("span { class: \"update-check-blossom\", \"✿\" }"));
    assert!(pages_source.contains("configs_fetch_progress("));
    assert!(pages_source.contains("configs_passphrase_progress("));
    assert!(pages_source.contains("class: Some(\"configs-files-island\".to_string())"));
    // The author-information control and dialog.
    assert!(pages_source.contains("class: \"configs-author-button\","));
    assert!(pages_source.contains("author_open.set(Some(info.clone()))"));
    assert!(pages_source.contains("t.configs_author_title.to_string()"));
    // The passphrase manager dialog.
    assert!(pages_source.contains("passwords_open.set(true)"));
    assert!(pages_source.contains("let add_draft = {"));
    assert!(pages_source.contains("NpvPassphrase::valid_secret(&secret)"));
    assert!(pages_source.contains("PASSPHRASE_LIST_MAX"));

    // ── The paint (main.css) ─────────────────────────────────────────────
    assert!(css_source.contains(".configs-progress-island"));
    assert!(css_source.contains(".configs-progress-rail"));
    assert!(css_source.contains(".configs-author-button"));
    assert!(css_source.contains(".configs-author-rows"));
    assert!(css_source.contains(".npv-passwords-list"));
    assert!(css_source.contains(".npv-password-row"));
    assert!(css_source.contains(".npv-password-add"));

    // ── The copy, both languages ─────────────────────────────────────────
    assert!(i18n_source.contains("configs_passwords: \"Passwords\","));
    assert!(i18n_source.contains("configs_passwords: \"پسوردها\","));
    assert!(i18n_source.contains("configs_author_button: \"Author info\","));
    assert!(i18n_source.contains("configs_author_button: \"اطلاعات نویسنده\","));
    assert!(i18n_source.contains("configs_progress_endpoints: \"Endpoints\","));
    assert!(i18n_source.contains("configs_progress_endpoints: \"اندپوینت‌ها\","));
    assert!(i18n_source.contains("pub fn configs_fetch_progress("));
    assert!(i18n_source.contains("pub fn configs_passphrase_progress("));
    // The launcher line the report asked for.
    assert!(i18n_source.contains("install_option_entry: \"Add to launcher\","));
    assert!(i18n_source.contains("install_option_entry: \"اضافه کردن به لانچر\","));

    // ── The TUI compile fix rides along ──────────────────────────────────
    // v0.9.93: the install note lives in the app's InstallDone handler and
    // the dedicated Install page now (the About sub-tab retired).
    let tui_app_v0972 = include_str!("../../netscope-tui/src/app.rs");
    assert!(tui_app_v0972.contains("install_done_note("));
    assert!(tui_app_v0972.contains("InstallOutcome::NothingSelected"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.74: the last-polish pass — (1) build.sh's tool shed moved to the
/// EARLY preflight so one networked run caches appimagetool no matter
/// where the build later stops ("یه بار کامپایل کردمش بعد نت خاموش کردم
/// دوباره کامپایل کردم و نوشت نتونسته دانلود کنه appimage tool رو"),
/// (2) the update popup's patch list is the REAL changelog bundled into
/// the binary instead of a static summary three releases stale ("الان سه
/// نسخه اس این اپدیت نمیشه"), (3) the update ✓ trashes the RUNNING copy
/// after the copy lands ("باید کپی کرد اون نسخه ای که الان اجرا میشه رو
/// پاک کنه"), and (4) the Current-mirrors island joins the dashboard's
/// scroll boxes ("اسکرول نداره و همچیو با هم نشون میده").
#[test]
fn v0974_the_tool_shed_the_real_changelog_the_trashed_source_and_the_mirrors_scroll() {
    let release_notes_source = include_str!("../src/services/release_notes.rs");
    let services_mod_source = include_str!("../src/services/mod.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let updater_source = include_str!("../src/services/updater.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let build_source = include_str!("../../../build.sh");

    // ── The bundled changelog (release_notes.rs) ──────────────────────────
    // The changelog rides INSIDE the binary and the parser cuts the range.
    assert!(release_notes_source.contains(
        "pub const BUNDLED_CHANGELOG: &str = include_str!(\"../../../../CHANGELOG.md\");"
    ));
    // v0.9.77: the cut is language-aware (the bilingual format's
    // per-bullet fa:/en: markers and fa | en titles).
    assert!(release_notes_source.contains("pub fn changelog_notes("));
    assert!(release_notes_source.contains("    language: crate::i18n::Language,"));
    assert!(release_notes_source.contains("const MAX_NOTES_LINES: usize = 24;"));
    assert!(
        release_notes_source
            .contains("fn sections_in_range(changelog: &str, from: &str, to: &str)")
    );
    // The range is from-exclusive / to-inclusive, numeric SemVer.
    assert!(
        release_notes_source
            .contains("crate::services::updater::is_older_than(from, &section.version)")
    );
    // The in-file battery covers range edges, caps and the real file.
    assert!(
        release_notes_source
            .contains("fn the_real_bundled_changelog_answers_the_current_version()")
    );
    assert!(
        release_notes_source
            .contains("fn sections_between_from_and_to_both_exclusive_and_inclusive()")
    );
    // The module is registered for the i18n layer.
    assert!(services_mod_source.contains("pub mod release_notes;"));

    // ── The real patch list (i18n + components.rs) ────────────────────────
    assert!(
        i18n_source
            .contains("pub fn update_notes_between(&self, old: &str, new: &str) -> Vec<String>")
    );
    assert!(i18n_source.contains("crate::services::release_notes::changelog_notes("));
    // The static hand-cut list survives only as the fallback.
    assert!(i18n_source.contains("v0.9.74: this hand-cut list is now the FALLBACK only"));
    // The local offer takes the live cut; the remote offer keeps the
    // GitHub release body (an old binary cannot know a new release's
    // notes). v0.9.77: the remote body renders through the language
    // filter — a bilingual release body answers each interface in its
    // own words, an unmarked body passes through untouched.
    assert!(
        components_source.contains("t.update_notes_between(&plan.old_version, &plan.new_version)")
    );
    assert!(components_source.contains("crate::services::release_notes::lines_for_language("));

    // ── The trashed running copy (updater.rs + the note) ──────────────────
    assert!(updater_source.contains("pub source_trashed: bool,"));
    assert!(updater_source.contains("fn trash_source_after_update("));
    assert!(
        updater_source.contains("trash_source_after_update(&mut report, &source, trash_file);")
    );
    // The guards: no copy → no move; already-trashed → no second move.
    assert!(updater_source.contains("if !report.copied || !source.is_file() {"));
    assert!(updater_source.contains(".any(|path| same_file(path, source));"));
    // The done note reports it in its own clause, both languages.
    assert!(i18n_source.contains("source_trashed: bool,"));
    assert!(i18n_source.contains("نسخهٔ در حال اجرا هم به سطل زباله رفت"));
    assert!(i18n_source.contains("the running copy was moved to the trash too"));
    // Both call sites carry the flag.
    assert!(app_source.matches("report.source_trashed,").count() == 2);
    // The mover is parameterised so the battery records instead of trashing.
    assert!(
        updater_source
            .contains("fn the_local_update_trashes_the_running_original_after_the_copy()")
    );
    assert!(updater_source.contains("fn no_copy_or_already_trashed_sources_never_move()"));

    // ── The mirrors scroll box (pages.rs + main.css) ──────────────────────
    assert!(pages_source.contains("class: \"current-mirrors-scroll\""));
    assert!(css_source.contains(".current-mirrors-scroll {"));
    // The dashboard's five-row geometry and the reserved left scrollbar lane.
    assert!(css_source.contains("[dir=\"rtl\"] .current-mirrors-scroll {"));
    assert!(
        css_source.contains(
            "[dir=\"ltr\"] .current-mirrors-scroll .provider-grid-list { direction: ltr; }"
        )
    );
    assert!(css_source.contains(".current-mirrors-scroll::-webkit-scrollbar-thumb"));

    // ── The tool shed, EARLY (build.sh) ───────────────────────────────────
    // The shed sits in the preflight: BEFORE the tests and the compile, so
    // a first run that fails later still caches the tool for the next one.
    let shed_at = build_source
        .find("TOOLS_DIR=\"$DEV_INV/tools\"")
        .expect("the tool shed");
    let test_at = build_source
        .find("cargo test --locked --all-targets")
        .expect("the test run");
    assert!(shed_at < test_at, "the tool shed must run before the tests");
    // The download is ELF-verified before it moves in — a hijacked
    // 200-answer never poisons the shed.
    assert!(build_source.contains("if tool_is_valid \"$TOOL_PART\"; then"));
    assert!(build_source.contains("cached and verified for every future build"));
    // The reuse message says so on screen.
    assert!(build_source.contains("reused, nothing downloaded"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.75: the build.sh bug-hunt pass — the field report ("هنوزم دقیقا
/// همون مشکل رو داره به اضافه ی اینکه یکم باگی تر شده") carried a terminal
/// transcript that named TWO separate diseases, both now cured:
/// (1) every build died at the LAST line on "Failed to download runtime:
/// server returned status code 0" — the v0.9.73/74 tool shed cached
/// appimagetool but NOT the AppImage type-2 runtime appimagetool fetches
/// from GitHub at packaging time; the runtime now rides the SAME shed
/// contract (early, ELF-verified, atomic, reused forever) and the
/// packaging passes --runtime-file so the tool never touches the network
/// again — with an OFFLINE recovery: any type-2 AppImage on the machine
/// (the shed's own appimagetool, older builds on the Desktop) donates
/// the bytes before its squashfs magic (hsqs).
/// (2) `ldd --version | head -n1` under `set -euo pipefail` was a SIGPIPE
/// roulette — reproduced live at ~1 death in 5 runs: whenever head closed
/// the pipe before ldd finished writing, the script died SILENTLY right
/// after "Host platform: Linux" (3 of the report's 4 runs died there).
/// The glibc / Cargo.toml / rustc version reads and the readelf
/// interpreter probe are now pipe-free; the libxdo preflight learned the
/// Debian multiarch dir; the final "Output:" line names the -native
/// artifact correctly; the desktop Categories carries ONE main category.
#[test]
fn v0975_the_runtime_shed_and_the_pipefree_preflight() {
    let build_source = include_str!("../../../build.sh");

    // ── The runtime rides the shed (build.sh) ──────────────────────────
    // The runtime is secured EARLY, in the same preflight as appimagetool.
    let runtime_at = build_source
        .find("RUNTIME_NAME=\"runtime-${ARCH}\"")
        .expect("the runtime shed");
    let test_at = build_source
        .find("cargo test --locked --all-targets")
        .expect("the test run");
    assert!(
        runtime_at < test_at,
        "the runtime must be secured before the tests"
    );
    // The cached runtime is ELF-verified before it may move in.
    assert!(build_source.contains("if runtime_is_valid \"$RUNTIME_PART\"; then"));
    // The packaging passes the file — appimagetool never downloads again.
    assert!(build_source.contains("--runtime-file \"$RUNTIME\""));
    assert!(build_source.contains("type2-runtime/releases/download/continuous/${RUNTIME_NAME}"));
    // The offline recovery reads a donor AppImage's runtime bytes.
    assert!(build_source.contains("runtime_extract_from() {"));
    assert!(build_source.contains("grep -aob -m1 -- 'hsqs'"));
    assert!(build_source.contains("\"41490200\""));
    // The donor search covers the places older builds actually live.
    assert!(build_source.contains("\"$HOME/Applications\" \"$HOME/AppImages\""));
    // The reuse and recovery messages say so on screen.
    assert!(build_source.contains("✔ AppImage runtime: cached in the tool shed"));
    assert!(build_source.contains("✔ runtime recovered offline from:"));

    // ── The pipe-free preflight (build.sh) ─────────────────────────────
    // No `ldd … | head` roulette may come back: the glibc version is read
    // from a captured string.
    assert!(build_source.contains("raw_ldd=\"$(ldd --version 2>/dev/null || true)\""));
    assert!(!build_source.contains("ldd --version 2>/dev/null | head -n1"));
    // The Cargo.toml and rustc version reads are pipe-free too.
    assert!(build_source.contains("VERSIONS_ALL=\"$(sed -n 's/^version = "));
    assert!(build_source.contains("raw_rustc=\"$(rustc --version 2>/dev/null || true)\""));
    // The readelf interpreter probe cannot kill the build on a bad day.
    assert!(build_source.contains("| head -n1 || true)"));
    // The libxdo preflight knows the Debian-family multiarch dir.
    assert!(build_source.contains("$(uname -m)-linux-gnu"));

    // ── The packaging truths ───────────────────────────────────────────
    // The final Output line names the -native artifact with its suffix.
    assert!(build_source.contains("SakuraNetScope-${VERSION}-${ARCH}${MODE_SUFFIX}.AppImage\""));
    // One main desktop category (appimagetool's "more than one main
    // category" hint, printed twice per build, is gone).
    assert!(build_source.contains("Categories=Network;Monitor;"));
    // The downloads are bounded: no hang on a flaky network.
    assert!(build_source.contains("--connect-timeout 15 --max-time 90 --retry 2"));
    // Ctrl-C cleans the staging dir too.
    assert!(build_source.contains("trap 'rm -rf \"$STAGE\"; exit 130' INT TERM"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.76: the update popup's EVERY-SIZE pass — the field report
/// («اون پاپ‌آپی که موقعِ نسخهٔ جدید میاد بالا یه باگی داره: اگه چنج‌لاگ
/// طولانی باشه عمودی کلی جا می‌گیره و پنجره توی فضای کوچیک پر می‌شه؛
/// بدتر از اون دیگه دکمه‌های آپدیت یا آپدیت نکردن رو نمی‌بینی و نمی‌زنی /
/// درستش کن تا توی هر اندازه‌ای بشه استفاده کرد / چنج‌لاگ رو فقط ۵ خط
/// نشون بده وقتی پنجره کوچیکه و توی اون حالت بزار اسکرول کرد — ولی
/// سیستمِ اسکرول رو هم شبیه جزیره‌های داشبورد نکن / برای این پاپ‌آپ از
/// فضای افقی بیشتر استفاده کن، اصلاً استفاده نکردی»). The root disease:
/// `.update-dialog` had NO max-height — the v0.9.74 live changelog (up
/// to 24 lines × 220 chars) grew the card past the viewport and the
/// ✓/✗ row, last in the natural flow, fell out of sight AND out of
/// reach (the transparent shield has no scroll) — the popup "didn't
/// work" because its buttons physically weren't clickable.
#[test]
fn v0976_the_update_popup_fits_every_window() {
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let css_source = include_str!("../../../assets/main.css");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── The dialog can NEVER outgrow the window ──────────────────────
    // A flex column capped at the viewport, so the pinned row keeps
    // its room and the body scrolls only as the last resort.
    assert!(css_source.contains("width: min(640px, calc(100vw - 48px));"));
    assert!(css_source.contains("max-height: calc(100vh - 48px);"));
    assert!(css_source.contains("display: flex; flex-direction: column; width: min(640px"));
    // The spinner/outcome phases keep the narrow card.
    assert!(
        css_source.contains(".update-dialog-compact { width: min(440px, calc(100vw - 48px)); }")
    );
    assert!(components_source.contains(
        "class: if compact { \"update-dialog update-dialog-compact\" } else { \"update-dialog\" },"
    ));

    // ── The changelog list is the ONE real scroll region ────────────
    // A plain auto scrollbar (NOT the dashboard islands' forced
    // rtl-track system) and the five-line floor on a small window that
    // grows with the room: max(5 rows, min(100vh - 300px, 340px)).
    assert!(css_source.contains(
        "max-height: max(calc(104px * var(--font-scale, 1)), min(calc(100vh - 300px), 340px));"
    ));
    let ul_rule_start = css_source
        .find(".update-notes ul {")
        .expect("the notes list rule");
    let ul_rule_end = ul_rule_start + css_source[ul_rule_start..].find("}").expect("the rule end");
    let ul_rule = &css_source[ul_rule_start..ul_rule_end];
    assert!(ul_rule.contains("overflow-y: auto; overscroll-behavior: contain;"));
    // The island system is explicitly NOT here: no forced rtl direction
    // flip and no always-painted track on the popup's list.
    assert!(!ul_rule.contains("direction: rtl"));
    assert!(!ul_rule.contains("overflow-y: scroll"));
    // The card itself may shrink, so the pinned row can never be starved.
    assert!(css_source.contains(".update-notes { flex: 0 1 auto; min-height: 0;"));

    // ── The pinned bottom row ───────────────────────────────────────
    // The destination chip and the buttons share ONE line outside the
    // scrolling body — no changelog length can push them off-screen.
    assert!(css_source.contains(
        ".update-dialog-foot { flex: 0 0 auto; display: flex; align-items: center; gap: 12px; padding-top: 14px; }"
    ));
    assert!(components_source.contains("div { class: \"update-dialog-foot\","));
    // The full path rides the native tooltip; the chip ellipsizes.
    assert!(
        components_source
            .contains("class: \"update-destination\", dir: \"ltr\", title: \"{destination}\"")
    );
    assert!(css_source.contains("white-space: nowrap; overflow: hidden; text-overflow: ellipsis;"));
    // The actions sit outside the scrolling body, at the row's end.
    assert!(
        css_source.contains(".update-dialog-actions { flex: 0 0 auto; margin-inline-start: auto;")
    );
    // Every phase hands its destination back for the foot row.
    assert!(components_source.contains("let (body, destination) = match &phase {"));

    // ── Duplicate note lines can no longer collide ──────────────────
    assert!(components_source.contains("for (index, note) in notes.iter().enumerate() {"));
    assert!(!components_source.contains("key: \"{note}\","));

    // ── The fallback summary speaks this release ────────────────────
    // (v0.9.77: re-cut for the Sound Island release — the bilingual
    // changelog is this release's own headline feature.)
    // v0.9.79→v0.9.80: the static fallback list re-cuts every release
    // beside its changelog section — one SHORT line per change.
    assert!(i18n_source.contains(
        "قابلیت جدید: «بکاپ این نسخه» در صفحهٔ حذف — فایل اپ به‌جای حذف به دسکتاپ منتقل می‌شود"
    ));
    assert!(i18n_source.contains(
        "New: \\\"Backup this version\\\" — the uninstall cut moves the app file to the Desktop"
    ));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.77: the SOUND ISLAND + the BILINGUAL CHANGELOG + the AI reminder
/// system — the field report («باید برنامه از soundtheme سیستم استفاده
/// کنه و صدا پخش کنه برای کلیک کردن و تست کردن و اینجور چیزا باید صدا
/// های مختلف پخش بشه / توی بخشِ aprence یه جزیره برای صدا درست کنی که با
/// اسلایدر بشه صدا رو کم و زیاد کرد / باید بشه جدا جدا صدا های مختلف
/// سیستم رو خاموش کرد / وقتی این فعاله برای کارایی که تموم شدن یه
/// نوتفیکیشن سیستمی بده مثلا با notifysend / به صورت دیفالت هم خاموش
/// باشه ولی صدای تموم شدن یه پروسس روشن باشه» + «ترجمه ی فارسی و
/// انگلیسی برای چنج لاگ و چیزایی که جدید اضافه شدن نشون بده» + «یه
/// سیستم خوب که change log هارو به ai یاد اوری کنه و بنویسه»).
#[test]
fn v0977_the_sound_island_and_the_bilingual_changelog() {
    let sound_source = include_str!("../src/services/sound.rs");
    let services_mod_source = include_str!("../src/services/mod.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let components_source = include_str!("../../netscope-gui/src/ui/components.rs");
    let release_notes_source = include_str!("../src/services/release_notes.rs");
    let search_source = include_str!("../src/search.rs");
    let css_source = include_str!("../../../assets/main.css");
    let build_source = include_str!("../../../build.sh");
    let changelog_source = include_str!("../../../CHANGELOG.md");
    let agents_source = include_str!("../../../agent/AGENTS.md");
    let session_source = include_str!("../../../agent/docs/SESSION_STATE.md");

    // ── The system sound THEME, not bundled audio ────────────────────
    assert!(sound_source.contains("pub const PLAYER_PROGRAM: &str = \"canberra-gtk-play\";"));
    assert!(sound_source.contains("pub const NOTIFY_PROGRAM: &str = \"notify-send\";"));
    // Every event id is the freedesktop Sound Naming Specification's own
    // name — including the spec's historical "completion-sucess" spelling.
    for id in [
        "\"button-pressed\"",
        "\"button-toggle-on\"",
        "\"button-toggle-off\"",
        "\"complete-download\"",
        "\"complete-scan\"",
        "\"completion-sucess\"",
        "\"complete-copy\"",
        "\"software-update-available\"",
    ] {
        assert!(
            sound_source.contains(&format!("=> {id},")),
            "missing theme id {id}"
        );
    }
    // The volume maps percent → dB for libcanberra's -V: 0 mutes hard,
    // 100 is unattenuated, the range attenuates toward −30 dB.
    assert!(sound_source.contains("100 => Some(0.0),"));
    assert!(sound_source.contains("-30.0 * (100 - other.clamp(0, 100)) as f64 / 100.0"));
    // Category gating: clicks answer the click switch alone, completions
    // the completion switch — the report's "جدا جدا خاموش کردن".
    assert!(sound_source.contains("settings.sound_click_enabled"));
    assert!(sound_source.contains("settings.sound_completion_enabled"));
    // The notify-send bridge has its own switch (off by default).
    assert!(sound_source.contains("settings.sound_notify_enabled"));
    // An explicit sample always sounds: force_play ignores the switches.
    assert!(sound_source.contains("pub fn force_play(event: SoundEvent, settings: &Settings)"));
    // Playback is fire-and-forget: detached, nulled stdio, never panics
    // the caller when the desktop has no player.
    assert!(sound_source.contains(".stdin(Stdio::null())"));
    assert!(sound_source.contains("if !player_available() {\n        return;\n    }"));
    // The module is exported so both the shell and the island reach it.
    assert!(services_mod_source.contains("pub use sound::{"));
    assert!(services_mod_source.contains("pub mod sound;"));

    // ── The settings fields + defaults + clamp ───────────────────────
    for field in [
        "sound_volume_percent",
        "sound_click_enabled",
        "sound_completion_enabled",
        "sound_notify_enabled",
    ] {
        assert!(
            settings_source.contains(&format!("pub {field}: ")),
            "missing settings field {field}"
        );
    }
    // The report's own defaults: completion sound ON, a comfortable
    // volume — and v0.9.78 turned the notify bridge ON too («فقط ایندفعه
    // نوتفیکیشن رو روشن کن به صورت دیفالت دفعه ی قبلی خاموش بود و خب
    // خوب نیست»); the v0.9.77 shipped-off line is history. v0.9.79:
    // the click family ships OFF («به صورت دیفالت صدای کلیک رو خاموش
    // کنی») — its toggle turns it back on.
    assert!(settings_source.contains("sound_volume_percent: 60,"));
    assert!(settings_source.contains("sound_click_enabled: false,"));
    assert!(settings_source.contains("sound_completion_enabled: true,"));
    assert!(settings_source.contains("sound_notify_enabled: true,"));
    // validate() clamps the volume to a real percent.
    assert!(
        settings_source.contains("self.sound_volume_percent = self.sound_volume_percent.min(100);")
    );

    // ── The i18n pairs — both languages, exact values ────────────────
    for (field, en, fa) in [
        ("sound_island", "Sound", "صدا"),
        ("sound_volume_label", "Volume", "بلندی صدا"),
        ("sound_click_label", "Click sounds", "صدای کلیک"),
        (
            "sound_completion_label",
            "Task-finished sounds",
            "صدای تمام‌شدن کار",
        ),
        (
            "sound_notify_label",
            "System notifications",
            "نوتفیکیشن سیستم",
        ),
        (
            "sound_notify_configs",
            "The config fetch finished",
            "فچِ کانفیگ‌ها تمام شد",
        ),
        (
            "sound_notify_mirrors",
            "The mirror speed test finished",
            "تستِ سرعتِ میرورها تمام شد",
        ),
        (
            "sound_notify_speed",
            "The speed test finished",
            "تستِ سرعت تمام شد",
        ),
        (
            "sound_notify_update",
            "The update finished installing",
            "نصبِ بروزرسانی تمام شد",
        ),
    ] {
        assert!(
            i18n_source.contains(&format!("{field}: \"{en}\"")),
            "missing EN value for {field}"
        );
        assert!(
            i18n_source.contains(&format!("{field}: \"{fa}\"")),
            "missing FA value for {field}"
        );
    }

    // ── The click shim rides the shortcut channel ───────────────────
    assert!(app_source.contains("window.addEventListener(\"pointerdown\""));
    // Only interactive targets sound; toggles report their NEXT state.
    assert!(
        app_source.contains("label.toggle-setting, .sakura-select-trigger, .sakura-select-option")
    );
    assert!(app_source.contains("\"sound-toggle-off\" : \"sound-toggle-on\""));
    // The three ids answer FIRST in the recv loop, before the registry.
    assert!(
        app_source.contains(
            "\"sound-click\" => {\n                        sound::play(SoundEvent::Click"
        )
    );
    assert!(app_source.contains(
        "\"sound-toggle-on\" => {\n                        sound::play(SoundEvent::ToggleOn"
    ));
    assert!(app_source.contains(
        "\"sound-toggle-off\" => {\n                        sound::play(SoundEvent::ToggleOff"
    ));

    // ── The four completions + the found-news event ──────────────────
    // A config fetch, a mirror speed test, a speed test, an installed
    // update (BOTH arms — local and remote), and the scheduled check's
    // found release each speak through announce_done / play.
    assert!(app_source.contains("SoundEvent::ConfigFetchDone,"));
    assert!(app_source.contains("SoundEvent::MirrorTestDone,"));
    assert!(app_source.contains("SoundEvent::SpeedTestDone,"));
    assert_eq!(
        app_source.matches("SoundEvent::UpdateInstalled,").count(),
        2,
        "both update arms (local and remote) must announce"
    );
    assert!(app_source.contains("SoundEvent::UpdateAvailable,"));
    // A cancelled run is not a completion: the speed test and the config
    // fetch both guard their finisher.
    assert!(app_source.contains("let mut was_cancelled = false;"));
    assert!(app_source.contains("if !was_cancelled {"));
    assert!(app_source.contains("if !cancelled {\n                    sound::announce_done("));

    // ── The island: slider → toggles → customize button ───────────
    // v0.9.79: the sample button and the honest missing-player note are
    // GONE (the report: «چیزایی که حالت توضیح دارن رو بهتره نزاری») —
    // the customize page's per-event previews cover tuning by ear.
    assert!(pages_source.contains("Island { title: t.sound_island.to_string(),"));
    assert!(pages_source.contains("SliderSetting { id: Some(\"sound-volume\".to_string()),"));
    assert!(pages_source.contains("ToggleSetting { id: Some(\"sound-clicks\".to_string()),"));
    assert!(pages_source.contains("ToggleSetting { id: Some(\"sound-completions\".to_string()),"));
    assert!(pages_source.contains("ToggleSetting { id: Some(\"sound-notify\".to_string()),"));
    assert!(!pages_source.contains("\"data-setting-id\": \"sound-test\","));
    assert!(!pages_source.contains("sound_test_button"));
    assert!(!pages_source.contains("sound-missing-note"));
    assert!(!css_source.contains(".sound-missing-note {"));
    // Every row is a searchable setting.
    for anchor in [
        "\"appearance\", \"sound-volume\"",
        "\"appearance\", \"sound-clicks\"",
        "\"appearance\", \"sound-completions\"",
        "\"appearance\", \"sound-notify\"",
    ] {
        assert!(
            search_source.contains(anchor),
            "missing search entry {anchor}"
        );
    }
    assert!(!search_source.contains("\"sound-test\""));

    // ── The bilingual changelog cut ──────────────────────────────────
    // The parser takes a language and understands per-bullet markers.
    assert!(release_notes_source.contains("language: crate::i18n::Language,"));
    assert!(release_notes_source.contains("body.strip_prefix(\"en:\")"));
    assert!(release_notes_source.contains("body.strip_prefix(\"fa:\")"));
    // A legacy section falls back to its unmarked bullets, not to nothing.
    assert!(release_notes_source.contains("bullet.language.is_none()"));
    // The remote release body filters through the same markers.
    assert!(
        release_notes_source.contains(
            "pub fn lines_for_language(lines: &[String], language: crate::i18n::Language)"
        )
    );
    // The popup's local cut passes the interface's own language.
    assert!(i18n_source.contains("            self.lang,\n        );"));
    // The popup's remote notes filter by language at both render sites.
    assert_eq!(
        components_source
            .matches("crate::services::release_notes::lines_for_language(")
            .count(),
        2,
        "both remote-note render sites must filter by language"
    );

    // ── The real shipped changelog is bilingual NOW ──────────────────
    // The first section names this very version, its title carries the
    // «fa | en» pipe, and both language markers' bullets exist. (The
    // section is cut at the next `## `-initial line — an `### `
    // subsection heading is NOT a section boundary.)
    let mut changelog_lines = changelog_source
        .lines()
        .skip_while(|line| !line.starts_with("## "));
    let first_heading = changelog_lines.next().unwrap_or_default();
    let first_section: String = std::iter::once(first_heading)
        .chain(changelog_lines.take_while(|line| !line.starts_with("## ")))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(first_section.starts_with("## 1.1.1 ("));
    assert!(first_section.contains(" | "));
    assert!(first_section.contains("- en:"));
    assert!(first_section.contains("- fa:"));

    // ── The AI reminder system ───────────────────────────────────────
    // AGENTS.md is the assistant contract: bilingual format, version-bump
    // checklist, delivery gates. v0.9.79: the changelog format is SHORT
    // (one line per change) and the no-extra-copy rule rides section 5.
    assert!(agents_source.contains("# AGENTS.md"));
    assert!(agents_source.contains("Persian title> | <English title"));
    assert!(agents_source.contains("- fa: <one short Persian line>"));
    assert!(agents_source.contains("- en: <the same line in English>"));
    assert!(agents_source.contains("NO bold-lead essays"));
    assert!(agents_source.contains("NO-EXTRA-COPY"));
    assert!(agents_source.contains("## 2. The version bump checklist"));
    // build.sh GATES on the changelog's first section matching the
    // version — pipe-free awk, per the v0.9.75 lesson.
    assert!(build_source.contains(
        "CHANGELOG_HEAD=\"$(awk '/^## /{ print $2; exit }' CHANGELOG.md 2>/dev/null || true)\""
    ));
    assert!(build_source.contains("if [[ \"${CHANGELOG_HEAD:-}\" != \"$VERSION\" ]]"));
    // SESSION_STATE carries rule 6 pointing at AGENTS.md.
    assert!(session_source.contains("6. v0.9.77: THE CHANGELOG RULE"));
    assert!(session_source.contains("read `agent/AGENTS.md` first"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.78: the SOUND CATALOG REWORK + the CUSTOMIZE PAGE + the notify
/// default — the field report, round two («صدا پخش میشه برای بعضی چیزا
/// ولی برای چیزای دیگه پخش نمیشه مثلا نوتفیکیشن صدا پخش میکنه یا دکمه ی
/// اپدیت توی پاپ اپ صدا پخش میکنه ولی پخش نمونه اینکارو نمیکنه / احساس
/// میکنم این به خاطر اینه که سیستم نمیتونه صدارو پیدا کنه که میخواد / بیاا
/// زییر دکمه ی پخش نمونه یدونه دکمه دیگه بزار به اسم کاستومایز صدا /
/// یدونه صفحه ی دیگه باز میکنه که از اینجا میشه صدا انتخواب کرد برای هر
/// بخش مثلا صدا برای نوتفیکیشن یا صدا برای کلیک / توی همین صفحه هم میشه
/// جدا جدا تنظیم کرد volium هر صدایی رو / فقط ایندفعه نوتفیکیشن رو روشن
/// کن به صورت دیفالت»).
#[test]
fn v0978_the_sound_catalog_and_the_customize_page() {
    let sound_source = include_str!("../src/services/sound.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let search_source = include_str!("../src/search.rs");

    // ── The CATALOG: the system's themes are scanned, not assumed ──
    // XDG roots, user-local FIRST (the theme Inherits order).
    assert!(sound_source.contains("pub struct CatalogEntry {"));
    assert!(sound_source.contains("fn catalog_roots() -> Vec<PathBuf>"));
    assert!(sound_source.contains("XDG_DATA_HOME"));
    assert!(sound_source.contains("XDG_DATA_DIRS"));
    // The cache: scanned once per process, refreshed on demand.
    assert!(sound_source.contains("pub fn catalog_snapshot()"));
    assert!(sound_source.contains("pub fn refresh_sound_catalog() -> usize"));
    // FILE playback — a resolved entry plays through canberra's -f, so a
    // theme that lacks the event id still sounds (the report's own
    // diagnosis: "سیستم نمیتونه صدارو پیدا کنه که میخواد").
    assert!(sound_source.contains("command.arg(\"-f\").arg(&file);"));
    // The legacy event-id path survives only for a file-less desktop.
    assert!(sound_source.contains("command\n                .arg(\"-i\")"));
    // The fallback chain: binding → spec id → generic sounds → first entry.
    assert!(sound_source.contains("pub fn effective_binding_name("));
    assert!(sound_source.contains("const GENERIC_FALLBACKS: &[&str]"));

    // ── Per-event bindings + per-event volume ───────────────────────
    assert!(settings_source.contains("pub sound_event_sounds: BTreeMap<String, String>,"));
    assert!(settings_source.contains("pub sound_event_volumes: BTreeMap<String, u64>,"));
    // The maps ship EMPTY (defaults ride the spec ids at the master level).
    assert!(settings_source.contains("sound_event_sounds: BTreeMap::new(),"));
    assert!(settings_source.contains("sound_event_volumes: BTreeMap::new(),"));
    // The effective volume scales the master by the event's own percent.
    assert!(sound_source.contains("pub fn effective_volume_percent("));
    assert!(sound_source.contains("master * per_event / 100"));
    // validate() clamps the per-event volumes (a 0 STAYS — that one
    // event's own hard mute), and blank binding names drop out.
    assert!(settings_source.contains("for volume in self.sound_event_volumes.values_mut() {\n            *volume = (*volume).min(100);"));
    assert!(
        settings_source
            .contains("self.sound_event_sounds.retain(|_, name| !name.trim().is_empty());")
    );

    // ── The notify bridge: ON by default, ONE sound per moment ──────
    assert!(settings_source.contains("sound_notify_enabled: true,"));
    // With the bridge on, the notification owns the moment: the toast plus
    // the NOTIFY event's own choosable sound — never two stacked sounds.
    assert!(sound_source.contains("if settings.sound_notify_enabled {\n        notify(summary, body, settings);\n        play(SoundEvent::Notify, settings);"));
    // The Notify event is its own family — the notify switch, never the
    // completion switch.
    assert!(sound_source.contains("pub fn is_notify(self) -> bool"));
    assert!(sound_source.contains("!self.is_click() && !self.is_notify()"));

    // ── The Customize page — the island's single button, one page ──
    // The button (the report named it «کاستومایز صدا»). v0.9.79 retired
    // the catalog dropdown with the «کاستوم» picker; v0.9.80 brought it
    // BACK beside the picker (the report: «از حذف اون دراپ دون که باهاش
    // میشد صدا انتخواب کرد از soundtheme ناراحت شدن اونم برشگردون به
    // اضافه ی چیزایی که الان داریم») — pinned by the v0980 battery below.
    assert!(pages_source.contains("\"data-setting-id\": \"sound-customize\","));
    assert!(i18n_source.contains("sound_customize_button: \"Customize sound\""));
    assert!(i18n_source.contains("sound_customize_button: \"کاستومایز صدا\""));
    // The page: every event's theme dropdown + custom-file button +
    // per-event volume + preview + reset.
    assert!(pages_source.contains("pub fn SoundCustomizePage("));
    assert!(pages_source.contains("fn SoundEventRow("));
    assert!(pages_source.contains("for event in crate::services::sound::ALL_EVENTS {"));
    assert!(
        pages_source
            .contains("crate::services::sound::force_play(preview_event, &preview_settings);")
    );
    assert!(pages_source.contains("next.sound_event_sounds.clear();"));
    assert!(pages_source.contains("next.sound_event_volumes.clear();"));
    // The catalog is re-scanned when the page mounts (a fresh theme
    // install keeps the engine's fallback chain honest).
    assert!(pages_source.contains("use_hook(|| crate::services::sound::refresh_sound_catalog());"));
    // The descriptive notes are GONE with the sample button (the
    // v0.9.79 no-extra-copy rule — v0.9.80 kept the rule while bringing
    // the dropdown back: no intro, no counts, no player hints).
    assert!(!pages_source.contains("sound_catalog_missing"));
    assert!(!pages_source.contains("sound_customize_intro"));
    assert!(!pages_source.contains("SoundEvent::SpeedTestDone,"));
    // The page's own styles.
    for css_class in [
        ".sound-customize-actions {",
        ".sound-event-grid {",
        ".sound-event-block {",
        ".sound-event-head {",
        ".sound-event-file {",
        ".sound-event-preview, .sound-event-custom {",
    ] {
        assert!(css_source.contains(css_class), "missing CSS {css_class}");
    }
    assert!(!css_source.contains(".sound-customize-intro {"));
    assert!(!css_source.contains(".sound-catalog-count {"));
    // The new rows are searchable settings too.
    assert!(search_source.contains("\"appearance\", \"sound-customize\""));

    // ── The customize i18n pairs — both languages ───────────────────
    for (field, en, fa) in [
        ("sound_customize_button", "Customize sound", "کاستومایز صدا"),
        ("sound_customize_back", "Back", "برگشت"),
        ("sound_customize_preview", "Preview", "پخش"),
        ("sound_customize_custom", "Custom", "کاستوم"),
        ("sound_customize_reset", "Default", "پیش‌فرض"),
        ("sound_event_click", "Click", "کلیک"),
        ("sound_event_notify", "Notification", "نوتفیکیشن"),
    ] {
        assert!(
            i18n_source.contains(&format!("{field}: \"{en}\"")),
            "missing EN value for {field}"
        );
        assert!(
            i18n_source.contains(&format!("{field}: \"{fa}\"")),
            "missing FA value for {field}"
        );
    }

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.79: the CUSTOM SOUND FILES + the SOUND PAGE RESTYLE + the
/// NO-EXTRA-COPY RULE — the field report («بهتره صفحه ی کاستومایز صدا
/// به جای تک ردیفی بودن دو ردیفی بشه وقتی صفحه اندازه اش زیاده /
/// به صورت دیفالت صدای کلیک رو خاموش کنی / اسم بخش ظاهر بشه
/// شخصی سازی و معادلش توی انگلیسی / دکمه ی پخش نمونه رو پاک کن و
/// تنظیمات صدای نوتفیکیشن رو بزار اولی بعدش صدای فچ کانفیگ دومی /
/// با esc برگرده به تنظیمات / از نوشتن متن های اضافه ی توضیحی خوداری
/// کنه / دکمه های برگشت و پیشفرض کوتاه بشن و روبه روی کاستومایز صدا
/// بشینن و خود متن بره سمت چپ / صداهای موجود از تم سیستم پاک بشن /
/// دکمه ی کاستوم کنار هر صدا فایل پیکر باز کنه و mp3 یا هر فایل دیگه
/// انتخاب بشه»).
#[test]
fn v0979_custom_sound_files_and_the_no_extra_copy_rule() {
    let sound_source = include_str!("../src/services/sound.rs");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let search_source = include_str!("../src/search.rs");
    let shortcuts_source = include_str!("../src/shortcuts.rs");
    let agents_source = include_str!("../../../agent/AGENTS.md");
    let changelog_source = include_str!("../../../CHANGELOG.md");

    // ── The custom FILE per event (the «کاستوم» button) ─────────────
    // The binding map accepts an absolute path; a stored real file
    // outranks the whole catalog chain and plays verbatim.
    assert!(sound_source.contains("pub fn custom_file_binding("));
    assert!(
        sound_source.contains("let resolved = custom_file_binding(event, settings).or_else(||")
    );
    // The native picker rides the same rfd dependency the VPN folder
    // picker already uses, with the audio extensions as its filter.
    assert!(pages_source.contains("rfd::AsyncFileDialog::new()"));
    assert!(pages_source.contains(".add_filter(\n                                    \"Audio\","));
    assert!(
        pages_source
            .contains("\"mp3\", \"wav\", \"ogg\", \"oga\", \"flac\", \"opus\", \"m4a\", \"aac\"")
    );
    // The picked path lands in the SAME map the engine reads.
    assert!(pages_source.contains(
        "next.sound_event_sounds.insert(\n                                    pick_key.clone(),"
    ));
    // The picked file's own name rides the row when one is bound.
    assert!(pages_source.contains("span { class: \"sound-event-file\", \"{name}\" }"));
    // The in-file battery pins the semantics (a real file resolves, a
    // bare catalog name does not, and one event never leaks another).
    assert!(sound_source.contains("fn custom_file_bindings_play_verbatim()"));

    // ── The row order: notification FIRST, config fetch SECOND ──────
    // («تنظیمات صدای نوتفیکیشن رو بزار اولی بعدش صدای فچ کانفیگ هم بزار
    // دومی بقیشون هم به ترتیب اهمیت بزارشون زیر همدیگه») — the click
    // family closes the page (it ships off by default now).
    // v0.9.86: copy-all joined THIRD (the configs family stays together).
    let all_events_at = sound_source
        .find("pub const ALL_EVENTS: [SoundEvent; 10]")
        .unwrap();
    let notify_at = sound_source[all_events_at..]
        .find("SoundEvent::Notify,")
        .unwrap();
    let config_at = sound_source[all_events_at..]
        .find("SoundEvent::ConfigFetchDone,")
        .unwrap();
    let copy_at = sound_source[all_events_at..]
        .find("SoundEvent::CopyDone,")
        .unwrap();
    let click_at = sound_source[all_events_at..]
        .find("SoundEvent::Click,")
        .unwrap();
    assert!(notify_at < config_at);
    assert!(config_at < copy_at);
    assert!(copy_at < click_at);
    // The click default: OFF.
    assert!(settings_source.contains("sound_click_enabled: false,"));

    // ── The layout: two per row while wide, one column narrow ───────
    assert!(css_source.contains(
        ".sound-event-grid { display: grid; grid-template-columns: repeat(2, minmax(0,1fr));"
    ));
    assert!(css_source.contains(".sound-event-grid { grid-template-columns: 1fr; }"));

    // ── The head bar: title LEFT, one-word buttons opposite ─────────
    assert!(pages_source.contains(
        "heading_extra: rsx! {\n                    div { class: \"sound-customize-actions\""
    ));
    assert!(css_source.contains(".settings-content .sound-customize-page .island-heading { justify-content: space-between; }"));
    assert!(css_source.contains("[dir=\"rtl\"] .settings-content .sound-customize-page .island-heading { flex-direction: row-reverse; }"));

    // ── Esc returns to the settings tabs ────────────────────────────
    assert!(
        shortcuts_source
            .contains("AppPage::Settings => matches!(request, ShortcutRequest::Escape)")
    );
    assert!(
        pages_source
            .contains("if request == ShortcutRequest::Escape && *customize_sound_open.read() {")
    );

    // ── The rename: Appearance → Personalization (fa AND en) ────────
    assert!(i18n_source.contains("category_appearance: \"Personalization\","));
    assert!(i18n_source.contains("category_appearance: \"شخصی‌سازی\","));

    // ── The no-extra-copy rule reaches every removed line ───────────
    // (v0.9.80: sound_customize_pick is BACK with the dropdown; the
    // other verbose fields stay retired.)
    for absent in [
        "sound_test_button",
        "sound_player_missing",
        "sound_customize_intro",
        "sound_customize_reset_done",
        "sound_catalog_missing",
        "sound_catalog_count",
        "sound_click_detail",
        "sound_completion_detail",
        "sound_notify_detail",
    ] {
        assert!(
            !i18n_source.contains(absent),
            "the verbose field {absent} must be gone"
        );
    }
    // The search index dropped the retired sample button with it.
    assert!(!search_source.contains("sound-test"));
    // AGENTS.md teaches the rule to every future assistant.
    assert!(agents_source.contains("## 5. Language — and the NO-EXTRA-COPY rule"));
    assert!(agents_source.contains("Buttons are ONE WORD"));
    assert!(agents_source.contains("باگ صدا برطرف شد"));

    // ── The changelog section: SHORT, bilingual, first-4 cut ────────
    let mut changelog_lines = changelog_source
        .lines()
        .skip_while(|line| !line.starts_with("## "));
    let first_heading = changelog_lines.next().unwrap_or_default();
    let first_section: String = std::iter::once(first_heading)
        .chain(changelog_lines.take_while(|line| !line.starts_with("## ")))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(first_section.starts_with("## 1.1.1 ("));
    assert!(first_section.contains(" | "));
    let fa_bullets = first_section
        .lines()
        .filter(|l| l.starts_with("- fa:"))
        .count();
    let en_bullets = first_section
        .lines()
        .filter(|l| l.starts_with("- en:"))
        .count();
    assert_eq!(fa_bullets, en_bullets, "every bullet must be a fa/en pair");
    assert!(
        fa_bullets <= 5,
        "the changelog stays SHORT (was {fa_bullets} fa bullets)"
    );
    // No essays backslid into the file: no bold-lead bullets, no
    // subsections, no field-report paragraph.
    assert!(!first_section.contains("- fa: **"));
    assert!(!first_section.contains("### "));
    assert!(!first_section.contains("گزارشِ میدانیِ"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}
/// v0.9.80 — the field report in five asks: «از حذف اون دراپ دون که باهاش
/// میشد صدا انتخواب کرد از soundtheme ناراحت شدن اونم برشگردون به اضافه ی
/// چیزایی که الان داریم» (the sound-theme dropdown RETURNS beside the
/// custom picker) / «توی همون صفحه ی حذف یدونه گذینه بزار به اسم backup
/// this version و به صورت دیفالت هم تیکشو خاموش کن … اپی که نصب شده رو
/// کات میکنه میزاره توی /Desktop به جای حذف کردن فایلش … ظاهر این صفحه رو
/// هم به روز کن مثل همون کاری که با صفحه ی نصب و اپدیت کردی» (the
/// uninstall backup option + the page restyle) / «الان تغیر متریال باعث
/// تغیر چندتا تنظیمات دیگه میشه اینو هم عوض کن که دیگه تنظیمات دیگه رو
/// عوض نکنه مثلا الان با عوض کردن متریال به aero میاد استایل دکمه هارو
/// هم عوض میکنه» (the material writes the material ALONE, controls never
/// repaint) / «ocean توی صفحه ی محتوا به جای ۳ تا علف ۸ تا علف باید
/// داشته باشه» (the content garden grows to 8) / «توی صفحه ی شخصی سازی
/// چهارتا جزیره … هم تراز باشن دقیقا اندازه چهارتا مربع یه اندازه و
/// پرفکت … اندازشون بشه اندازه ی بزرگ ترین جزیره» (the four
/// personalization islands perfectly equal).
#[test]
fn v0980_the_dropdown_returns_the_backup_cut_and_the_material_isolates() {
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let cleaner_source = include_str!("../src/services/cleaner.rs");
    let platform_entry_source = include_str!("../src/platform/desktop_entry.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── Item 1: the theme dropdown RETURNS beside the custom picker ──
    // The page builds the catalog options and hands every row its own
    // SakuraSelect; picking a name rebinds the event through the SAME map
    // a custom file rides (a custom path is overwritten — the chip
    // disappears), and the label is the v0.9.78 one-word «صدا»/«Sound».
    assert!(pages_source.contains("let entries = crate::services::sound::catalog_snapshot();"));
    assert!(pages_source.contains("options: options.clone(),"));
    assert!(pages_source.contains("fn SoundEventRow(\n    event: crate::services::sound::SoundEvent,\n    settings: Settings,\n    options: Vec<(String, String)>,"));
    assert!(pages_source.contains(
        "div { class: \"setting-field sound-event-pick\", label { \"{t.sound_customize_pick}\" }"
    ));
    assert!(pages_source.contains(
        "let current = crate::services::sound::effective_binding_name(event, &settings);"
    ));
    assert!(pages_source.contains("next.sound_event_sounds.insert(change_key.clone(), value);"));
    // The custom picker stayed: both affordances ride the same row.
    assert!(
        pages_source
            .contains("\"mp3\", \"wav\", \"ogg\", \"oga\", \"flac\", \"opus\", \"m4a\", \"aac\"")
    );
    assert!(i18n_source.contains("sound_customize_pick: \"Sound\","));
    assert!(i18n_source.contains("sound_customize_pick: \"صدا\","));

    // ── Item 2: the uninstall page's BACKUP option ───────────────────
    // The cleaner CUTS the app's own files (home-copy + binary) to the
    // user's Desktop instead of deleting them; a same-named file is never
    // overwritten; the plain remove path (the TUI's caller) keeps its old
    // shape. The page's checkbox ships UNCHECKED and the run's note says
    // where the files landed.
    assert!(cleaner_source.contains("pub async fn remove_cleanup_items_with_backup("));
    // v0.9.108: the backup gate tests the FILE (the updater's own Sakura
    // AppImage filter), not the item id — «فقط appimage رو باید بک اپ
    // بگیره» (a loose TUI/GUI binary deletes like any other item).
    assert!(cleaner_source.contains("fn is_backup_file(path: &Path) -> bool {"));
    assert!(cleaner_source
        .contains("crate::services::updater::is_sakura_appimage(path)"));
    assert!(
        cleaner_source.contains(
            "fn cut_file_into(path: &Path, desktop: &Path) -> std::io::Result<PathBuf> {"
        )
    );
    assert!(
        cleaner_source.contains("fn move_to_desktop(path: &Path) -> std::io::Result<PathBuf> {")
    );
    assert!(platform_entry_source.contains("pub fn desktop_directory() -> Option<PathBuf> {"));
    assert!(cleaner_source.contains("fn the_backup_cut_moves_files_without_overwriting()"));
    assert!(pages_source.contains("pub fn UninstallPage("));
    assert!(pages_source.contains("let mut backup = use_signal(|| false);"));
    assert!(pages_source.contains("on_clean: EventHandler<(Vec<String>, bool)>,"));
    assert!(pages_source.contains("\"data-setting-id\": \"uninstall-backup\""));
    assert!(pages_source.contains("on_clean.call((chosen, *backup.read()));"));
    // The handler answers the new shape and surfaces the backup note.
    assert!(
        app_source.contains("let on_clean_uninstall = move |(ids, backup): (Vec<String>, bool)| {")
    );
    assert!(app_source.contains("remove_cleanup_items_with_backup(&ids, backup).await;"));
    assert!(app_source.contains("texts_now.uninstall_backup_note(backed_up.len())"));
    assert!(app_source.contains("let cleanup_backup_note = use_signal(String::new);"));
    // The i18n pairs — both languages.
    for (field, en, fa) in [
        (
            "uninstall_section_items",
            "Removable items",
            "اقلام قابل حذف",
        ),
        ("uninstall_section_backup", "Backup", "بکاپ"),
        (
            "uninstall_backup_label",
            "Backup this version",
            "بکاپ این نسخه",
        ),
    ] {
        assert!(
            i18n_source.contains(&format!("{field}: \"{en}\"")),
            "missing EN value for {field}"
        );
        assert!(
            i18n_source.contains(&format!("{field}: \"{fa}\"")),
            "missing FA value for {field}"
        );
    }

    // ── Item 3: the uninstall page's RESTYLE (the install family) ────
    // The blossom medallion leads the heading, the sections speak in
    // uppercase headings, the backup row rides the install-option look,
    // and the actions sit on the hairline footer. The farewell line
    // stays; no explanatory copy joins it.
    assert!(pages_source.contains("div { class: \"install-medallion uninstall-medallion\","));
    assert!(css_source.contains(".uninstall-medallion { width: 34px; height: 34px;"));
    assert!(css_source.contains(".uninstall-section {"));
    assert!(css_source.contains(".uninstall-section-heading {"));
    assert!(css_source.contains(".uninstall-option {"));
    assert!(
        css_source.contains(
            ".uninstall-option input:checked + span::before { background: var(--primary);"
        )
    );
    assert!(css_source.contains(".uninstall-actions { display: flex; align-items: center; justify-content: flex-end; flex-wrap: wrap; gap: 12px; padding-top: 15px; margin-top: 17px; border-top:"));
    assert!(
        pages_source.contains("p { class: \"uninstall-farewell\", \"{t.uninstall_farewell}\" }")
    );

    // ── Item 4: the material writes the material ALONE ───────────────
    // The preset riders are gone (settings battery pins the model); the
    // CSS paints SURFACES ONLY — every control keeps its theme paint
    // under every material; the dock's prop chain is gone; the surfaces
    // (islands, menus, dialogs) still speak the material.
    assert!(css_source.contains("[data-material=\"aero\"] .island {"));
    assert!(css_source.contains("[data-material=\"aqua\"] .island {"));
    assert!(!css_source.contains("[data-material=\"aero\"] .action-button"));
    assert!(!css_source.contains("[data-material=\"aqua\"] .action-button"));
    assert!(!css_source.contains("[data-material=\"aero\"] .toggle-track"));
    assert!(!css_source.contains("[data-material=\"aqua\"] .toggle-track"));
    assert!(!css_source.contains("[data-material=\"aero\"] .sakura-select-trigger"));
    assert!(!css_source.contains("[data-material=\"aero\"] .window-controls-row"));
    assert!(!css_source.contains("[data-material=\"aqua\"] .window-controls-row"));
    // The dock's plate — a chrome SURFACE — still dresses.
    assert!(css_source.contains("[data-material=\"aero\"] .window-controls-island {"));
    assert!(css_source.contains("[data-material=\"aqua\"] .window-controls-island {"));
    // The prop chain is retired end to end.
    assert!(
        shell_source
            .contains("pub fn WindowControlsIsland(t: Texts, control_style: String) -> Element {")
    );
    assert!(!shell_source.contains("material_style: String,"));
    assert!(!app_source.contains("material_style: current_settings.material_style.clone(),"));
    assert!(!app_source.contains("setup_material_style"));
    // The model writes ONE field; the in-file battery pins the isolation.
    assert!(settings_source.contains("fn v0980_material_choice_touches_the_material_alone()"));
    assert!(!settings_source.contains("\"aero\" => (\"bubble\", \"classic\"),"));

    // ── Item 5: the Ocean content garden grows 3 → 8 ─────────────────
    assert!(
        petals_source
            .contains("PetalSurface::Sidebar => 2,\n            PetalSurface::Content => 8,")
    );
    assert!(!petals_source.contains("PetalSurface::Content => 3,"));
    assert!(
        petals_source
            .contains("assert_eq!(content_peak, 8, \"the content panel must carry exactly 8\");")
    );

    // ── Item 6: the four personalization islands, PERFECTLY equal ────
    // The grid carries personalization-grid; every row takes the tallest
    // row's height (the largest island's size) and every island stretches
    // to it — four equal cards. Narrow windows return to natural heights.
    assert!(pages_source.contains("div { class: \"settings-card-grid personalization-grid\","));
    assert!(
        css_source.contains(".personalization-grid { align-items: stretch; grid-auto-rows: 1fr; }")
    );
    assert!(
        css_source
            .contains(".personalization-grid > .island { display: flex; flex-direction: column; }")
    );
    assert!(css_source.contains(".personalization-grid > .island > .island-content { flex: 1; }"));
    assert!(css_source.contains(".personalization-grid { grid-auto-rows: auto; }"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.82: the pill PAINT + the click-to-edit chips + the SHORT NAMES +
/// the dashboard's proxy name row (the report: «رنگ دکمه های استفاده از
/// پروکسی برای تست های پایش و حذف نسخه های اصلی پس از تبدیل رو عوض کن
/// خاموش شبیک به روز رسانی همه فعال ها / روشن شبیه افزودن منبع / حالت
/// کلیک راست رو برای پریفیکس پاک کن به جاش کلیک صفحه ی edit رو باز کنه
/// اونجا دکمه ی make defult و delte باشه / اسم دکمه حذف بعد از تبدیل و
/// پریفیکس برای پایش / پریفیکس هارو بذار زیر دراپ دون / بالای پراکسی
/// سیستم اسم پراکسی رو نشون بده»).
#[test]
fn v0982_the_pill_paint_the_click_to_edit_chips_and_the_proxy_name_row() {
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let i18n_source = include_str!("../src/i18n.rs");
    let environment_source = include_str!("../src/services/environment.rs");
    let settings_source = include_str!("../src/model/settings.rs");

    // ── Item 1: the two state pills wear the ACTION-BUTTON paint ─────
    // ON = the primary fill (the "Add source" twin), OFF = the plain
    // look (the "Refresh all enabled" twin) — the old selected-surface
    // highlight rule is gone from the sheet.
    assert!(pages_source.contains("\"action-button primary vpn-state-pill on\""));
    assert!(pages_source.contains("\"action-button vpn-state-pill\""));
    assert!(pages_source.matches("vpn-state-pill").count() >= 4);
    assert!(css_source.contains(".vpn-state-pill { white-space: nowrap; }"));
    assert!(!css_source.contains(".vpn-action.vpn-state-pill.on"));

    // ── Item 2: the chip CLICK opens the edit dialog ─────────────────
    // The right-click menu (shield + menu + menu_for signal) retired;
    // the chip itself carries the click that seeds the draft.
    assert!(pages_source.contains("onclick: move |_| open_edit(edit_target.clone())"));
    assert!(pages_source.contains("role: \"button\","));
    assert!(!pages_source.contains("proxy-chip-menu"));
    assert!(!pages_source.contains("menu_for"));
    assert!(!css_source.contains(".proxy-chip .proxy-chip-menu"));
    assert!(css_source.contains("cursor: pointer;"));
    // The dialog rides the make-default / delete pair (make default
    // saves the draft and takes the flag in ONE write, composed over the
    // two existing mutations; delete drops the saved row).
    assert!(pages_source.contains("vpn-dialog-editing-actions"));
    assert!(pages_source.contains("fn proxy_prefix_draft_from("));
    assert!(pages_source.contains("fn proxy_prefix_save_default("));
    assert!(pages_source.contains(
        "proxy_prefix_save_default(settings: &Settings, prefix: crate::model::ProxyPrefix)"
    ));
    assert!(pages_source.contains("proxy_prefix_delete(&settings, &id)"));
    assert!(css_source.contains(".vpn-dialog-editing-actions"));
    assert!(pages_source.contains(
        "ActionButton { label: t.proxy_make_default.to_string(), onclick: make_default_draft"
    ));
    assert!(pages_source.contains("onclick: delete_draft,"));
    // The default prefix keeps its exclusive highlight (the chip class
    // and the model's one-default invariant are untouched).
    assert!(pages_source.contains("\"proxy-chip default\""));
    assert!(settings_source.contains("pub proxy_prefixes: Vec<ProxyPrefix>"));

    // ── Item 3: the SHORT names, both languages ──────────────────────
    assert!(i18n_source.contains("vpn_remove_after: \"Delete after convert\","));
    assert!(i18n_source.contains("vpn_remove_after: \"حذف بعد از تبدیل\","));
    assert!(i18n_source.contains("use_proxy_tests: \"Prefix for monitoring\","));
    assert!(i18n_source.contains("use_proxy_tests: \"پریفیکس برای پایش\","));
    assert!(!i18n_source.contains("Use proxy for monitoring tests"));
    assert!(!i18n_source.contains("حذف نسخه‌های اصلی پس از تبدیل"));

    // ── Item 4: the chips sit BELOW the dropdown ─────────────────────
    // The speed-test proxy select owns the island's field seat; the
    // chips follow it in the source (and the sheet gives the chip row
    // its gap on the block-START side, toward the dropdown above).
    let select_at = pages_source
        .find("\"data-setting-id\": \"speedtest-proxy\"")
        .expect("the speed-test select exists");
    let chips_at = pages_source
        .find("proxy-prefix-chips")
        .expect("the chip row exists");
    assert!(select_at < chips_at, "the chips render BELOW the dropdown");
    assert!(css_source.contains("margin-block-start: 8px; }"));

    // ── Item 5: the dashboard's «اسم پراکسی» row ─────────────────────
    // The proxy column's FIRST row carries the chosen (default) prefix's
    // own name, above System proxy; the snapshot reads it straight from
    // the default prefix (empty when none exists).
    assert!(i18n_source.contains("tile_proxy_name: \"Proxy name\","));
    assert!(i18n_source.contains("tile_proxy_name: \"اسم پراکسی\","));
    let name_row_at = pages_source
        .find("EnvValueRow { label: t.tile_proxy_name")
        .expect("the proxy name row exists");
    let system_row_at = pages_source
        .find("EnvValueRow { label: t.tile_system_proxy")
        .expect("the system proxy row exists");
    assert!(
        name_row_at < system_row_at,
        "proxy name sits ABOVE system proxy"
    );
    assert!(environment_source.contains("pub proxy_name: String"));
    assert!(environment_source.contains(
        ".find(|prefix| prefix.is_default)\n        .map(|prefix| prefix.name.trim().to_string())"
    ));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.84: THE PRESETS REACH THE TUI — the terminal frontend joins the
/// GUI's target catalog (the report: «داشبورد رو ما تو gui اپدیت کرده
/// بودیم تا بشه از پریست های مختلف استفاده کنه ولی اینجا نمیشه / توی
/// تنظیمات نمیشه پریست تنظیم کرد … انگار tui داره از کد بک اند نخسه های
/// خیلی قدیمی استفاده میکنه»): the dashboard's two GLOBAL/INSIDE region
/// panels became the GUI's FOUR preset islands (each its own TargetGroup,
/// its selected prefix and its own verdict, 2×2 on wide terminals);
/// `[`/`]` cycle the focused island's prefix through the ONE shared
/// catalog mutation path (mutate → `save_target_catalog` → rebuild →
/// rescan); the Settings Monitoring tab gains the MANAGE ITEMS sub-page
/// (per-group prefixes, item add/edit/delete, prefix add/rename/delete,
/// the live-metric sort with the shipped "fastest" default); the VPN tab's
/// old hostname/port/type compose rows retired for the NetScope
/// proxy-prefix sub-page (add/edit chains, make default, delete — the
/// GUI's own chip rules); and the IP family/DNS host rows left with the
/// GUI's own Monitoring page. The bootstrap loads the catalog exactly like
/// the GUI (`load_target_catalog` → `.providers(base)`), so both frontends
/// read and write the same `target_prefixes.json`.
#[test]
fn v0984_the_presets_reach_the_tui() {
    let tui_app = include_str!("../../netscope-tui/src/app.rs");
    let tui_dashboard = include_str!("../../netscope-tui/src/dashboard.rs");
    let tui_metrics = include_str!("../../netscope-tui/src/metrics.rs");
    let tui_settings = include_str!("../../netscope-tui/src/screens/settings.rs");
    let tui_details = include_str!("../../netscope-tui/src/screens/details.rs");
    let tui_render = include_str!("../../netscope-tui/tests/tui_render.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── 1. The shared catalog is the TUI's provider source ────────────
    assert!(tui_app.contains("paths.load_target_catalog(&base_providers)"));
    assert!(tui_app.contains("target_catalog.providers(&base_providers)"));
    assert!(tui_app.contains("pub target_catalog: TargetCatalog"));
    // The ONE mutation path — the TUI twin of the GUI shell's on_catalog:
    // mutate, persist through the shared writer, rebuild, rescan.
    assert!(tui_app.contains("pub fn apply_catalog_event(&mut self, event: CatalogEvent)"));
    assert!(tui_app.contains("paths.save_target_catalog(&self.target_catalog)"));
    assert!(tui_app.contains("self.schedule.rescan_needed = true;"));

    // ── 2. The four preset islands ─────────────────────────────────────
    assert!(tui_dashboard.contains("pub const PANEL_ORDER: [TargetGroup; 4]"));
    assert!(tui_dashboard.contains("TargetGroup::GlobalNetwork,"));
    assert!(tui_dashboard.contains("TargetGroup::LocalSites,"));
    // The prefix ring keys and the per-group summary.
    assert!(tui_dashboard.contains("DashboardAction::PrevPrefix"));
    assert!(tui_dashboard.contains("TuiKey::Char('[')"));
    assert!(tui_dashboard.contains("TuiKey::Char(']')"));
    assert!(tui_metrics.contains("pub fn group_summary("));
    // The 2×2 grid (networks above, sites below) and the stacked fallback.
    assert!(tui_dashboard.contains("the 2×2 preset grid"));
    assert!(tui_dashboard.contains("the stacked preset panels"));
    // The panel title carries the group + prefix + verdict, and the item
    // count rides the section row (the GUI's "~ 19" convention).
    assert!(tui_dashboard.contains("title.push(group_title(group, t)"));
    assert!(tui_dashboard.contains("prefix_name(dashboard.catalog, group)"));
    assert!(tui_dashboard.contains("\"~ {} \""));
    // Four selections, one per island.
    assert!(tui_app.contains("pub sel: [usize; 4]"));
    assert!(tui_app.contains("pub scroll: [usize; 4]"));

    // ── 3. The Settings sub-pages ─────────────────────────────────────
    // The manage sub-page: group tabs, prefix ring, the item rows in the
    // selected sort, and every mutation through the shared catalog events.
    assert!(tui_settings.contains("pub struct ManageState"));
    assert!(tui_settings.contains("fn render_manage("));
    assert!(tui_settings.contains("fn handle_manage_key("));
    assert!(tui_settings.contains("fn sort_manage_rows("));
    assert!(tui_settings.contains("\"fastest\".to_string(),"));
    assert!(tui_settings.contains("CatalogEvent::AddItem {"));
    assert!(tui_settings.contains("CatalogEvent::RemoveItem {"));
    assert!(tui_settings.contains("CatalogEvent::RenamePrefix {"));
    // The proxy-prefix sub-page: chips, make default, delete, the
    // name → host → port → type chain.
    assert!(tui_settings.contains("fn render_proxy_prefixes("));
    assert!(tui_settings.contains("fn handle_proxy_prefixes_key("));
    assert!(tui_settings.contains("fn apply_px_draft("));
    assert!(tui_settings.contains("state.settings.apply_default_proxy_prefix();"));
    // The retired compose rows: the old ids are GONE from the schema.
    assert!(!tui_settings.contains("SettingId::ProxyHost"));
    assert!(!tui_settings.contains("SettingId::ProxyPort"));
    assert!(!tui_settings.contains("SettingId::ProxyType"));
    assert!(!tui_settings.contains("SettingId::IpFamily"));
    assert!(!tui_settings.contains("SettingId::DnsHost"));

    // ── 4. The details view follows the focused island ────────────────
    assert!(tui_details.contains("crate::dashboard::PANEL_ORDER[focus]"));

    // ── 5. The interaction tests pin the flows ─────────────────────────
    assert!(tui_render.contains("fn the_prefix_ring_switches_the_focused_island_prefix()"));
    assert!(tui_render.contains("fn the_manage_subpage_adds_and_deletes_items()"));
    assert!(tui_render.contains("fn the_proxy_prefix_subpage_saves_defaults_and_deletes()"));
    assert!(tui_render.contains("fn the_prefix_deletion_guard_keeps_the_last_prefix()"));

    // ── 6. The footers document the new keys ───────────────────────────
    assert!(i18n_source.contains(
        "tui_foot_dashboard: \"Tab panels   Up/Down select   Enter details   [ ] prefix"
    ));
    assert!(i18n_source.contains("tui_foot_manage: \"Tab group   [/] prefix"));
    assert!(
        i18n_source
            .contains("tui_foot_proxy_prefixes: \"a add   Enter edit   m make default   x delete")
    );

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.85: THE FULL PAUSE + THE MIRROR ISLANDS' NEW HOME + THE CONFIGS
/// CATCH-UP — the report: «بازم بک tui رو اپدیت کن انگار از بک اند خیلی
/// جاها عقبه هنوز / یه اپدیت کوچیک دیگه میخواد مثلا pause توی منوی
/// اصلی همچی پاز کنه / یا مثلا جا به جا کردن جزیره های میرور های لینوکس
/// به بخش mirros دقیقا مثل gui / جای خالی هم بده به چهارتا جزیره ی
/// دیگه / اپدیتی که دادی که بک اند بعد ۳۰ ثانیه دیگه اپدیت نشه اگه توی
/// یه پیج نبودی هم اضافه کن / speed test هم یه سری باگا داره بگیر مثلا
/// download global از updload gloab پروگرس بارش کوتاه تره یکم / بخش
/// configs هم اپدیت نیست اینم باید اپدیت بشه / موقع copy all زده شد و
/// کپی کرد بهتره نوتفیکیشن بده». The dashboard pause now parks EVERY
/// automatic cadence (scan, environment, traffic — with the resume
/// releasing all three clocks at once through `resume_all_cadences`);
/// the tab-away parking clock joined the TUI through the SAME shared
/// helper the GUI's scheduler uses (`pages::page_alive_within` +
/// `PAGE_PARK_GRACE_SECS`), with the scans gated on Dashboard/Mirrors
/// alive and the environment on Dashboard/Traffic alive; the
/// Linux-mirror islands left the dashboard for the Mirrors page's own
/// island stack (Global/Local duo + Current mirrors + FOUR RESERVED
/// empty slots for the islands still to come); the Configs page caught
/// up with the GUI (the NPV passwords sub-page, the cancel action, the
/// live progress block, the per-file trash, remove-after-converting +
/// the passphrase list riding the scan) and copy-all reports from the
/// completion message; the speed-test bars share one width.
#[test]
fn v0985_the_full_pause_the_mirror_islands_and_the_configs_catch_up() {
    let tui_app = include_str!("../../netscope-tui/src/app.rs");
    let tui_dashboard = include_str!("../../netscope-tui/src/dashboard.rs");
    let tui_mirrors = include_str!("../../netscope-tui/src/screens/mirrors.rs");
    let tui_configs = include_str!("../../netscope-tui/src/screens/configs.rs");
    let tui_speedtest = include_str!("../../netscope-tui/src/screens/speedtest.rs");
    let tui_render = include_str!("../../netscope-tui/tests/tui_render.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── 1. The pause parks EVERYTHING ─────────────────────────────────
    // The resume helper releases all three clocks at once.
    assert!(tui_app.contains("fn resume_all_cadences(schedule: &mut Schedule)"));
    assert!(tui_app.contains("schedule.next_scan_at = Instant::now();\n    schedule.next_env_at = Instant::now();\n    schedule.next_traffic_at = Instant::now();"));
    // Both pause entry points ride it (the shared chord and the
    // dashboard's Space).
    assert_eq!(
        tui_app.matches("resume_all_cadences(&mut state.schedule);").count(),
        2,
        "the shared TogglePause chord and the dashboard's Space both release every cadence"
    );
    // The environment beat is pause-gated in BOTH the due check and the
    // spawn gate; the traffic refresh answers the global pause too.
    assert!(tui_app.contains("(!self.paused && now >= self.schedule.next_env_at)"));
    assert!(tui_app.contains("&& !state.traffic_state.paused\n                    && !state.paused"));

    // ── 2. The 30-second tab-away parking, through the shared helper ──
    assert!(tui_app.contains("pub page_seen: std::collections::HashMap<&'static str, Instant>"));
    assert!(tui_app.contains("sakura_netscope_core::pages::page_alive_within"));
    assert!(tui_app.contains(".mark_page(state.page_id(), Instant::now());"));
    // The viewers match the GUI's own rule: scans feed the Dashboard AND
    // the Mirrors rows; the environment feeds the Dashboard and Traffic
    // Watch; the traffic cadence runs while its page is alive.
    assert!(tui_app.contains("page_alive(\"dashboard\", now) || state.schedule.page_alive(\"mirrors\", now)"));
    assert!(tui_app.contains("page_alive(\"dashboard\", now) || state.schedule.page_alive(\"traffic\", now)"));
    assert!(tui_app.contains("state.schedule.page_alive(\"traffic\", Instant::now())"));

    // ── 3. The mirror islands moved to the Mirrors page ──────────────
    // The dashboard no longer paints them — `mirror_island` renders them
    // for the Mirrors screen through the shared provider-row system.
    // v0.9.91: the signature gained the row cap (a short terminal trims
    // the mirror list, never the page's closing edges).
    assert!(tui_dashboard.contains("pub(crate) fn mirror_island("));
    assert!(tui_dashboard.contains("    row_cap: usize,"));
    assert!(tui_dashboard.contains("let body_cap = row_cap.saturating_sub(2);"));
    assert!(!tui_dashboard.contains("match mirror_mode"));
    assert!(tui_dashboard.contains("the Linux-mirror boxes LEFT the dashboard"));
    assert!(tui_mirrors.contains("crate::dashboard::mirror_island(&dashboard, Region::Global, wl, duo_cap)"));
    assert!(tui_mirrors.contains("crate::dashboard::mirror_island(&dashboard, Region::Inside, wr, duo_cap)"));
    // The GUI's own island captions and the empty-state words.
    assert!(tui_dashboard.contains("t.global_mirrors"));
    assert!(tui_dashboard.contains("t.local_mirrors"));
    assert!(tui_dashboard.contains("t.scanning_disabled"));
    // The four reserved empty slots shipped with v0.9.85 and RETIRED with
    // v0.9.87 (the report: the extra lines are good for nothing).
    assert!(!tui_mirrors.contains("fn reserved_island("));
    assert!(!tui_mirrors.contains("fn join_four("));
    // The Current-mirrors island carries the identity + the page scroll.
    assert!(tui_mirrors.contains("t.current_mirrors"));
    assert!(tui_mirrors.contains("the PAGE scroll"));

    // ── 4. The Configs catch-up ──────────────────────────────────────
    // The passwords sub-page: the list, the two-field add chain, the
    // icon ring on [/], the remove action, the owner-only persistence.
    assert!(tui_configs.contains("pub struct PasswordDraft"));
    assert!(tui_configs.contains("fn render_passwords("));
    assert!(tui_configs.contains("fn handle_passwords_key("));
    assert!(tui_configs.contains("fn persist_passwords("));
    assert!(tui_configs.contains("paths.save_npv_passphrases(&state.configs.passwords);"));
    assert!(tui_configs.contains("TuiKey::Char('[') | TuiKey::Char(']')"));
    // The cancel action rides the busy row and flips the flag directly.
    assert!(tui_configs.contains("t.configs_cancel"));
    assert!(tui_configs.contains("flag.store(true, std::sync::atomic::Ordering::Relaxed);"));
    // The live progress block: current directory, counts, the passphrase
    // trial line — through the shared helper.
    assert!(tui_configs.contains("t.configs_current_dir"));
    assert!(tui_configs.contains("t.configs_passphrase_progress("));
    // The scan carries the GUI's own semantics: cancel + progress +
    // remove-after-converting + the passphrase list.
    assert!(tui_app.contains("new_progress_handle()"));
    assert!(tui_app.contains("remove_after_converting: remove_after,"));
    assert!(tui_app.contains("passphrases: &passphrases,"));
    assert!(tui_app.contains("fn wait_for_cancel("));
    assert!(tui_app.contains("tokio::select! {\n                        outcome = fetch => outcome,"));
    // The status words match the GUI's own outcomes.
    assert!(tui_app.contains("t.configs_cancelled.to_string()"));
    assert!(tui_app.contains("t.configs_none_found.to_string()"));
    assert!(tui_app.contains("t.configs_partial.to_string()"));
    assert!(tui_app.contains("t.configs_success.to_string()"));
    // The per-file trash and the copy-all completion note.
    assert!(tui_configs.contains("pub struct ConfigFileRow"));
    assert!(tui_configs.contains("CoreMsg::RunConfigsTrashFile(index)"));
    assert!(tui_app.contains("CoreMsg::RunConfigsCopyAll"));
    assert!(tui_app.contains("CoreMsg::ConfigsCopyDone(Ok(count)) => {"));
    assert!(tui_app.contains("CoreMsg::ConfigsPasswordsLoaded"));

    // ── 5. The speed-test bar pair ───────────────────────────────────
    assert!(tui_speedtest.contains("let label_col = transfer_labels"));
    assert!(tui_speedtest.contains(".max()\n        .unwrap_or(9);"));

    // ── 6. The footers and the interaction batteries ─────────────────
    assert!(i18n_source.contains(
        "tui_foot_configs_passwords: \"a add   Enter save   [/] icon   d remove   Esc back\""
    ));
    assert!(i18n_source.contains("tui_foot_configs_full: \"Tab area"));
    assert!(tui_render.contains("fn the_pause_parks_every_automatic_cadence()"));
    assert!(tui_render.contains("fn the_tab_away_parking_gates_the_due_jobs()"));
    assert!(tui_render.contains("fn the_mirrors_viewer_keeps_the_scan_cadence_alive()"));
    assert!(tui_render.contains("fn mirrors_screen_renders_the_island_stack_with_reserved_slots()"));
    assert!(tui_render.contains("fn mirrors_screen_scrolls_only_the_list_and_keeps_the_slots_anchored()"));
    assert!(tui_render.contains("fn the_configs_passwords_subpage_adds_and_removes_passphrases()"));
    assert!(tui_render.contains("fn the_configs_action_row_grows_a_cancel_while_busy()"));
    assert!(tui_render.contains("fn the_configs_file_delete_trashes_only_kept_conversions()"));
    assert!(tui_render.contains("fn the_configs_tab_ring_walks_the_three_focus_areas()"));
    assert!(tui_render.contains("fn the_speedtest_download_and_upload_bars_share_one_width()"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.86: the update popup, the paused islands, the env-row fixes, the
/// configs islands, the two-column mirrors list, the content-only scroll
/// and the copy-all notification.
#[test]
fn v0986_the_update_popup_the_paused_islands_and_the_configs_islands() {
    let tui_update = include_str!("../../netscope-tui/src/screens/update.rs");
    let tui_app = include_str!("../../netscope-tui/src/app.rs");
    let tui_dashboard = include_str!("../../netscope-tui/src/dashboard.rs");
    let tui_mirrors = include_str!("../../netscope-tui/src/screens/mirrors.rs");
    let tui_configs = include_str!("../../netscope-tui/src/screens/configs.rs");
    let tui_render = include_str!("../../netscope-tui/tests/tui_render.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let environment_source = include_str!("../src/services/environment.rs");
    let sound_source = include_str!("../src/services/sound.rs");

    // ── 1. The update-center popup (the GUI dialog's terminal twin) ─────
    // The startup local offer with the BUNDLED changelog's patch list, the
    // scheduled check's Available view, the manual Checking phase, the
    // download/install flight and the done/failed notes — every phase, one
    // centered modal over the live screen.
    assert!(tui_update.contains("pub enum UpdatePopupPhase"));
    for phase in [
        "Hidden,",
        "Checking,",
        "Available,",
        "Offer,",
        "Busy,",
        "Downloading {",
        "Installing,",
        "Done(String),",
        "Failed(String),",
    ] {
        assert!(tui_update.contains(phase), "the {phase} phase exists");
    }
    // The patch list: the LOCAL offer cuts from the bundled changelog, the
    // REMOTE release filters its body by the interface language — the same
    // two cuts the GUI popup shows.
    assert!(tui_update.contains("update_notes_between"));
    assert!(tui_update.contains("lines_for_language"));
    // The startup discovery opens the offer, exactly like the GUI's mount
    // hook; the scheduled check claims the popup only when it is hidden.
    assert!(tui_app.contains("updater::find_update_plan()"));
    assert!(tui_app.contains("CoreMsg::UpdatePlanDiscovered"));
    assert!(tui_app.contains("if !state.update.phase.open() {"));
    // The modal gate: while a phase is open every plain key routes to the
    // popup — v0.9.87 renders it as its OWN DEDICATED PAGE (the overlay
    // retired).
    assert!(tui_app.contains("state.update.phase.open() {"));
    assert!(tui_app.contains("screens::update::render_page(self"));
    assert!(tui_app.contains("CoreMsg::RunUpdateLocalInstall"));
    // The popup interaction battery holds the keys.
    assert!(tui_render.contains("fn the_update_popup_offers_the_local_plan_with_the_bundled_patch_list()"));
    assert!(tui_render.contains("fn the_update_popup_keys_accept_and_decline_the_offer()"));
    assert!(tui_render.contains("fn the_update_popup_is_modal_while_open()"));

    // ── 2. The paused islands (the GUI's frozen monitor) ───────────────
    assert!(tui_dashboard.contains("t.tui_paused.to_string()"));
    assert!(tui_dashboard.contains("fn a_paused_dashboard_freezes_every_island_at_paused()"));

    // ── 3. The environment rows (the "messed-up info" report) ─────────
    // v0.9.88: the egress rows show ONLY the city — the long address
    // text retired with the report's «فقط شهر رو نشون بده» ask; the bare
    // address stays the fallback while the lookup knows nothing.
    // ipapi.co's `country_name` spelling joins the aliases; ipinfo.io's
    // ISO CODE no longer poses as a country name.
    assert!(tui_dashboard.contains("return location.to_string();"));
    assert!(environment_source.contains("alias = \"country_name\""));
    assert!(environment_source.contains("name.len() == 2"));
    // The proxy column carries the chosen prefix's NAME (the GUI's own
    // first row) and the NetScope pair matches the GUI's labels.
    assert!(tui_dashboard.contains("t.tile_proxy_name"));
    assert!(tui_dashboard.contains("t.tile_proxy_status"));
    assert!(tui_dashboard.contains("fn egress_rows_show_only_the_location()"));

    // ── 4. The configs islands (the redesign) ──────────────────────────
    // tools (small, left), outputs (the big right island whose title
    // carries the live count) and stats directly below it — plus the NPV
    // extras the GUI rows show (the unlock label and the author line).
    assert!(tui_configs.contains("fn outputs_title"));
    assert!(tui_configs.contains("~ empty"));
    assert!(tui_configs.contains("links\""));
    assert!(tui_configs.contains("unlocked_with"));
    assert!(tui_configs.contains("file.author"));
    assert!(tui_configs.contains("NpvsAuthorInfo"));
    assert!(tui_render.contains("fn configs_page_renders_the_three_islands_with_the_live_count()"));

    // ── 5. The compact one-line mirrors rows + the content-only scroll
    // (re-cut v0.9.91 round two: the two-column pairs retired — every
    // entry rides ONE row, `family · state ms ~ url`).
    assert!(tui_mirrors.contains("fn entry_rows("));
    assert!(tui_mirrors.contains("let one_line = format!(\"{family} · {state}{timing} ~ {url}\");"));
    assert!(tui_mirrors.contains("fn clamp_offset"));
    assert!(tui_render.contains("fn the_mirrors_current_list_renders_one_compact_row_per_entry()"));
    assert!(tui_render.contains("fn mirrors_screen_scrolls_only_the_list_and_keeps_the_slots_anchored()"));

    // ── 6. The copy-all notification ───────────────────────────────────
    // The finished clipboard run speaks through the shared announce bridge
    // (the completion sound or the notify-send toast) with its own event.
    assert!(tui_app.contains("SoundEvent::CopyDone"));
    assert!(sound_source.contains("Self::CopyDone => \"complete-copy\""));
    assert!(i18n_source.contains("sound_notify_copy: \"The links were copied to the clipboard\""));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.87: the map at the TOP with the active-page braces, the mirrors
/// status island, the configs three-column layout and the update center's
/// own page.
#[test]
fn v0987_the_top_map_the_mirrors_status_island_and_the_update_page() {
    let tui_screens = include_str!("../../netscope-tui/src/screens/mod.rs");
    let tui_dashboard = include_str!("../../netscope-tui/src/dashboard.rs");
    let tui_mirrors = include_str!("../../netscope-tui/src/screens/mirrors.rs");
    let tui_configs = include_str!("../../netscope-tui/src/screens/configs.rs");
    let tui_update = include_str!("../../netscope-tui/src/screens/update.rs");
    let tui_app = include_str!("../../netscope-tui/src/app.rs");
    let tui_render = include_str!("../../netscope-tui/tests/tui_render.rs");

    // 1. The navigation map at the TOP with the active-page braces:
    // the map opens every frame; the page names carry the theme's LABEL
    // colour apart from the gray contextual rows; the ACTIVE page's name
    // wears braces in the strong accent. v0.9.88 moved the map into its
    // own island (see the v0988 test) — the braces, the page registry and
    // the shared twins stayed.
    assert!(tui_screens.contains("pub fn nav_shortcut_rows("));
    assert!(tui_screens.contains("fn screen_page(screen: Screen)"));
    assert!(tui_screens.contains("format!(\"{{{}}}\", t.tui_nav_find)"));
    assert!(tui_screens.contains("the persistent navigation map OPENS the frame"));
    // Every generic frame opens with the map and closes with the
    // contextual row; the map leads the dashboard and the custom-frame
    // screens too.
    assert!(tui_screens.contains("let mut with_nav = nav;"));
    assert!(tui_dashboard.contains("fn shortcut_rows(dashboard: &Dashboard)"));
    assert!(tui_mirrors.contains("let mut page: Vec<Ln> = nav;"));
    assert!(tui_configs.contains("let mut out: Vec<Ln> = nav;"));

    // 2. The mirrors page rework: the reserved empty slots retired; the
    // last-tested stamp and the scan note moved into their OWN island
    // below the Current-mirrors island; the title carries the GUI's own
    // `~` join with the themed distro name.
    assert!(!tui_mirrors.contains("fn reserved_island("));
    // v0.9.91 round two re-cut: the scan-status island retired whole
    // («متن های اشغال اضافه به درد نمیخوره») — the stamp and the note
    // left the page.
    assert!(!tui_mirrors.contains("fn scan_status_rows("));
    assert!(!tui_mirrors.contains("fn scan_status_height("));
    assert!(!tui_mirrors.contains("t.last_tested_note("));
    assert!(tui_mirrors.contains("title.push(\" ~\", Style::new().fg(theme.gray));"));
    assert!(tui_mirrors.contains("theme.bold(theme.rose),"));
    assert!(tui_render.contains("fn mirrors_screen_renders_the_island_stack_with_reserved_slots()"));

    // 3. The configs islands — v0.9.88 rearranged the same three into
    // the grid (tools + stats share the top row, outputs spans below;
    // see the v0988 test); the outputs title's live count, the stacked
    // stats and the NPV extras stayed.
    assert!(tui_configs.contains("fn outputs_title"));
    assert!(tui_configs.contains("~ empty"));
    assert!(tui_configs.contains("links\""));
    assert!(tui_configs.contains("unlocked_with"));
    assert!(tui_configs.contains("file.author"));
    assert!(tui_configs.contains("NpvsAuthorInfo"));
    assert!(tui_render.contains("fn configs_page_renders_the_three_islands_with_the_live_count()"));

    // 4. The update center's OWN PAGE: the popup overlay retired — an
    // open phase renders as a dedicated, centered page under the map
    // row, with a bigger card.
    assert!(tui_update.contains("pub fn render_page("));
    assert!(!tui_update.contains("pub fn overlay("));
    assert!(tui_update.contains("const NOTES_WINDOW: usize = 8;"));
    assert!(tui_update.contains(".min(92).max(40)"));
    assert!(tui_app.contains("screens::update::render_page(self"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.88: the global-shortcuts ISLAND (its own title, the centered
/// content, the find chord at the END, the abbreviation ladder), the
/// location-only egress rows in both frontends, the configs grid
/// (tools + stats on top, outputs below), the uninstall backup option
/// and the short-terminal crash fixes.
#[test]
fn v0988_the_global_shortcuts_island_and_the_location_only_rows() {
    let tui_screens = include_str!("../../netscope-tui/src/screens/mod.rs");
    let tui_dashboard = include_str!("../../netscope-tui/src/dashboard.rs");
    let tui_configs = include_str!("../../netscope-tui/src/screens/configs.rs");
    let tui_app = include_str!("../../netscope-tui/src/app.rs");
    let tui_speedtest = include_str!("../../netscope-tui/src/screens/speedtest.rs");
    let tui_traffic = include_str!("../../netscope-tui/src/screens/traffic.rs");
    let gui_pages = include_str!("../../netscope-gui/src/ui/pages.rs");
    let i18n_source = include_str!("../src/i18n.rs");
    let cleaner_source = include_str!("../src/services/cleaner.rs");

    // ── 1. The global-shortcuts island ───────────────────────────────
    // The map lives in its OWN island (titled `tabs` since v0.9.89), the
    // content row CENTERED inside, the find chord at the END, and the
    // page names abbreviate at small widths so every destination stays
    // visible.
    assert!(tui_screens.contains("pub const NAV_ISLAND_ROWS: usize = 3;"));
    assert!(tui_screens.contains("t.tui_nav_tabs"));
    assert!(i18n_source.contains("tui_nav_tabs: \"tabs\""));
    assert!(i18n_source.contains("tui_nav_dash: \"dash\""));
    // The find chord closes the row; the destinations lead.
    assert!(tui_screens.contains("the find chord rides the END"));
    // The abbreviation ladder picks the level that keeps MORE
    // destinations visible.
    assert!(tui_screens.contains("if short.take > full.take {"));
    assert!(tui_screens.contains("fn nav_page_token("));
    // The content row centers inside the island.
    assert!(tui_screens.contains("content.gap(inner.saturating_sub(candidate.width()) / 2, None);"));

    // ── 2. The location-only egress rows (both frontends) ──────────
    // TUI: the city alone; the address is the fallback. GUI: one row per
    // egress through the shared location_or_ip helper.
    assert!(tui_dashboard.contains("fn egress_rows_show_only_the_location()"));
    assert!(gui_pages.contains("fn location_or_ip(ip: &str, location: &str) -> String {"));
    assert!(gui_pages.contains("location_or_ip(&environment.public_ip, &environment.public_location)"));
    assert!(!gui_pages.contains("tile_public_location, value: environment.public_location"));

    // ── 3. The configs grid ────────────────────────────────────────
    // tools (small, top-left) + stats + progress share the top row
    // (v0.9.89 halved the stats island for the progress island); the
    // outputs island spans the whole width below all three.
    assert!(tui_configs.contains("let tools_w = (cols * 24 / 100).clamp(26, 34);"));
    assert!(tui_configs.contains("fn island_geometry("));
    // v0.9.91 round two: TWO columns at most — the pair joins, the
    // progress island spans the full width below.
    assert!(tui_configs.contains("join_rows(&tools, &stats)"));
    assert!(!tui_configs.contains("fn join_columns"));

    // ── 4. The uninstall backup option (the GUI's v0.9.80 twin) ────
    // `b` flips the switch; the run rides the shared backend's
    // backup-aware removal; the note reports both counts. v0.9.93: the
    // switch lives on the dedicated UNINSTALL page (the About sub-tab
    // retired) and the run carries the page's own per-item selection.
    let tui_uninstall_v0988 = include_str!("../../netscope-tui/src/screens/uninstall.rs");
    assert!(tui_uninstall_v0988.contains("pub backup: bool,"));
    assert!(tui_uninstall_v0988.contains("CoreMsg::RunUninstall(ids, backup)"));
    assert!(cleaner_source.contains("pub async fn remove_cleanup_items_with_backup("));
    assert!(tui_app.contains("remove_cleanup_items_with_backup("));
    assert!(tui_app.contains("t.uninstall_backup_note(backed_up.len())"));

    // ── 5. The short-terminal crash + scroll fixes ─────────────────
    // The island's chrome took two rows: a two-arg clamp would panic on
    // short terminals, so both screens floor first and cap second; the
    // endpoint list's raw scroll clamps to the list it shows.
    // v0.9.91 re-cut: the traffic page's height math moved into its
    // shared `page_geometry` (the presets/provider islands joined the
    // budget); the floor-first rule lives on there as `TABLE_MIN`.
    assert!(tui_speedtest.contains(".max(8).min(total_h.saturating_sub(10))"));
    assert!(tui_traffic.contains("const TABLE_MIN: usize = 6;"));
    // v0.9.92 re-cut: the search island left the budget too — the table
    // owns everything the preset island leaves (the `/` page took the
    // search; see the v0992 battery).
    assert!(tui_traffic.contains("pub fn table_rows_visible("));
    assert!(tui_speedtest.contains("(state.speed_state.endpoint_scroll + 1).min(max)"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.89: the per-page shortcut ISLANDS (the chord family leading the
/// tab row, the `tabs` rename, every screen's own one-line island), the
/// `Network environment` main-box title, and the Configs progress
/// island (two-column tools/stats, the halved stats island, the GUI's
/// busy island with the animated spinner and the fetch bar).
#[test]
fn v0989_the_per_page_shortcut_islands_and_the_configs_progress() {
    let tui_screens = include_str!("../../netscope-tui/src/screens/mod.rs");
    let tui_dashboard = include_str!("../../netscope-tui/src/dashboard.rs");
    let tui_configs = include_str!("../../netscope-tui/src/screens/configs.rs");
    let tui_app = include_str!("../../netscope-tui/src/app.rs");
    let tui_mirrors = include_str!("../../netscope-tui/src/screens/mirrors.rs");
    let tui_speedtest = include_str!("../../netscope-tui/src/screens/speedtest.rs");
    let tui_ssh = include_str!("../../netscope-tui/src/screens/ssh.rs");
    let tui_traffic = include_str!("../../netscope-tui/src/screens/traffic.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── 1. The chord family LEADS the tab row ───────────────────────
    // `CTRL + 1 dashboard ~ 2 mirrors ~ … ~ f find` — one CTRL for the
    // whole row, the `~` separator, the find chord closing.
    assert!(tui_screens.contains("pieces.push((\"CTRL + \".to_string(), NavKind::Accent));"));
    assert!(tui_screens.contains("pieces.push((\" ~ \".to_string(), NavKind::Muted));"));
    assert!(tui_screens.contains("pieces.push((\"f\".to_string(), NavKind::Accent));"));
    // The i18n rename: `tabs`, both languages.
    assert!(i18n_source.contains("tui_nav_tabs: \"tabs\""));
    assert!(i18n_source.contains("tui_nav_tabs: \"تب‌ها\""));

    // ── 2. Every page's OWN shortcut island ────────────────────────
    // The shared builder: a titled, content-hugging, centered island of
    // ONE line — trailing pairs give way behind the ellipsis, exactly
    // like the tabs map's ladder.
    assert!(tui_screens.contains("pub const FOOT_ISLAND_ROWS: usize = 3;"));
    assert!(tui_screens.contains("pub fn foot_island("));
    assert!(tui_screens.contains("fn foot_items(foot: &str) -> Vec<FootItem> {"));
    assert!(tui_screens.contains("fn is_key_token(token: &str) -> bool {"));
    // The chords carry the theme accent, the action words the label.
    assert!(tui_screens.contains("content.push(&item.chord, theme.bold(theme.pink));"));
    assert!(tui_screens.contains("content.push(&item.desc, Style::new().fg(theme.cyan));"));
    // The frame closes with the island in BOTH generic draw paths.
    assert!(tui_screens.contains("out.extend(foot_block);"));
    // The custom screens ride the SAME island — mirrors, speedtest, ssh
    // and traffic all build it through the shared helper.
    assert!(tui_mirrors.contains("super::foot_island("));
    assert!(tui_speedtest.contains("super::foot_island("));
    assert!(tui_ssh.contains("super::foot_island("));
    assert!(tui_traffic.contains("super::foot_island("));
    // The dashboard's own island too.
    assert!(tui_dashboard.contains("crate::screens::foot_island("));

    // ── 3. The `Network environment` main-box title ────────────────
    // The GUI's own island name replaces the brand on the dashboard's
    // status title (the brand keeps the About page).
    assert!(tui_dashboard.contains("t.network_environment), Style::new())"));
    assert!(tui_dashboard.contains("fn main_title(dashboard: &Dashboard"));

    // ── 4. The Configs trio + the progress island ──────────────────
    // The top row carries tools | stats (two columns both) | progress;
    // the outputs island spans below. The progress island is the GUI's
    // busy island: the animated spinner, the ready face, the scan facts
    // and the fetch bar with live processed-of-total numbers.
    assert!(tui_configs.contains("const WIDE_GRID_COLS: usize = 96;"));
    assert!(tui_configs.contains("fn progress_body("));
    assert!(tui_configs.contains("fn spinner_frame(g: &Glyphs, phase: u8) -> &'static str {"));
    assert!(tui_configs.contains("t.configs_progress,"));
    // v0.9.91: the ready face moved into the island's TITLE
    // (`Progress ✿ Ready`) — the bare body row retired.
    assert!(tui_configs.contains("fn progress_title("));
    assert!(tui_configs.contains("g.bar_full.repeat(filled)"));
    assert!(tui_configs.contains("t.tui_progress_counts"));
    // The tools body stays TWO-COLUMN; v0.9.93 the stats island's counters
    // lay on the ROW-FIRST ladder (two rows when the island has room, more
    // rows as it narrows).
    assert!(tui_configs.contains("(0..labels.len()).step_by(2)"));
    assert!(tui_configs.contains("let columns = items.len().div_ceil(target_rows);"));
    // The 250 ms tick animates the spinner while work runs; the fetch
    // posts its live progress.
    assert!(tui_app.contains("state.configs.spinner = state.configs.spinner.wrapping_add(1);"));
    assert!(tui_app.contains("CoreMsg::ConfigsFetchProgress { done, total, failed }"));
    // The compact counters are localized through the catalogue.
    // v0.9.93: the fail cell retired into the outcome pair under the bar.
    assert!(i18n_source.contains("tui_progress_counts: \"dirs {} · files {} · conv {}\""));
    assert!(i18n_source.contains("tui_progress_outcome: \"failed {} ~ succeeded {}\""));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.91: the sandwich rule + the tab-shortcuts island + the Configs
/// trio rework — the full-width twin foot island titled `tab shortcuts`,
/// every page's content closing above it at every size, the stats
/// island's three columns, the progress island's state-carrying title,
/// and the retired bare `fetching/scanning` notes.
#[test]
fn v0990_the_sandwich_rule_and_the_tab_shortcuts_island() {
    let tui_screens = include_str!("../../netscope-tui/src/screens/mod.rs");
    let tui_dashboard = include_str!("../../netscope-tui/src/dashboard.rs");
    let tui_configs = include_str!("../../netscope-tui/src/screens/configs.rs");
    let tui_app = include_str!("../../netscope-tui/src/app.rs");
    let tui_mirrors = include_str!("../../netscope-tui/src/screens/mirrors.rs");
    let tui_ssh = include_str!("../../netscope-tui/src/screens/ssh.rs");
    let tui_settings = include_str!("../../netscope-tui/src/screens/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── 1. The foot island is the tabs island's full-width twin ─────
    // ONE fixed size (the terminal's width — never a hug of its
    // content), titled `tab shortcuts`, the pairs centered inside.
    assert!(i18n_source.contains("tui_tab_shortcuts: \"tab shortcuts\""));
    assert!(i18n_source.contains("tui_tab_shortcuts: \"شورتکات همین تب\""));
    assert!(tui_screens.contains("title.push(t.tui_tab_shortcuts, theme.bold(theme.pink));"));
    assert!(tui_screens.contains("let w = cols.max(40);"));
    assert!(!tui_screens.contains("fn foot_title("));

    // ── 2. The sandwich rule in the generic draw path ───────────────
    // The main frame's body budget reserves its own closing edge, the
    // islands cap to what the page holds, and the centered layout pads
    // its slack BELOW the content so the foot island owns the last rows.
    // v0.9.91 re-cut: the islands touch edge-to-edge now (the dashboard's
    // own spacing — no blank separator rows), so the budget reserves
    // just each island's own chrome (`* 2`).
    assert!(tui_screens.contains("let body_total = rows.saturating_sub(frame_len + 2 + islands.len() * 2);"));
    assert!(tui_screens.contains("if !full && frame_len + centered_boxh > rows {"));
    assert!(tui_screens.contains("let top = rows.saturating_sub(frame_len + boxh) / 2;"));
    assert!(tui_screens.contains("while out.len() < rows.saturating_sub(foot_block.len()) {"));

    // ── 3. The dashboard's own sandwich budget ──────────────────────
    // The environment box gives ground FIRST; the four preset panels
    // keep a 2-row floor each; the final clamp comes before the foot.
    assert!(tui_dashboard.contains("let panels_min = if cols >= 98 { 2 * 2 } else { 4 * 2 };"));
    assert!(tui_dashboard.contains("out.truncate(rows.saturating_sub(foot_rows));"));
    assert!(tui_dashboard.contains("let body_cap = compact_height.saturating_sub(2);"));

    // ── 4. The custom screens clamp before the foot island ─────────
    assert!(tui_ssh.contains("out.truncate(rows.saturating_sub(foot_block.len()));"));
    assert!(tui_mirrors.contains(".div_ceil(2)"));
    assert!(tui_mirrors.contains("let body_h = rows"));
    assert!(tui_mirrors.contains(".max(1);"));

    // ── 5. The Configs trio rework ──────────────────────────────────
    // The progress island's TITLE carries the state (Ready / Finished /
    // Scanning… / Fetching…) — the bare body rows and tools notes
    // retired; the stats island rides THREE columns; the bar centers.
    assert!(tui_configs.contains("fn progress_title("));
    assert!(tui_configs.contains("t.configs_finished"));
    assert!(tui_configs.contains("t.configs_scanning_short"));
    assert!(tui_configs.contains("t.configs_fetching_short"));
    assert!(tui_configs.contains("bar.gap(lead, None);"));
    // v0.9.93 re-cut: the stats counters lay TWO ROWS when there is room —
    // the row count only grows as the island narrows.
    assert!(tui_configs.contains("let columns = items.len().div_ceil(target_rows);"));
    // v0.9.91 round two → v0.9.92 re-cut: the TRIO row — tools, stats
    // and progress SIDE BY SIDE (the full-width progress island below
    // the pair retired), the stats spread and the bar clamp live on.
    assert!(tui_configs.contains("let progress_w = (remaining * 34 / 100).clamp(26, 44);"));
    assert!(tui_configs.contains("let stats_w = remaining.saturating_sub(progress_w).max(24);"));
    assert!(tui_configs.contains(".clamp(8, 48)"));
    assert!(tui_configs.contains(".clamp(base_gap, 8)"));
    // The progress island rides the narrow page ALWAYS.
    assert!(tui_configs.contains("if progress_h >= 2 {"));
    assert!(!tui_configs.contains("let busy = c.busy || c.fetching;"));
    // The bare notes retired from the tools island.
    assert!(!tui_configs.contains("scanning configured folders"));
    assert!(!tui_configs.contains("fetching saved remote sources"));
    // The finished flag arms the title.
    assert!(tui_app.contains("state.configs.done = true;"));
    assert!(tui_app.contains("state.configs.done = false;"));
    // The words live in the catalogue, both languages.
    assert!(i18n_source.contains("configs_finished: \"Finished\""));
    assert!(i18n_source.contains("configs_finished: \"تمام شد\""));
    assert!(i18n_source.contains("configs_scanning_short: \"Scanning…\""));
    assert!(i18n_source.contains("configs_fetching_short: \"Fetching…\""));

    // ── 6. The settings window reserves both islands' chrome ───────
    assert!(tui_settings.contains(
        "nav_row_count(cols, t) + crate::screens::FOOT_ISLAND_ROWS"
    ));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.91: the traffic page's full catch-up (the `~`-joined counts
/// line with the braced active filter, the alphabetical table with the
/// aligned columns, the preset island, the Enter detail page, the
/// two-row provider summary) + the mirrors `family ~ URL` rows with the
/// flatpak user+system remotes + the dashboard's edge-to-edge island
/// spacing everywhere.
#[test]
fn v0991_the_traffic_rebuild_and_the_family_tagged_mirrors() {
    let tui_traffic = include_str!("../../netscope-tui/src/screens/traffic.rs");
    let tui_mirrors = include_str!("../../netscope-tui/src/screens/mirrors.rs");
    let tui_app = include_str!("../../netscope-tui/src/app.rs");
    let tui_configs = include_str!("../../netscope-tui/src/screens/configs.rs");
    let core_mirrors = include_str!("../src/services/system_mirrors.rs");
    let gui_pages = include_str!("../../netscope-gui/src/ui/pages.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── 1. The counts line: the report's own format ─────────────────
    // `ALL · 364 ~ PROXY · 0 ~ … ~ {DIRECT · 365} ~ paused` — the
    // active filter braced, ` ~ ` joins, the lowercase pause word.
    assert!(i18n_source.contains("self.tui_paused.to_lowercase()"));
    assert!(i18n_source.contains("parts.join(\" ~ \")"));
    // v0.9.91 round two → v0.9.92 re-cut: the counts line moved INTO
    // the table island's HEADER (the box title — the plain `traffic`
    // word retired); the pairs come from the catalogue's shared helper
    // and the segments style per pair (the braced active one).
    assert!(i18n_source.contains("pub fn traffic_counts_pairs("));
    assert!(tui_traffic.contains("t.traffic_counts_pairs("));
    assert!(tui_traffic.contains("fn counts_title("));
    assert!(!tui_traffic.contains("format!(\"[{label}]\")"));

    // ── 2. The table: alphabetical order, aligned columns, one-row
    // chips + search, the applied prefix's structured filter.
    assert!(tui_traffic.contains(".cmp(&b.process.to_lowercase())"));
    assert!(tui_traffic.contains("format!(\"{process:<pw$}\")"));
    // The header carries the data rows' mark+space prefix, so every
    // separator sits in the same column.
    assert!(tui_traffic.contains("header.push(\"  \", Style::new());"));
    // The column budget owns the mark and the separators.
    assert!(tui_traffic
        .contains("let avail = inner.saturating_sub(2 + columns_n.saturating_sub(1));"));
    // v0.9.91 round two: the corner field retired — the search bar
    // lived in its own small island below the table. v0.9.92 re-cut:
    // the island retired whole too — `/` opens the find-like SEARCH
    // PAGE (the v0992 battery pins it).
    assert!(!tui_traffic.contains("fn search_island_rows("));
    // The applied prefix rides the shared filter pipeline.
    assert!(tui_traffic.contains("Some(prefix) => prefix.matches_connection(connection),"));

    // ── 3. The preset island + the editor chain + persistence ───────
    assert!(tui_traffic.contains("pub prefixes: Vec<TrafficPrefix>,"));
    assert!(tui_traffic.contains("pub prefix_applied: Option<usize>,"));
    assert!(tui_traffic.contains("pub struct PrefixEdit {"));
    assert!(tui_traffic.contains("prefix.normalise();"));
    assert!(tui_traffic.contains("paths.save_traffic_prefixes(&state.traffic_state.prefixes);"));
    assert!(tui_app.contains("paths.load_traffic_prefixes().unwrap_or_default()"));

    // ── 4. The detail page: Enter opens it, the two-column kv body,
    // the environment island's own style, Esc/Enter back.
    assert!(tui_traffic.contains("pub detail: bool,"));
    assert!(tui_traffic.contains("fn render_detail_page("));
    assert!(tui_traffic.contains("TuiKey::Esc | TuiKey::Enter | TuiKey::Char('v') | TuiKey::Char('V') => {"));
    assert!(tui_traffic.contains("use crate::line::{Ln, box_bottom, box_row, box_top, hline, kv};")
        || tui_traffic.contains("hline, kv}"));
    // The old bottom Info island is gone.
    assert!(!tui_traffic.contains("t.configs_info"));
    assert!(!tui_traffic.contains("tui_foot_traffic: \"←/→ filter"));

    // ── 5. v0.9.91 round two: the provider island RETIRED whole
    // («جزیرش رو کامل پاک میکنی») — the providers live on the detail
    // page and in the GUI. v0.9.92 re-cut: the search island followed
    // it — the `/` page owns the search now (the v0992 battery).
    assert!(!tui_traffic.contains("head.push(&provider.process"));
    assert!(!tui_traffic.contains("t.traffic_provider_detail(provider)"));
    assert!(tui_traffic.contains("const TABLE_MIN: usize = 6;"));
    assert!(!tui_traffic.contains("const SEARCH_ISLAND_ROWS: usize = 3;"));

    // ── 6. The mirrors `family ~ URL` rows + flatpak ────────────────
    // The verdict row dropped the repeated source label; the family and
    // the URL ride their own row, joined with the GUI's own `~`.
    assert!(!tui_mirrors.contains("format!(\" {:<13} \", entry.source)"));
    assert!(tui_mirrors.contains(".split(':')"));
    assert!(tui_mirrors.contains("row.push(&family, theme.bold(theme.rose));"));
    assert!(tui_mirrors.contains("row.push(\" ~ \", Style::new().fg(theme.gray));"));
    // The untested rows carry no bare `-- ms --` tail.
    assert!(tui_mirrors.contains("if entry.ms != \"--\" {"));
    // Both flatpak installations are queried — the per-user flathub
    // never showed up before (flatpak defaults to system only).
    assert!(core_mirrors.contains("for installation in [\"--system\", \"--user\"] {"));
    assert!(!core_mirrors.contains("\"--show-details\""));
    // The GUI card carries the family chip and the visible URL.
    assert!(gui_pages.contains("span { class: \"provider-family\", \"{family}\" }"));
    assert!(gui_pages.contains("div { class: \"provider-url\", \"{visible_url}\" }"));

    // ── 7. The dashboard's edge-to-edge island spacing everywhere ──
    // The generic draw path and the custom pages join their islands
    // directly (no blank separator rows); the configs shrink ladder and
    // the mirrors duo follow.
    assert!(tui_configs.contains("let outputs_h = left;"));
    assert!(!tui_configs.contains("if separators == 1 {"));
    assert!(!tui_mirrors.contains("page.push(Ln::new());\n        page.extend(crate::dashboard::mirror_island(\n            &dashboard,\n            Region::Inside,"));
    assert!(tui_mirrors.contains(".saturating_add(island_h(Region::Inside).min(cap))"));

    // ── 8. Round two: the KEYBOARD LAYOUT TABLES — every shortcut
    // fires on the PHYSICAL key whatever layout produced the character
    // (the report: «برنامه باید بتونه با هر layout کیبورد کار کنه …
    // باید از خود کلید ها برای شورتکات ها استفاده بشه … الان فقط با
    // انگلیسی شورتکات ها کار میکنن»). The tables come from the
    // distro's own xkb data (the generator lives beside the release
    // scripts); ASCII stays the identity, unknown characters stay
    // themselves, and BOTH the plain and the Ctrl paths resolve through
    // them. The GUI already matches the physical `event.code` in its
    // keydown shim, so the fix is the TUI's alone.
    let tui_keyboard = include_str!("../../netscope-tui/src/keyboard.rs");
    let tui_term = include_str!("../../netscope-tui/src/term.rs");
    let keyboard_gen = include_str!("../../../scripts/gen_keyboard_tables.py");
    assert!(tui_keyboard.contains("static LAYOUT_KEYS: &[(char, char)]"));
    assert!(tui_keyboard.contains("pub fn physical(character: char) -> char"));
    assert!(tui_keyboard.contains("scripts/gen_keyboard_tables.py"));
    // Persian spot pins from the generated table (ISIRI 9147): the
    // three letter rows + the digit row.
    assert!(tui_keyboard.contains("('ص', 'w')"));
    assert!(tui_keyboard.contains("('ی', 'd')"));
    assert!(tui_keyboard.contains("('گ', '\\'')"));
    assert!(tui_keyboard.contains("('پ', 'm')"));
    assert!(tui_keyboard.contains("('۳', '3')"));
    // The decode layer resolves EVERY character path through them.
    assert!(tui_term.contains("use crate::keyboard::physical;"));
    assert!(tui_term.contains("let character = physical(character);"));
    assert!(tui_term.contains("plain_keys_decode_through_the_layout_tables()"));
    assert!(tui_term.contains("ctrl_chords_decode_through_the_layout_tables()"));
    assert!(keyboard_gen.contains("ISIRI 9147"));
    assert!(keyboard_gen.contains("libxkbcommon"));

    // ── 9. Round two: the SSH sizing — the fact labels keep their
    // separating space («Keys and access 0 public», not «…access0»),
    // and the islands touch edge-to-edge. v0.9.92 re-cut: the history
    // island STRETCHES to close the page (the natural-height version
    // left a blank gap above the foot island — the v0992 battery's §5).
    let tui_ssh = include_str!("../../netscope-tui/src/screens/ssh.rs");
    assert!(tui_ssh.contains("format!(\"{label:<10} \")"));
    assert!(tui_ssh.contains("let history_rows_budget = lower_budget.saturating_sub(2).max(1);"));
    assert!(!tui_ssh.contains("out.push(Ln::new());\n    out.extend(history_frame);"));

    // ── 10. Round two: the responsive sweep — the harness that renders
    // every snapshot view at six sizes and pins the sandwich invariants
    // (exact height, no overflow, the anchors, the closing foot island).
    // v0.9.92 re-cut: the harness carries the no-blank-rows invariant
    // too (see the v0992 battery's §6).
    let responsive = include_str!("../../../scripts/responsive_check_v0992.py");
    assert!(responsive.contains("the foot island does not close the frame"));
    assert!(responsive.contains("row overflows"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.92: the counts header + the dashboard-spaced islands — the
/// report's own words: «اولین چیز اینه که ورژن رو ندادی بالا مثل بقیه ی
/// نسخه ها … من هیچ جا نفگفتم جای progress رو عوض کنی بیاری زیر stats
/// گفتم؟ سه تا جزیریه tools stats progress باید کنار هم باشن … قرار بود
/// فاصله های جزیره هارو درست کنی و استاندارد کنی … شبیه به dash بشن
/// فاصله ی بین جزیره ها … قرار بود توی هدر نگه داری {ALL · 37} ~ PROXY ·
/// 10 ~ … اینارو ولی اوردی پایین به جاش نوشتی traffic اون بالا که
/// احمقانه اس … اون جزیره ی search زیر رو هم پاک کن به جاش بیا کاری کن
/// که توی traffic watch وقتی / زده شد یه صفحه شبیه به find باز بشه و
/// بشه اونجا سرچ کرد … صفحه ی find هم اپدیت کن اینم قدیمیه به بک اند
/// کامل وصل نیست باید هر کاری که find توی gui میکنه اینجام بکنه».
#[test]
fn v0992_the_counts_header_and_the_dashboard_spaced_islands() {
    let tui_traffic = include_str!("../../netscope-tui/src/screens/traffic.rs");
    let tui_find = include_str!("../../netscope-tui/src/screens/find.rs");
    let tui_configs = include_str!("../../netscope-tui/src/screens/configs.rs");
    let tui_ssh = include_str!("../../netscope-tui/src/screens/ssh.rs");
    let tui_speedtest = include_str!("../../netscope-tui/src/screens/speedtest.rs");
    let tui_settings = include_str!("../../netscope-tui/src/screens/settings.rs");
    let tui_render = include_str!("../../netscope-tui/tests/tui_render.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── 1. The COUNTS LINE rides the table island's HEADER ──────────
    // «قرار بود توی هدر نگه داری {ALL · 37} ~ PROXY · 10 ~ … اینارو ولی
    // اوردی پایین به جاش نوشتی traffic اون بالا که احمقانه اس» — the
    // box title IS the counts line (the plain `traffic` word retired),
    // the ACTIVE filter braced and highlighted, the pause word and the
    // applied query riding the end, ←/→ still walking the filter.
    assert!(tui_traffic.contains("fn counts_title("));
    assert!(tui_traffic.contains("let title = counts_title(state, t, theme, main_w.saturating_sub(5));"));
    assert!(!tui_traffic.contains("Ln::styled(t.tui_nav_traffic, theme.bold(theme.pink))"));
    assert!(tui_traffic.contains("format!(\"{{{word} · {count}}}\")"));
    assert!(tui_traffic.contains("\" ~ / {}\", query.chars().take(24).collect::<String>()"));
    // The tight-join ladder keeps every pair whole on narrow terminals.
    assert!(tui_traffic.contains("let join = if segments_width(\" ~ \") + 2 > budget {"));
    assert!(tui_traffic.contains("fn the_counts_line_is_the_table_header()"));

    // ── 2. The search island RETIRED; `/` opens the find-like SEARCH
    // PAGE — one query island (the applied prefix chip on its right),
    // a results island with a scroll window that follows the selection,
    // Enter applying the picked row, Esc restoring the banked query.
    assert!(tui_traffic.contains("pub search_page: bool,"));
    assert!(tui_traffic.contains("pub search_return: String,"));
    assert!(tui_traffic.contains("fn render_search_page("));
    assert!(tui_traffic.contains("fn handle_search_page_key("));
    assert!(tui_traffic.contains("fn search_page_visible("));
    assert!(tui_traffic.contains("state.traffic_state.search_return = state.traffic_state.query.clone();"));
    assert!(tui_traffic.contains("format!(\"{} ~ {}\", t.tui_traffic_matches, t.num(total))"));
    assert!(!tui_traffic.contains("const SEARCH_ISLAND_ROWS: usize = 3;"));
    assert!(tui_traffic.contains("fn the_slash_search_page_filters_and_applies()"));

    // ── 3. The FIND page rebuilt to FULL GUI parity — the kind toggles
    // (ON in brackets, OFF in parentheses, ←/→ walking, Space toggling
    // the walked kind with the GUI's multi-select semantics), the
    // counted scrolling results list in the GUI's own row shape, and
    // Enter applying the GUI's own activation behaviour.
    assert!(tui_find.contains("pub kind_cursor: usize,"));
    assert!(tui_find.contains("pub top: usize,"));
    assert!(tui_find.contains("fn results_visible("));
    assert!(tui_find.contains("TuiKey::Space => {"));
    assert!(tui_find.contains("state.find.kind_filter = SearchKind::ALL.to_vec();"));
    assert!(tui_find.contains("format!(\"({label})\")"));
    assert!(tui_find.contains("format!(\"{} ~ {}\", t.tui_results_title, t.num(total))"));
    // The settings hit opens the exact category tab and control row.
    assert!(tui_find.contains("super::settings::focus_setting(state, category, anchor);"));
    assert!(tui_settings.contains("pub fn focus_setting("));
    assert!(tui_settings.contains("fn setting_anchor_row("));
    assert!(tui_settings.contains("\"interval\" => RefreshInterval,"));
    // The provider hit selects the row on its dashboard panel — the
    // FOUR-panel map (the sites too), not just the two regions.
    assert!(tui_find.contains("let panel = match (provider.region, provider.group) {"));
    assert!(tui_find.contains("state.focus = panel;"));
    // The process hit jumps to Traffic watch and selects the first
    // VISIBLE row of the process (the GUI's SelectRow rule).
    assert!(tui_find.contains("super::traffic::visible_connections(state);"));
    assert!(tui_find.contains("super::traffic::table_rows_visible(state, state.cols, state.rows);"));
    assert!(tui_traffic.contains("pub fn visible_connections("));
    assert!(tui_traffic.contains("pub fn table_rows_visible("));
    assert!(tui_render.contains("fn the_find_page_applies_the_gui_activation_targets()"));
    // The GUI's overlay clears the query when a result opens.
    assert!(tui_find.contains("state.find.query.clear();"));

    // ── 4. The CONFIGS trio side by side ─────────────────────────────
    // «سه تا جزیریه tools stats progress باید کنار هم باشن» — the three
    // islands share ONE row (stats at most TWO columns), the outputs
    // island spans the full width below, the trio keeps its natural
    // height, and the narrow ladder's last island absorbs the slack.
    assert!(tui_configs.contains("const WIDE_GRID_COLS: usize = 96;"));
    assert!(tui_configs.contains("let (top_h, outputs_h, tools_w, stats_w, progress_w) ="));
    assert!(tui_configs.contains("let remaining = cols.saturating_sub(tools_w + 2);"));
    assert!(tui_configs.contains("&crate::dashboard::join_rows(&tools, &stats),"));
    assert!(tui_configs.contains("let trio_natural = tools_rows.max(stats_rows).max(progress_rows) + 2;"));
    assert!(tui_render.contains("fn the_configs_stats_island_lays_two_rows_when_there_is_room()"));

    // ── 5. The DASHBOARD-spaced islands everywhere ───────────────────
    // «قرار بود استانداردشون کنی شبیه به dash بشن فاصله ی بین جزیره ها»
    // — the SSH history island stretches to close the page, the speed
    // test's left islands touch edge-to-edge (the one-row blank
    // separator retired), and the passwords sub-page stretches instead
    // of centring.
    assert!(tui_ssh.contains("while history_frame.len() < lower_budget.saturating_sub(1) {"));
    assert!(tui_ssh.contains("let lower_budget = total_h.saturating_sub(out.len() - nav_len).max(3);"));
    assert!(tui_speedtest.contains("let result_h = total_h.saturating_sub(main_h).max(9);"));
    assert!(!tui_speedtest.contains("let result_h = total_h.saturating_sub(main_h + 1).max(9);"));
    assert!(tui_configs.contains("the main island STRETCHES"));
    // The foot words follow the new chords.
    assert!(i18n_source.contains("tui_foot_find: \"Type to search   ←/→ kind   Space toggle   Up/Down select   Enter open   Esc close\","));
    assert!(i18n_source.contains("tui_traffic_matches: \"connections\","));
    assert!(i18n_source.contains("tui_foot_traffic_search: \"Type to filter   Up/Down select   Enter apply   Esc back\","));
    assert!(i18n_source.contains("tui_traffic_matches: \"اتصال‌ها\","));

    // ── 6. The responsive sweep carries the fill invariant ───────────
    // Every view renders at six sizes with NO blank row splitting the
    // islands (the dashboard's own fill convention), the Speed Test and
    // the traffic search page riding the sweep too.
    let responsive = include_str!("../../../scripts/responsive_check_v0992.py");
    assert!(responsive.contains("\"Speed Test\": [\"Results\"],"));
    assert!(responsive.contains("\"Traffic · search page\": [\"connections\"],"));
    assert!(responsive.contains("a blank row splits the islands"));
    let spacing_scan = include_str!("../../../scripts/spacing_scan.py");
    assert!(spacing_scan.contains("the dashboard's convention is"));

    // The changelog's top section names THIS version in both languages.
    let changelog = include_str!("../../../CHANGELOG.md");
    let first_section = changelog.split("\n## ").next().unwrap_or("");
    assert!(first_section.starts_with("## 1.1.1 ("));
    assert!(first_section.contains("- fa:"));
    assert!(first_section.contains("- en:"));

    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}

/// v0.9.97 (the field report: «برای استایل ها مثلا ocean و blink و flower
/// که گذاشتی رو یه ادیت کوچیک بزن که بشه راحت بهش انیمیشن های بیشتری
/// اضافه کرد مثلا rain و snow هم دوست دارم اضافه کنم»): the family
/// system's own extensibility edit — THE RECIPE documents the six touch
/// points a new family owns, and the first two families added through it
/// (Rain and Snow) pin every point so the recipe stays honest.
#[test]
fn v0997_the_family_recipe_rain_and_snow() {
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── 1. The recipe itself is written where the next author looks ──
    assert!(
        petals_source.contains("── THE RECIPE for adding a family"),
        "the recipe's own headline"
    );
    assert!(petals_source.contains("A new family is exactly SIX touch points"));

    // ── 2. The slugs parse and round-trip ────────────────────────────
    assert!(petals_source.contains("\"rain\" => Self::Rain,"));
    assert!(petals_source.contains("\"snow\" => Self::Snow,"));
    assert!(petals_source.contains("Self::Rain => \"rain\","));
    assert!(petals_source.contains("Self::Snow => \"snow\","));

    // ── 3. The SHARED SKY (v0.9.100): three moods own the volume —
    //      the retired hour curve is gone with its fn, and both
    //      weather families compose the mood's factor with their own
    //      baseline inside `advance` ──────────────────────────────────
    assert!(petals_source.contains("pub enum WeatherMood {"));
    assert!(petals_source.contains("pub fn volume_factor(self) -> f32 {"));
    assert!(petals_source.contains("Self::Calm => 0.45,"));
    assert!(petals_source.contains("Self::Balanced => 1.0,"));
    assert!(petals_source.contains("Self::Stormy => 2.0,"));
    assert!(!petals_source.contains("pub fn weather_factor(self, hour: u32) -> f32"));
    assert!(!petals_source.contains("pub fn is_storm_hour"));
    assert!(petals_source.contains(
        "let mood_factor = match self.kind {"
    ));
    assert!(petals_source.contains("WaterfallKind::Rain | WaterfallKind::Snow => weather.mood.volume_factor(),"));
    // The one process-wide sky both surfaces read.
    assert!(petals_source.contains("static WEATHER: Mutex<Option<(WeatherState, Instant)>> = Mutex::new(None);"));
    assert!(petals_source.contains("pub fn weather_snapshot(rng: &mut PetalRng) -> WeatherState {"));
    assert!(petals_source.contains("pub fn weather_note_lightning(rng: &mut PetalRng) {"));
    // The lightning: the storm mood gates the draw (the retired
    // night-hour window is gone), the Normal mode keeps the
    // reduced-motion cut, and the shared cooldown re-arms per flash.
    assert!(petals_source.contains("pub const LIGHTNING_CHANCE: f32 = 0.003;"));
    assert!(petals_source.contains("&& weather.mood == WeatherMood::Stormy"));
    assert!(petals_source.contains("&& weather.lightning_armed()"));
    assert!(petals_source.contains("weather_note_lightning(rng);"));
    assert!(!petals_source.contains("&& WaterfallKind::is_storm_hour(hour)"));
    assert!(petals_source.contains("fn spawn_lightning(id: u64, rng: &mut PetalRng, geometry: &PetalGeometry)"));
    // The flash's own anchor and bolt, and the --lx the bolt reads.
    assert!(shell_source.contains("\"petal-lightning\""));
    assert!(shell_source.contains("\"sidebar-petal-bolt\""));
    assert!(petals_source.contains("write!(css, \"--lx:{:.1}px;\", motion.start.0)"));
    assert!(css_source.contains(".petal-lightning {"));
    assert!(css_source.contains("@keyframes petal-lightning-flash"));
    assert!(css_source.contains(".sidebar-petal-bolt {"));
    assert!(css_source.contains("left: var(--lx);"));

    // ── 5. The spawn members and their looks — the dispatcher hands
    //      the shared sky to every spawn; the droplet LANDS on the
    //      ground and funds its ripple, the flake lands beside it and
    //      funds its settle, and the snowstorm mixes its sleet through
    //      the dispatcher itself ────────────────────────────────────
    assert!(petals_source.contains(
        "WaterfallKind::Rain => spawn_rain(id, rng, geometry, profile, weather.wind_lean),"
    ));
    assert!(petals_source.contains(
        "WaterfallKind::Snow => spawn_snow(id, rng, geometry, profile, weather, bank_depth),"
    ));
    assert!(petals_source.contains("if stormy && rng.chance(0.20) {"));
    // v0.9.102 re-pinned the impact fractions onto the waypoint grid
    // (0.8 / 0.9) — the constants themselves are asserted by the
    // v0101/v0102 contracts below; this wiring only needs the pair to
    // exist at all.
    assert!(petals_source.contains("pub const IMPACT_RAIN: f32 ="));
    assert!(petals_source.contains("pub const IMPACT_SNOW: f32 ="));
    assert!(petals_source.contains("impact: Some(IMPACT_RAIN),"));
    assert!(petals_source.contains("impact: Some(IMPACT_SNOW),"));
    assert!(petals_source.contains("\"--idelay:{:.3}s;--idur:{:.3}s;\""));
    assert!(shell_source.contains("\"sidebar-petal-rain\""));
    assert!(shell_source.contains("\"sidebar-petal-snow\""));
    assert!(shell_source.contains("\"petal-splash\""));
    assert!(shell_source.contains("\"petal-settle\""));
    assert!(css_source.contains(".sidebar-petal-rain {"));
    assert!(css_source.contains(".sidebar-petal-snow {"));
    assert!(css_source.contains(".petal-splash {"));
    assert!(css_source.contains(".petal-settle {"));
    assert!(css_source.contains("@keyframes rain-splash {"));
    assert!(css_source.contains("@keyframes snow-settle {"));

    // ── 6. The picker offers them, both languages, and the settings
    //      allowlist accepts them ─────────────────────────────────────
    assert!(pages_source.contains("(\"rain\".to_string(), t.opt_waterfall_rain.to_string())"));
    assert!(pages_source.contains("(\"snow\".to_string(), t.opt_waterfall_snow.to_string())"));
    assert!(i18n_source.contains("opt_waterfall_rain: \"Rain\","));
    assert!(i18n_source.contains("opt_waterfall_snow: \"Snow\","));
    assert!(i18n_source.contains("opt_waterfall_rain: \"باران\","));
    assert!(i18n_source.contains("opt_waterfall_snow: \"برف\","));
    assert!(settings_source.contains("\"flower\" | \"bubble\" | \"blink\" | \"rain\" | \"snow\""));
}

/// v0.9.100 (the field report: «به کل انیمیشن گربه هارو پاک کن چون به
/// درد نمیخوره به کل هم کدش رو هم خود انیمیشن و است هاشو پاک کن»): the
/// CATS family is RETIRED — the whole family, its code and its styles.
/// The six touch points the recipe owns now pin its ABSENCE: the enum
/// variant is gone (a stored "cats" slug folds onto the blossoms), the
/// picker option and both its labels are gone, the settings allowlist
/// closed, and neither the shell nor the sheet carries a single
/// cat-prefixed class anymore.
#[test]
fn v0100_the_cats_family_is_retired() {
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let pages_source = include_str!("../../netscope-gui/src/ui/pages.rs");
    let css_source = include_str!("../../../assets/main.css");
    let settings_source = include_str!("../src/model/settings.rs");
    let i18n_source = include_str!("../src/i18n.rs");

    // ── 1. The enum variant is gone; the slug folds onto the default ─
    assert!(!petals_source.contains("Cats,"));
    assert!(!petals_source.contains("\"cats\" => Self::Cats,"));
    assert!(!petals_source.contains("Self::Cats => \"cats\","));

    // ── 2. The colony's whole model is gone — no actor, no adoption,
    //      no cursor machinery (the heads it fed) ─────────────────────
    assert!(!petals_source.contains("pub enum CatTemperament {"));
    assert!(!petals_source.contains("pub enum CatBehaviour {"));
    assert!(!petals_source.contains("pub struct CatActor {"));
    assert!(!petals_source.contains("fn adopt_cat("));
    assert!(!petals_source.contains("fn colony_tick("));
    assert!(!petals_source.contains("pub fn note_mouse("));
    assert!(!petals_source.contains("pub fn mouse_local("));
    assert!(!petals_source.contains("pub fn set_mouse("));
    assert!(!shell_source.contains("state.set_mouse("));
    // The rtl field left with the cursor mapping (its only reader).
    assert!(!petals_source.contains("pub rtl: bool,"));

    // ── 3. The rendered look is gone — no actor anchor, no four-piece
    //      DOM, no cat-prefixed rule anywhere in the sheet ────────────
    assert!(!shell_source.contains("\"cat-pat\""));
    assert!(!shell_source.contains("\"cat-body\""));
    assert!(!shell_source.contains("\"cat-zzz\""));
    assert!(!shell_source.contains("\"cat-heart\""));
    assert!(!css_source.contains(".cat-actor {"));
    assert!(!css_source.contains(".cat-pat {"));
    assert!(!css_source.contains("@keyframes cat-"));
    // The foreground layer's pointer-events carve (made for the pat
    // zones) is restored to the plain interactive layer.
    assert!(css_source.contains(
        ".sidebar-foreground-layer { position: absolute; inset: var(--sidebar-rim); z-index: 2; display: flex; flex-direction: column; padding: 18px 13px 15px; }"
    ));
    assert!(!css_source.contains(
        ".sidebar-foreground-layer button, .sidebar-foreground-layer .sidebar-chrome-row { pointer-events: auto; }"
    ));

    // ── 4. The picker option and both labels are gone; the allowlist
    //      is closed ──────────────────────────────────────────────────
    assert!(!pages_source.contains("(\"cats\".to_string(), t.opt_waterfall_cats.to_string())"));
    assert!(!i18n_source.contains("opt_waterfall_cats"));
    assert!(settings_source.contains("\"flower\" | \"bubble\" | \"blink\" | \"rain\" | \"snow\""));
    assert!(!settings_source.contains("\"flower\" | \"bubble\" | \"blink\" | \"rain\" | \"snow\" | \"cats\""));

    // ── 5. The app's cursor listeners left with the colony ──────────
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    assert!(!app_source.contains("note_mouse"));
}

/// v0.9.100 (the same report): the two weathers grew a LIVING SKY —
/// three moods re-rolled on a random 7–13-minute clock, one SHARED
/// process-wide state both surfaces read (one app, one storm), the
/// storm's own lightning with its cooldown, the blizzard's mixed
/// sleet and bigger faster flakes, the settled SNOWBANK at the bottom
/// of the surface, and the IMPACT both families land with.
#[test]
fn v0100_the_living_sky_wiring() {
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── 1. The shared sky's own state + clocks ───────────────────────
    assert!(petals_source.contains("pub struct WeatherState {"));
    assert!(petals_source.contains("pub const MOOD_SHIFT: (f32, f32) = (420.0, 780.0);"));
    assert!(petals_source.contains("pub const WIND_CALM: ((f32, f32), (f32, f32)) = ((1.0, 9.0), (280.0, 640.0));"));
    assert!(petals_source.contains("pub const WIND_BALANCED: ((f32, f32), (f32, f32)) = ((6.0, 22.0), (120.0, 380.0));"));
    assert!(petals_source.contains("pub const WIND_STORMY: ((f32, f32), (f32, f32)) = ((16.0, 46.0), (14.0, 48.0));"));
    assert!(petals_source.contains("pub const LIGHTNING_GAP: (f32, f32) = (4.0, 9.0);"));
    assert!(petals_source.contains("pub fn advance_by(&mut self, dt: Duration, rng: &mut PetalRng) {"));
    // The emitter reads the shared snapshot every tick.
    assert!(petals_source.contains("let weather = weather_snapshot(rng);"));

    // ── 2. The IMPACT — both weathers land at the bottom and play
    //      their own windows; the waypoints hold through them ─────────
    assert!(petals_source.contains("pub impact: Option<f32>,"));
    assert!(petals_source.contains("pub snowbank: bool,"));
    assert!(petals_source.contains("fn spawn_rain("));
    assert!(petals_source.contains("fn spawn_snow("));
    // The ripple and the settle ride as the bodies' own siblings.
    assert!(shell_source.contains("span { class: \"sidebar-petal-rain\" }"));
    assert!(shell_source.contains("span { class: \"petal-splash\" }"));
    assert!(shell_source.contains("span { class: \"sidebar-petal-snow\" }"));
    assert!(shell_source.contains("span { class: \"petal-settle\" }"));
    // The vanish animations key off the same baked window.
    assert!(css_source.contains("raindrop-vanish var(--idur, 0s) linear both;"));
    assert!(css_source.contains("snowflake-vanish var(--idur, 0s) linear both;"));
    assert!(css_source.contains("animation-delay: var(--age), var(--idelay, 0s);"));

    // ── 3. The SNOWBANK — the storm's settled ground, planted and
    //      melted by the emitter, rendered through its own anchor ────
    assert!(petals_source.contains("pub struct Snowbank {"));
    assert!(petals_source.contains("pub fn settle(id: u64, rng: &mut PetalRng) -> Self {"));
    assert!(petals_source.contains("pub fn begin_melt(&mut self, rng: &mut PetalRng) {"));
    // v0.9.104: the span takes the palette now — it bakes the
    // theme-driven weather ink the bank paints through.
    assert!(petals_source.contains("pub fn span(&self, palette: &PetalPalette) -> PetalSpan {"));
    assert!(shell_source.contains("\"snowbank\""));
    assert!(css_source.contains(".snowbank {"));
    assert!(css_source.contains("@keyframes snowbank-settle {"));
    assert!(css_source.contains("@keyframes snowbank-melt {"));

    // ── 4. The heartbeat and the resume path count the bank too ─────
    assert!(shell_source.contains("state.snowbank.is_some()"));
}

/// v0.9.101: the GROUND BAND + the 20% faster impact (the report:
/// «خود انیمیشن ایمکت ۲۰ درصد سریع تر باید باشه … الان ۹۹ درصد قطره
/// های بارون و برف میان پایین ترین جای برنامه دراپ میشن، یکم رندوم
/// ترش کن … از پایین پایین برنامه تا ۲۰ درصد فضا رو به بالا رو زمین
/// در نطر بگیر برای قطره ها … از سیستمی استفاده کن که با ریسایز
/// برنامه بهم نریزه»). The weather landings spread across the bottom
/// FIFTH of the surface through a band that is a FRACTION of the live
/// measured height (never a pixel constant — the resize-proof system),
/// and both impact windows shrank to exactly 0.8× their v0.9.100
/// lengths while the fall keeps its own speed.
#[test]
fn v0101_the_ground_band_and_the_faster_impact() {
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── 1. The GROUND BAND — the bottom fifth, a fraction of the live
    //      measured height, so every resize re-derives it on the very
    //      next spawn ─────────────────────────────────────────────────
    assert!(petals_source.contains("pub fn ground_band(&self) -> f32 {"));
    assert!(petals_source.contains("0.20 * self.height"));
    // Both weather spawns draw their landing through the band — the
    // retired v0.9.100 bottom-edge hug (rain) and lane strip (snow)
    // are gone. (v0.9.103: the snow's draw became the bank-aware match
    // — the None arm keeps this exact ground-band line, the Some arm
    // rides the standing bank's own surface; see the v0103 contract.)
    assert!(petals_source.contains("let hover = rng.between(1.0, geometry.ground_band().max(2.0));"));
    assert!(petals_source.contains("None => rng.between(2.0, geometry.ground_band().max(3.0)),"));
    assert!(petals_source.contains("let end_y = geometry.height - hover;"));
    // The retired v0.9.100 bottom-edge hug (rain) never ships back —
    // the blossom's own lane inset landing is a different family's
    // contract and stays.
    assert!(!petals_source.contains("geometry.height - rng.between(1.0, 4.0)"));
    // The stylesheet's own contract comment carries the ground.
    assert!(css_source.contains("its flight now ends ON THE"));

    // ── 2. The 20% faster impact — the windows funded by the release
    //      are exactly 0.8× the v0.9.100 ones (0.25→0.2 and 1/9→4/45
    //      of the fall), the fall itself untouched. v0.9.102 re-pinned
    //      the fractions onto the waypoint grid (see the v0102 contract
    //      below) while the impact's own `--idur` keeps these exact
    //      approved speeds — the fall-stretch arithmetic stays.
    assert!(petals_source.contains("pub const IMPACT_RAIN: f32 = 0.8;"));
    assert!(petals_source.contains("pub const IMPACT_SNOW: f32 = 0.9;"));
    assert!(petals_source.contains("let duration_secs = fall_secs / IMPACT_RAIN;"));
    assert!(petals_source.contains("let duration_secs = fall_secs / IMPACT_SNOW;"));
    // The decoupled impact length: rain 0.16× the whole flight (= 0.2×
    // the fall), snow 0.08× (= 4/45× the fall) — the v0.9.101 speeds,
    // never stretched by the anchor's longer held tail.
    assert!(petals_source.contains("WaterfallKind::Rain => motion.duration_secs * 0.16,"));
    assert!(petals_source.contains("_ => motion.duration_secs * 0.08,"));
}

/// v0.9.102: the FULLER SKY, the TOP-ONLY ENTRY and the unbraked
/// landing (the report: «حجم برف خیلی کمه حداقل ۲ برابرش کن … حجم
/// بارون هم همینطور توی هر سه حالت … همیشه باید بالاترین نقطه ی
/// برنامه اسپان بشن … الان یهویی از وسط صفحه هم اسپاون میشن … یکم
/// قبل اینکه انیمیشن فریم ایمکت پخش بشه قطره ی بارون یا برف کند
/// میشه … باید بارون بیاد یه جا رسید یه نقطه درجا ناپدید بشه بعد
/// انیمشن ایمپکت نشون داده بشه … برای برف یکمی فرق میکنه ولی خلاصه
/// اش همونه»). Both weather families' volumes double exactly, every
/// weather member enters from the very top (a fixed-time fade plus the
/// reveal restart that never re-emits a frozen flight mid-surface),
/// and the landing is unbraked (the grid-aligned impact fractions, the
/// snow's end-decelerating easing retired, the near-instant body
/// vanish, the impact child at its own decoupled speed).
#[test]
fn v0102_the_fuller_skies_the_top_entry_and_the_unbraked_landing() {
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── 1. The DOUBLED VOLUME — both factors exactly 2× the v0.9.99
    //      baselines, composing with the untouched mood ladder; the
    //      v0.9.106 lift rides `WEATHER_VOLUME_LIFT` on top of the
    //      same baselines (never a hand-tuned number) ───────────────
    assert!(petals_source.contains("Self::Rain => 16.0 * Self::WEATHER_VOLUME_LIFT,"));
    assert!(petals_source.contains("Self::Snow => 4.8 * Self::WEATHER_VOLUME_LIFT,"));
    assert!(!petals_source.contains("Self::Rain => 8.0,"));
    assert!(!petals_source.contains("Self::Snow => 2.4,"));
    assert!(!petals_source.contains("Self::Rain => 16.0,"));
    assert!(!petals_source.contains("Self::Snow => 4.8,"));
    assert!(petals_source.contains("Self::Calm => 0.45,"));
    assert!(petals_source.contains("Self::Balanced => 1.0,"));
    assert!(petals_source.contains("Self::Stormy => 2.0,"));

    // ── 2. The TOP-ONLY ENTRY — the fixed-time fades are drawn in
    //      SECONDS against each member's own flight, never as a share
    //      of a possibly very long fall ─────────────────────────────
    assert!(petals_source.contains("fade_in_end: (rng.between(0.10, 0.20) / duration_secs).min(0.5),"));
    assert!(petals_source.contains("fade_in_end: (rng.between(0.5, 1.1) / duration_secs).min(0.25),"));
    assert!(!petals_source.contains("fade_in_end: rng.between(0.10, 0.22),"));
    assert!(!petals_source.contains("fade_in_end: rng.between(0.08, 0.18),"));
    // The reveal restart: the emitter owns it, the shell calls it on
    // the return from the off-screen span clear, and it keeps only the
    // ground anchors' spans (a frozen flight span must never ride the
    // next `advance` push back into the renderer).
    assert!(petals_source.contains("pub fn restart_weather_flights(&mut self) {"));
    assert!(petals_source.contains("self.spans.retain(|span| span.perennial || span.snowbank);"));
    assert!(shell_source.contains("state.restart_weather_flights();"));

    // ── 3. The UNBRAKED LANDING — the grid-pinned fractions, the
    //      retired end-flattening snow easing, the near-step body
    //      vanish and the quick flake melt ──────────────────────────
    assert!(petals_source.contains("pub const IMPACT_RAIN: f32 = 0.8;"));
    assert!(petals_source.contains("pub const IMPACT_SNOW: f32 = 0.9;"));
    // The snow's easing pool: Linear / ModulatedDrift — the flake's
    // own end-decelerating SoftSine pairing is gone (the SoftSine the
    // other families draw is their own contract and stays).
    assert!(petals_source.contains("0 => PetalEasing::Linear,\n        _ => PetalEasing::ModulatedDrift,"));
    assert!(!petals_source.contains("0 => PetalEasing::SoftSine,\n        _ => PetalEasing::ModulatedDrift,"));
    // The body vanishes the instant it lands; the flake melts quickly.
    assert!(css_source.contains("@keyframes raindrop-vanish {\n  0%   { opacity: 1; }\n  6%   { opacity: 0; }\n  100% { opacity: 0; }\n}"));
    assert!(css_source.contains("@keyframes snowflake-vanish {\n  0%   { opacity: 1; }\n  12%  { opacity: 0; }\n  100% { opacity: 0; }\n}"));
    // The impact children still ride the same baked window.
    assert!(css_source.contains("rain-splash var(--idur, 0s) linear both;"));
    assert!(css_source.contains("snow-settle var(--idur, 0s) linear both;"));
}

/// v0.9.103: the bank became a REAL LANDING, the snow reads in the
/// LIGHT theme, and the shipped defaults turned Material Aqua (the
/// report: «برای برف که درست کردی یه تیکه از پایین صفحه رو پرف میگیره
/// که خیلی قشنگه … باید دونه های برف بیان روی این تیکه و بیشنن … یه
/// باگی هم این تیکه داره انگار side bar پشتش مشکیه یا سایه داره و
/// این سایه باعث میشه برف های پایین صفحه یهو کات بشه وقتی میرسه به
/// این سایه … دنبال باگ فیکس هم بگرد … به صورت دیفالت هم از این به
/// بعد باید این تنظیمات روشن باشه … انیمیشن پس زمینه باید گلبرگ باشه
/// … سبک متریال اکوا باشه … سبک کنترل نرمال باشه … یه باگ خیلی بد
/// هم پیدا کردم انیمیشن برف توی تم سفید نامرئیه»). The flakes land ON
/// the standing bank and pile it deeper; the stylesheet pins the
/// layering so the near-opaque bank can never again paint OVER a
/// descending flake (the v0.9.102 rebake pushed the bank's span to the
/// END of the cache — the report's «یهو کات بشه»); every snow surface
/// paints through the theme-aware `--snow-ink` so the light themes see
/// the snowfall; and the shipped defaults are the report's trio
/// (petals / Material Aqua / normal controls).
#[test]
fn v0103_the_bank_landing_the_light_snow_and_the_aqua_default() {
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let css_source = include_str!("../../../assets/main.css");
    let settings_source = include_str!("../src/model/settings.rs");

    // ── 1. The LANDING ON THE BANK — the standing bank's live depth
    //      rides the spawn; a melting or bank-less sky keeps the bare
    //      ground band ────────────────────────────────────────────────
    assert!(petals_source.contains("    weather: &WeatherState,\n    bank_depth: Option<f32>,\n) -> PetalMotion {"));
    assert!(petals_source.contains(
        "let hover = match bank_depth {\n        Some(depth) => depth + rng.between(1.0, 7.0),\n        None => rng.between(2.0, geometry.ground_band().max(3.0)),\n    };"
    ));
    // Only a STANDING bank funds the surface — the melt never does.
    assert!(petals_source.contains(
        "let bank_depth = self\n                    .snowbank\n                    .filter(|bank| bank.melt_in.is_none())\n                    .map(|bank| bank.depth);"
    ));

    // ── 2. The PILE — every touchdown deepens the standing bank a
    //      hair, capped; the growth rewrites the span IN PLACE ───────
    assert!(petals_source.contains("const MAX_DEPTH: f32 = 48.0;"));
    assert!(petals_source.contains("pub fn grow(&mut self, rng: &mut PetalRng) -> bool {"));
    assert!(petals_source.contains("self.depth = (self.depth + rng.between(0.06, 0.22)).min(Self::MAX_DEPTH);"));
    // The landing-crossing wiring: the aging loop counts the snow
    // touchdowns, the pile step spends them on a standing bank only.
    assert!(petals_source.contains("let mut snow_landings = 0u32;"));
    assert!(petals_source.contains(
        "if age_before < land_at && instance.age >= land_at {\n                        snow_landings += 1;"
    ));
    assert!(petals_source.contains("grew |= bank.grow(rng);"));

    // ── 3. The LAYER PIN — flights above the bank, the flash above
    //      everything; no DOM-order path paints the bank over a flake ─
    assert!(css_source.contains("line-height: 1; z-index: 1; will-change: transform, opacity; animation: petal-fall"));
    assert!(css_source.contains("  z-index: 0;\n  animation: snowbank-settle var(--grow, 9s) ease-out both;"));
    assert!(css_source.contains("  z-index: 2;\n  background: radial-gradient(ellipse at 50% 0%,"));

    // ── 4. The LIGHT-THEME SNOW — v0.9.104 re-cut: the CSS-side mix
    //      retired; every snow surface reads the Rust-baked inks
    //      (`--weather-ink` / the bank's own lifted `--bank-ink` — see
    //      `v0104_the_theme_driven_weather_inks`) ─
    assert!(css_source.contains(
        "color-mix(in srgb, var(--weather-ink, var(--text)) 88%, transparent),"
    ));
    assert!(css_source.contains(
        "color-mix(in srgb, var(--weather-ink, var(--text)) 60%, transparent),"
    ));
    assert!(css_source.contains(
        "color-mix(in srgb, var(--bank-ink, var(--text)) 90%, var(--secondary) 10%) 0%,"
    ));
    // The retired pure-white flake core, the old muddy bank mixes and
    // the v0.9.103 CSS-side snow mix never ship back.
    assert!(!css_source.contains("rgba(255, 255, 255, 0.78),"));
    assert!(!css_source.contains("color-mix(in srgb, #ffffff 52%, var(--secondary) 48%)"));
    assert!(!css_source.contains("--snow-ink"));

    // ── 5. The SHIPPED DEFAULTS — the report's trio: petals (گلبرگ)
    //      fly, the material is AQUA, the window controls are NORMAL ─
    assert!(settings_source.contains("waterfall_animation: \"flower\".into(),"));
    assert!(settings_source.contains("material_style: \"aqua\".into(),"));
    assert!(settings_source.contains("window_control_style: \"normal\".into(),"));
    assert!(!settings_source.contains("material_style: \"default\".into(),"));
}

/// v0.9.104: the WEATHER colours follow the THEME outright (the report:
/// «برف هنوز توی تم سفید خرابه … به نظرم وصلش کن هم برف هم بارون رو
/// به سیستم تم بزار رنگ قطره ها و اینجور چیزا رو از تم بگیره اینطوری
/// دیگه مشکلی پیش نمیاد … برای سیستم تم میتونی از انیمیشن گلبرگ ها
/// الهام بگیری»). The v0.9.103 CSS-side snow mix kept 80% white —
/// near-white on the light canvases, so the snow vanished on the white
/// theme again. The petals' own recipe now owns the weather path end
/// to end: the palette derives a WEATHER INK in Rust from the theme's
/// resolved tokens (the TEXT ink — already contrast-guaranteed by the
/// core resolver — with a whisper of the SECONDARY hue), bakes it into
/// every weather span that must not vanish (the flake's flight, the
/// snowbank, the storm's bolt), and the stylesheet only READS it.
#[test]
fn v0104_the_theme_driven_weather_inks() {
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── 1. The DERIVATION — the palette owns the ink; the TEXT token
    //      feeds it; the hue whisper rides the SECONDARY; the bank's
    //      own ink is the same ink LIFTED toward white ────────────────
    assert!(petals_source.contains(
        "pub fn from_tokens(primary: &str, secondary: &str, label: &str, text: &str) -> Self {"
    ));
    assert!(petals_source.contains("pub const WEATHER_INK_HUE_SHARE: u8 = 18;"));
    assert!(petals_source.contains("pub const BANK_INK_LIFT: u8 = 40;"));
    assert!(petals_source.contains(
        "let ink = mix(parse_hex(text), s, Self::WEATHER_INK_HUE_SHARE);"
    ));
    assert!(petals_source.contains(
        "let bank = mix(ink, (255, 255, 255), Self::BANK_INK_LIFT);"
    ));
    assert!(petals_source.contains("pub fn weather_ink(&self) -> &str {"));
    assert!(petals_source.contains("pub fn bank_ink(&self) -> &str {"));
    // The app feeds the theme's resolved TEXT token into the palette
    // — both surfaces, both palettes.
    assert_eq!(
        app_source
            .matches("PetalPalette::from_tokens(&token.primary, &token.secondary, &token.label, &token.text)")
            .count(),
        3,
        "all three palette builds (sidebar, content, customize) feed the theme's text ink"
    );

    // ── 2. The BAKING — every weather span that must not vanish
    //      carries the ink; the plain droplet keeps its --fill ────────
    assert!(petals_source.contains(
        "if motion.kind == WaterfallKind::Snow || motion.lightning {"
    ));
    assert!(petals_source.contains(
        "let _ = write!(css, \"--weather-ink:{};\", palette.weather_ink());"
    ));
    // The bank's span bakes its OWN lifted ink.
    assert!(petals_source.contains(
        "pub fn span(&self, palette: &PetalPalette) -> PetalSpan {"
    ));
    assert!(petals_source.contains(
        "\"--depth:{:.1}px;--grow:{:.1}s;--bank-ink:{};\""
    ));
    assert!(petals_source.contains("spans.push(bank.span(palette));"));
    assert!(petals_source.contains("bank.span(palette)"));

    // ── 3. The STYLESHEET only READS the ink — every weather surface
    //      that must not vanish falls back to the theme's own --text;
    //      no CSS-side colour arithmetic on the weather path remains ─
    assert!(css_source.contains(
        ".petal-flock { position: absolute; inset: 0; pointer-events: none; }"
    ));
    assert!(!css_source.contains("--snow-ink"));
    assert!(!css_source.contains("--weather-ink: "));
    assert!(!css_source.contains("--weather-ink:"));
    // The flake (3 reads: the core, the mid zone, the glow shadow),
    // the settle bloom (2) and the bolt (3) read the weather ink — 8
    // reads; the bank's 9 reads ride its own lifted `--bank-ink`.
    assert_eq!(
        css_source
            .matches("var(--weather-ink, var(--text))")
            .count(),
        8,
        "the flake, the settle and the bolt read the theme ink"
    );
    assert_eq!(
        css_source.matches("var(--bank-ink, var(--text))").count(),
        9,
        "the bank's every stop and its shade read the lifted bank ink"
    );
    // The flake's core runs FULLER than the retired first cut — the
    // 78/45 alphas washed the light-theme flakes into faint smudges.
    assert!(css_source.contains(
        "color-mix(in srgb, var(--weather-ink, var(--text)) 62%, transparent) 52%,"
    ));
    // The storm's bolt rides it too — the retired pure whites never
    // ship back.
    assert!(css_source.contains(
        "color-mix(in srgb, var(--weather-ink, var(--text)) 95%, transparent),"
    ));
    assert!(!css_source.contains("rgba(255, 255, 255, 0.95),"));
    assert!(!css_source.contains("rgba(214, 228, 255, 0.55) 70%,"));
    // The rain streak and its splash keep riding the theme's own
    // palette fills (the petals' system — already theme-driven).
    assert!(css_source.contains("color-mix(in srgb, var(--fill) 58%, transparent) 45%,"));
    assert!(css_source.contains("color-mix(in srgb, var(--fill) 90%, transparent) 100%);"));

    // ── 4. The in-file battery locks the derivation and the baking ──
    assert!(petals_source.contains("fn v0104_the_weather_ink_follows_the_theme()"));
    // The render side never branches on the ink — the shared span
    // pipeline carries it (the shell's body classes are unchanged).
    assert!(shell_source.contains("span { class: \"sidebar-petal-snow\" }"));
    assert!(shell_source.contains("span { class: \"petal-settle\" }"));
}

/// v0.9.106: the report rolled the v0.9.105 window-ground experiment
/// back to the v0.9.104 baseline and edited IT («این اپدیت رو کلا
/// فراموش کن برگرد به اپدیت قبلی بعد اونو ادیت بزن و این هارو بهش
/// اضافه کن»): the collected snow settles ONLY on the sidebar island
/// («برف کف فقط توی side panel بشینه اون برف هایی که جمع میشن
/// منظورمه»), both weather families fly 35% faster with a 35% fuller
/// on-screen count in every mood («سرعت بارون و قطره هارو هم ۳۵ درصد
/// بیشتر کن توی هر دو حالت»), and the emitter loop took three
/// performance cuts. This battery pins all four legs on the sources.
#[test]
fn v0106_the_sidebar_bank_the_speed_lift_and_the_coalesced_writes() {
    let petals_source = include_str!("../../netscope-gui/src/ui/petals.rs");
    let app_source = include_str!("../../netscope-gui/src/app/mod.rs");
    let shell_source = include_str!("../../netscope-gui/src/ui/shell.rs");
    let css_source = include_str!("../../../assets/main.css");

    // ── 1. The v0.9.105 WINDOW GROUND is retired wholesale — the
    //      whole-window third surface that broke the shell's
    //      BACKGROUND → ANIMATION → ITEMS stacking is gone from every
    //      layer: no Ground enum member, no for_ground mapping, no
    //      WeatherGroundLayer mount, no .weather-ground-layer rule ───
    assert!(!petals_source.contains("PetalSurface::Ground"));
    assert!(!petals_source.contains("for_ground"));
    assert!(!shell_source.contains("WeatherGroundLayer"));
    assert!(!app_source.contains("WeatherGroundLayer"));
    assert!(!app_source.contains("PetalSurface::Ground"));
    assert!(!css_source.contains(".weather-ground-layer"));
    // The two per-surface waterfalls stand exactly as v0.9.104 shipped
    // them: the sidebar's island midground and the content panel's
    // waterfall, each BACKGROUND → ANIMATION → ITEMS layered.
    assert!(css_source.contains(".sidebar-background-layer"));
    assert!(css_source.contains(".sidebar-midground-layer"));
    assert!(css_source.contains(".sidebar-foreground-layer"));

    // ── 2. The bank is the SIDEBAR ISLAND'S OWN FLOOR — the settle
    //      gate carries the surface arm, a surface switch melts any
    //      standing bank away, and the in-file battery proves the
    //      content panel never gathers a drift ───────────────────────
    assert!(petals_source.contains(
        "if self.kind == WaterfallKind::Snow && self.surface == PetalSurface::Sidebar {"
    ));
    assert!(petals_source.contains(
        "// v0.9.106: the bank is the SIDEBAR island's own floor — a"
    ));
    assert!(petals_source.contains("fn v0106_the_bank_is_the_side_panels_own_floor()"));
    // The bank still rides the sidebar's own rim (the .snowbank anchor
    // pins to its midground's bottom edge, inside the island rim).
    assert!(css_source.contains(".snowbank {"));
    assert!(css_source.contains("z-index: 0;"));

    // ── 3. The SPEED LIFT and the VOLUME LIFT — both families' fall
    //      windows divide by the one shared constant (twice: the rain
    //      arm and the snow arm), the population factors ride the
    //      1.35² compensation so the on-screen count truly reads 35%
    //      fuller despite the faster, shorter-lived members, and the
    //      spawn gate pays its cadence through a BUDGET ACCUMULATOR
    //      (the retired single-shot check ceil-quantised every
    //      sub-tick interval — a 17.5 ms draw under a 16 ms tick
    //      spawned every second tick) so the drawn cadence — and the
    //      lift with it — lands exactly ─────────────────────────────
    assert!(petals_source.contains("pub const WEATHER_SPEED_LIFT: f32 = 1.35;"));
    assert!(petals_source.contains("pub const WEATHER_VOLUME_LIFT: f32 = 1.8225;"));
    assert_eq!(
        petals_source
            .matches("/ WaterfallKind::WEATHER_SPEED_LIFT;")
            .count(),
        2,
        "the rain arm and the snow arm both divide by the speed lift"
    );
    assert!(petals_source.contains("Self::Rain => 16.0 * Self::WEATHER_VOLUME_LIFT,"));
    assert!(petals_source.contains("Self::Snow => 4.8 * Self::WEATHER_VOLUME_LIFT,"));
    assert!(petals_source.contains(
        "let mut budget = dt;"
    ));
    assert!(petals_source.contains(
        "while self.petals.len() < max_petals {"
    ));
    assert!(petals_source.contains(
        "if self.next_spawn_in > budget {"
    ));
    assert!(!petals_source.contains(
        "if self.next_spawn_in.is_zero() && self.petals.len() < max_petals {"
    ));
    // The measurement harness that verified the lift ships with the
    // battery (run it by name; the same harness with the lifts at 1.0
    // reads the v0.9.104 baseline).
    assert!(petals_source.contains("fn measure_v0106_steady_state()"));

    // ── 4. The three performance cuts — the tick BORROWS the control
    //      snapshot (no per-tick 22-string palette clone), the render
    //      side iterates the signal's read guard directly (no wholesale
    //      span-list clone per render), and the span-list writes
    //      coalesce on a 100 ms window with the pending-flag carry ───
    assert!(shell_source.contains("let control_guard = mailbox"));
    assert!(shell_source.contains("let control = &*control_guard;"));
    assert!(!shell_source.contains(".clone()\n                    .expect(\"the petal control mailbox is poisoned\");"));
    assert!(shell_source.contains("for span in population.read().iter() {"));
    assert!(!shell_source.contains("let rendered: Vec<PetalSpan> = population.read().clone();"));
    assert!(shell_source.contains("const SPAN_WRITE_WINDOW: Duration = Duration::from_millis(100);"));
    assert!(shell_source.contains("let mut span_write_pending = false;"));
    assert!(shell_source.contains(
        "let window_open = last_span_write.is_none()"
    ));
    assert!(shell_source.contains(
        "// A membership flip landed inside the window — batch it"
    ));
    // The control-event writes stay immediate-path: the pause branch
    // spends any pending batch with its own clears.
    assert!(shell_source.contains("// v0.9.106: the pause path writes its clears directly"));
}

/// v1.1.0: the family release repository + the AppID law + the agent-folder
/// cleanup — the owner's field report («به صورت دیفالت اپ های ساکورا باید این
/// ادرس گیتهاب رو برای اپدیت چک کنن تمام اپ های ساکورا که من قراره بسازم
/// توی این ریپوی گیتهابه ولی میتونه کاربر درخواست بده یه ریپوی دیگه در نظر
/// گرفته بشه» + «تمیزکاری رو روش انجام بده که روی استارتر انجام دادی فایل
/// ایجنت داخلش هم بروز کن») re-cut §23.12 (Blueprint 4.7.0) and this battery
/// pins the three laws the release carries.
#[test]
fn v0110_the_family_release_repository_the_appid_law_and_the_agent_folder() {
    let release_check_source = include_str!("../src/services/release_check.rs");
    let lib_source = include_str!("../src/lib.rs");
    let desktop_entry_source = include_str!("../src/platform/desktop_entry.rs");
    let persistence_source = include_str!("../src/persistence/mod.rs");

    // ── Item 1: §23.12 — the family release repository by default ─────
    // The release source is the family's ONE shared repository (where every
    // product the owner builds is released), asked through the release-LIST
    // endpoint — never `releases/latest`, which answers for the whole
    // repository and may name a sibling product's release.
    assert!(release_check_source.contains(
        "\"https://api.github.com/repos/cherryCTL/SakuraSmollApps/releases?per_page=100\""
    ));
    assert!(release_check_source.contains("pub const RELEASES_LIST_URL: &str ="));
    assert!(!release_check_source.contains("/releases/latest"));
    // The walk: drafts and prereleases are never candidates…
    assert!(release_check_source.contains("if entry.get(\"prerelease\").and_then(Value::as_bool) == Some(true) {"));
    // …a release of ours = an asset carrying the AppID (§23.10)…
    assert!(release_check_source.contains("if !lower.contains(crate::APP_ID) {"));
    assert!(release_check_source.contains(".or(any_of_ours)"));
    // …the walk function and its honest outcomes.
    assert!(release_check_source.contains("pub fn parse_release_list_check("));
    assert!(release_check_source.contains("fn a_siblings_newer_release_never_masks_our_update()"));
    assert!(release_check_source.contains("fn a_repository_with_only_sibling_releases_says_no_releases_of_ours()"));
    assert!(release_check_source.contains("fn prereleases_and_drafts_are_never_candidates()"));
    assert!(release_check_source.contains("fn the_semver_newest_of_ours_decides_not_the_list_order()"));
    // The product-scoped tag form parses (netscope-v0.9.82).
    assert!(release_check_source.contains("version_from_tag(\"netscope-v0.9.82\")"));

    // ── Item 2: §23.10 — the AppID law, single-sourced in Core ────────
    assert!(lib_source.contains("pub const APP_ID: &str = \"netscope\";"));
    assert!(lib_source.contains("pub const APP_SLUG: &str = \"sakura-netscope\";"));
    assert!(lib_source.contains("pub const APP_DIR_KEY: &str = \"sakura_netscope\";"));
    assert!(lib_source.contains("fn the_appid_derivation_stays_coherent()"));
    // Every system identity slot carries the slug; the folder key rides
    // the one constant (no second hardcoded copy anywhere).
    assert!(desktop_entry_source.contains("pub const DESKTOP_ENTRY_NAME: &str = \"sakura-netscope.desktop\";"));
    assert!(desktop_entry_source.contains("pub const APP_WINDOW_IDENTITY: &str = \"sakura-netscope\";"));
    assert!(persistence_source.contains(".join(crate::APP_DIR_KEY)"));
    assert!(!persistence_source.contains(".join(\"sakura_netscope\")"));

    // ── Item 3: §23.11 — the agent folder, exactly one blueprint ──────
    // The pack's active revision rides in agent/ (4.7.0); the stale root
    // blueprint (4.2.0) is gone; the root AGENTS.md is a pointer.
    let blueprint = include_str!("../../../agent/SAKURA_FAMILY_BLUEPRINT_4.7.0.md");
    assert!(blueprint.contains("BLUEPRINT_VERSION: 4.7.0"));
    assert!(blueprint.contains("cherryCTL/SakuraSmollApps"));
    assert!(!blueprint.contains("one product, one repository\""));
    assert!(!std::path::Path::new("../../SAKURA_FAMILY_BLUEPRINT_4.2.0.md").exists());
    assert!(!std::path::Path::new("../../SAKURA_FAMILY_BLUEPRINT_4.6.0.md").exists());
    assert!(std::path::Path::new("../../agent/AGENTS.md").exists());
    assert!(std::path::Path::new("../../agent/docs/SESSION_STATE.md").exists());
    assert!(std::path::Path::new("../../build.md").exists());
    assert!(std::path::Path::new("../../README.md").exists());
    // The root AGENTS.md points into agent/ and duplicates no rules.
    let root_agents = include_str!("../../../AGENTS.md");
    assert!(root_agents.contains("agent/AGENTS.md"));
    assert!(root_agents.len() < 2000, "the root AGENTS.md is a short pointer, not a second rulebook");
    // The changelog gate still opens with this version.
    assert!(include_str!("../../../CHANGELOG.md").contains("## 1.1.0 ("));
    assert!(include_str!("../../../Cargo.toml").contains("version = \"1.1.1\""));
}
