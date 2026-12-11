//! UI text catalogue.
//!
//! Every user-visible string lives here, once per language. `Texts` is a
//! `Copy` struct of `&'static str` (plus small compose helpers) that is passed
//! down through the component tree, so pages never hard-code copy.
//!
//! Adding a language: append a new `const XX: Texts` block and extend
//! `texts()` / `Language` — no other file needs to know about it.
//!
//! Persian (fa) flips the whole interface to RTL; see `Language::dir`.

use crate::services::diagnostics::{ToolGroup, ToolStatus};

/// Supported UI languages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    En,
    Fa,
}

impl Language {
    /// Parse a persisted settings value.
    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_lowercase().as_str() {
            "fa" | "persian" | "farsi" => Self::Fa,
            _ => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fa => "fa",
        }
    }

    /// Name shown in the language picker, written in its own script.
    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Fa => "فارسی",
        }
    }

    /// HTML `dir` value for the app shell.
    pub fn dir(self) -> &'static str {
        match self {
            Self::En => "ltr",
            Self::Fa => "rtl",
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Self::Fa)
    }

    /// Font stack. When custom fonts were bundled at build time
    /// (`assets/custom_fonts/`, alias `Sakura Custom Font`) they are preferred
    /// for Persian so rendering never falls back to an Arabic system font;
    /// English opts in through the "custom" font-family setting.
    pub fn font_stack(self, family: &str) -> String {
        let base = match family {
            "sans" => "Arial, sans-serif",
            "serif" => "Georgia, serif",
            "mono" => "ui-monospace, monospace",
            _ => "system-ui, sans-serif",
        };
        let custom_prefix = if crate::platform::fonts::fonts_embedded() {
            format!("'{}', ", crate::platform::fonts::CUSTOM_FONT_FAMILY)
        } else {
            String::new()
        };
        match self {
            Self::En if family == "custom" => format!("{custom_prefix}{base}"),
            Self::En => base.to_string(),
            // Persian text must always resolve to the bundled Persian font
            // first — otherwise the webview falls back to whatever Arabic
            // glyph set the OS ships, which renders Persian poorly.
            Self::Fa => {
                format!("{custom_prefix}Vazirmatn, 'Noto Naskh Arabic', 'IRANSans', {base}")
            }
        }
    }
}

pub fn texts(language: Language) -> &'static Texts {
    match language {
        Language::En => &EN,
        Language::Fa => &FA,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Texts {
    /// Owning language; used by the compose helpers.
    pub lang: Language,

    /// v0.9.16: the localized product name. The terminal brand rows (the
    /// dashboard's title bar, the About identity block, the logo tree) read
    /// it instead of the Latin `APP_NAME` so the Persian interface carries
    /// «ساکورا نت‌اسکوپ» — with the blossom mark on its RIGHT, the way RTL
    /// brand lockups read. The GUI keeps using `brand_name` (the long
    /// descriptive translation) for its window title.
    pub product_name: &'static str,

    // ── Navigation ────────────────────────────────────────────────────────
    pub nav_dashboard: &'static str,
    pub nav_configs: &'static str,
    pub nav_mirrors: &'static str,
    pub nav_speedtest: &'static str,
    pub nav_traffic: &'static str,
    pub nav_ssh: &'static str,
    pub nav_diagnostics: &'static str,
    pub nav_settings: &'static str,
    pub nav_glossary: &'static str,
    pub nav_shortcuts: &'static str,
    pub nav_about: &'static str,

    // ── Common actions ────────────────────────────────────────────────────
    pub refresh: &'static str,
    pub pause: &'static str,
    pub resume: &'static str,
    pub stop: &'static str,
    pub test: &'static str,
    pub cancel: &'static str,
    pub confirm: &'static str,
    pub copy: &'static str,
    pub delete: &'static str,
    pub rename: &'static str,
    pub save: &'static str,
    pub close: &'static str,
    pub connect: &'static str,

    // ── Configs ────────────────────────────────────────────────────────────
    pub configs_scan_local: &'static str,
    pub configs_fetch_remote: &'static str,
    pub configs_refresh_all: &'static str,
    pub configs_copy_all: &'static str,
    pub configs_links: &'static str,
    pub configs_count: &'static str,
    pub configs_progress: &'static str,
    pub configs_ready: &'static str,
    /// v0.9.90: the progress island's resting-after-work title word
    /// («Progress ✿ Finished»).
    pub configs_finished: &'static str,
    /// v0.9.90: the progress island's TITLE words — the short busy-state
    /// labels that ride beside the spinner (`Progress ◓ Fetching…`).
    pub configs_scanning_short: &'static str,
    pub configs_fetching_short: &'static str,
    pub configs_scanning: &'static str,
    pub configs_fetching: &'static str,
    pub configs_no_links: &'static str,
    pub configs_empty_hint: &'static str,
    pub configs_copied: &'static str,
    pub configs_error: &'static str,

    // ── Configs (v0.9.0: full state machine, filters, VPN settings) ──────
    pub configs_cancel: &'static str,
    pub configs_copy_link: &'static str,
    pub configs_filter_all: &'static str,
    pub configs_filter_local: &'static str,
    pub configs_filter_remote: &'static str,
    pub configs_filter_protocol: &'static str,
    pub configs_filter_source: &'static str,
    pub configs_stats_total: &'static str,
    pub configs_stats_local: &'static str,
    pub configs_stats_remote: &'static str,
    pub configs_stats_files: &'static str,
    pub configs_stats_converted: &'static str,
    pub configs_stats_failed: &'static str,
    pub configs_stats_sources: &'static str,
    pub configs_stats_sources_failed: &'static str,
    pub configs_current_dir: &'static str,
    pub configs_directories: &'static str,
    pub configs_file_results: &'static str,
    pub configs_idle: &'static str,
    pub configs_success: &'static str,
    pub configs_partial: &'static str,
    pub configs_none_found: &'static str,
    pub configs_cancelled: &'static str,
    pub configs_status_converted: &'static str,
    pub configs_status_partially: &'static str,
    pub configs_status_empty: &'static str,
    pub configs_status_invalid: &'static str,
    pub configs_status_unsupported: &'static str,
    pub configs_status_locked: &'static str,
    pub configs_status_read_error: &'static str,
    pub configs_status_parse_error: &'static str,
    pub configs_status_conversion_error: &'static str,
    pub configs_status_trash_error: &'static str,
    pub configs_locked_detail: &'static str,
    pub configs_info: &'static str,
    pub configs_stats_title: &'static str,
    pub configs_file_deleted: &'static str,
    pub configs_file_kept: &'static str,
    pub configs_clear: &'static str,
    pub configs_delete: &'static str,
    pub configs_delete_failed: &'static str,
    /// v0.9.72: the NPV passphrase manager (locked-container unlock).
    pub configs_passwords: &'static str,
    pub configs_passwords_title: &'static str,
    pub configs_passwords_hint: &'static str,
    pub configs_passwords_name: &'static str,
    pub configs_passwords_secret: &'static str,
    pub configs_passwords_icon: &'static str,
    pub configs_passwords_add: &'static str,
    pub configs_passwords_remove: &'static str,
    pub configs_passwords_empty: &'static str,
    pub configs_passwords_limit: &'static str,
    pub configs_passwords_invalid: &'static str,
    pub configs_passwords_stored_locally: &'static str,
    /// v0.9.72: the author-information dialog of locked NPVS files.
    pub configs_author_button: &'static str,
    pub configs_author_title: &'static str,
    pub configs_author_hint: &'static str,
    pub configs_author_methods: &'static str,
    pub configs_author_generation: &'static str,
    pub configs_author_empty: &'static str,
    /// v0.9.72: the live progress island between the output and the file
    /// results (spinner + endpoint/passphrase counters).
    pub configs_progress_endpoints: &'static str,
    pub configs_progress_done: &'static str,
    pub configs_progress_ok: &'static str,
    pub configs_progress_failed: &'static str,

    // ── Settings → VPN ────────────────────────────────────────────────────
    pub category_vpn: &'static str,
    pub vpn_local_directories: &'static str,
    pub vpn_remote_sources: &'static str,
    pub vpn_add_folder: &'static str,
    pub vpn_restore_defaults: &'static str,
    pub vpn_missing_dir: &'static str,
    pub vpn_remove_after: &'static str,
    pub vpn_add_source: &'static str,
    pub vpn_edit_source: &'static str,
    pub vpn_remove_source: &'static str,
    /// v0.9.4: the Delete action button on VPN folder/source rows.
    pub vpn_delete: &'static str,
    pub vpn_source_name: &'static str,
    pub vpn_source_url: &'static str,
    pub vpn_refresh_source: &'static str,
    pub vpn_enable: &'static str,
    pub vpn_disable: &'static str,
    pub vpn_refresh_all_sources: &'static str,
    pub vpn_last_checked: &'static str,
    pub vpn_never: &'static str,
    pub vpn_valid: &'static str,
    pub vpn_invalid: &'static str,
    pub vpn_no_directories: &'static str,
    pub vpn_no_sources: &'static str,
    pub vpn_source_dialog_add_title: &'static str,
    pub vpn_source_dialog_edit_title: &'static str,
    pub vpn_invalid_url: &'static str,
    pub vpn_status_ok: &'static str,
    pub vpn_status_error: &'static str,
    pub vpn_status_empty: &'static str,
    pub vpn_status_partial: &'static str,
    pub vpn_status_not_checked: &'static str,
    pub vpn_status_disabled: &'static str,
    pub vpn_status_unsupported: &'static str,
    pub vpn_source_info: &'static str,
    pub vpn_source_details: &'static str,
    pub vpn_source_status: &'static str,
    pub vpn_source_error_label: &'static str,
    pub vpn_source_enabled_field: &'static str,

    // ── Dashboard ─────────────────────────────────────────────────────────
    pub connected: &'static str,
    pub local_only: &'static str,
    pub offline: &'static str,
    pub unknown_state: &'static str,
    pub scanning: &'static str,
    pub idle: &'static str,
    pub paused_prefix: &'static str,
    pub not_updated_yet: &'static str,
    pub network_environment: &'static str,
    pub sampled_at: &'static str,
    // v0.3.6: four labelled columns — network / addresses / performance / proxy.
    pub col_network: &'static str,
    pub col_addresses: &'static str,
    pub col_performance: &'static str,
    pub col_proxy: &'static str,
    pub tile_connection: &'static str,
    pub tile_interface: &'static str,
    pub tile_wifi: &'static str,
    pub tile_vpn: &'static str,
    pub tile_local_ip: &'static str,
    pub tile_gateway: &'static str,
    pub tile_gateway_rtt: &'static str,
    pub tile_public_ip: &'static str,
    pub tile_public_location: &'static str,
    pub tile_direct_ip: &'static str,
    pub tile_direct_location: &'static str,
    pub tile_dns: &'static str,
    pub tile_download_rate: &'static str,
    pub tile_upload_rate: &'static str,
    pub tile_proxy_ip: &'static str,
    pub tile_proxy_location: &'static str,
    pub tile_system_proxy: &'static str,
    /// v0.9.82: the dashboard proxy column's FIRST row — the chosen
    /// (default) prefix's own name, above "System proxy".
    pub tile_proxy_name: &'static str,
    pub tile_netscope_proxy: &'static str,
    pub tile_proxy_status: &'static str,
    pub international_network: &'static str,
    pub local_network: &'static str,
    /// v0.5.2: dedicated dashboard islands for the two site scopes.
    pub international_sites: &'static str,
    /// v0.9.28: renamed from "Iranian sites" — the local-sites island is
    /// country-agnostic now (country presets + user prefixes).
    pub local_sites: &'static str,
    /// v0.9.28: the target-prefix system (manage islands, preset picker).
    pub manage_items: &'static str,
    pub prefix_label: &'static str,
    pub add_item: &'static str,
    pub edit_item: &'static str,
    pub add_prefix: &'static str,
    pub rename_label: &'static str,
    pub delete_prefix: &'static str,
    /// v0.9.81: the dimmed delete-prefix button's hint — a single prefix in
    /// the dropdown cannot delete itself out from under the island.
    pub delete_prefix_last_hint: &'static str,
    pub item_name_label: &'static str,
    pub item_host_label: &'static str,
    pub no_items: &'static str,
    pub no_prefixes: &'static str,
    pub invalid_host: &'static str,
    pub duplicate_item: &'static str,
    pub name_required: &'static str,
    pub prefix_exists: &'static str,
    pub responding: &'static str,
    pub section_providers: &'static str,
    pub section_sites: &'static str,
    pub section_mirrors: &'static str,
    pub scanning_disabled: &'static str,
    pub scanning_disabled_detail: &'static str,
    pub no_targets: &'static str,
    pub no_targets_detail: &'static str,
    pub error_hidden_privacy: &'static str,
    pub host_hidden_privacy: &'static str,
    pub right_click_hint: &'static str,
    // Details dialog
    pub d_host: &'static str,
    pub d_checks: &'static str,
    pub d_note: &'static str,
    pub d_state: &'static str,
    pub d_reachability: &'static str,
    pub d_latest_rtt: &'static str,
    pub d_rtt_stats: &'static str,
    pub d_loss: &'static str,
    pub d_check_outcomes: &'static str,
    pub d_history: &'static str,
    pub d_no_samples: &'static str,
    pub d_region_global: &'static str,
    pub d_region_inside: &'static str,
    pub d_group_provider: &'static str,
    pub d_group_site: &'static str,
    pub d_cycles: &'static str,
    pub d_samples: &'static str,

    // ── Mirrors ───────────────────────────────────────────────────────────
    pub global_mirrors: &'static str,
    pub local_mirrors: &'static str,
    pub current_mirrors: &'static str,
    pub not_scanned: &'static str,
    pub not_scanned_detail: &'static str,
    pub enable_global_mirrors: &'static str,
    pub enable_local_mirrors: &'static str,
    pub last_tested: &'static str,
    pub fastest: &'static str,
    pub not_measured: &'static str,
    pub connection_check_note: &'static str,

    // ── Speed test ────────────────────────────────────────────────────────
    pub choose_region: &'static str,
    pub scope_global: &'static str,
    pub scope_local: &'static str,
    pub global_endpoints: &'static str,
    pub local_endpoints: &'static str,
    pub test_running: &'static str,
    pub result: &'static str,
    pub download: &'static str,
    pub upload: &'static str,
    pub latency: &'static str,
    pub jitter: &'static str,
    pub data_used: &'static str,
    pub failed: &'static str,
    pub server_hidden_privacy: &'static str,
    pub endpoint_hidden: &'static str,
    pub endpoint_health: &'static str,
    pub refresh_health: &'static str,
    pub no_health: &'static str,
    pub no_health_detail: &'static str,
    pub speed_failed: &'static str,

    // ── Traffic watch ─────────────────────────────────────────────────────
    pub connection_inventory: &'static str,
    pub col_process: &'static str,
    pub col_local: &'static str,
    pub col_destination: &'static str,
    pub col_route: &'static str,
    pub col_state: &'static str,
    pub no_connections: &'static str,
    pub no_connections_detail: &'static str,
    pub no_match_connections: &'static str,
    pub no_match_connections_detail: &'static str,
    pub traffic_unavailable: &'static str,
    /// v0.9.19: the Traffic Watch search box placeholder — exactly "find...",
    /// nothing else.
    pub traffic_find_placeholder: &'static str,
    /// v0.9.27: the prefix fast-search island title (below the
    /// connection inventory).
    pub prefix_island: &'static str,
    /// v0.9.27: the new-prefix input placeholder.
    pub prefix_placeholder: &'static str,
    /// v0.9.27: the save button beside the new-prefix input.
    pub prefix_save: &'static str,
    /// v0.9.27: label above the saved prefix chips.
    pub prefix_saved: &'static str,
    /// v0.9.27: the remove (×) button aria label on a saved chip.
    pub prefix_remove: &'static str,
    /// v0.9.29: the connection details dialog's "save the IP" button —
    /// pushes the row's host into the saved prefix list.
    pub save_ip_prefix: &'static str,
    /// v0.9.29: the connection details dialog's "save the app" button —
    /// pushes the row's process name into the saved prefix list.
    pub save_app_prefix: &'static str,
    /// v0.9.29: raised in the prefix island when the verified write-through
    /// could not persist the list (both attempts failed).
    pub prefix_persist_error: &'static str,
    /// v0.9.56: the Make-prefix flow — the island's heading button, the
    /// dialog's field labels, its type choices, its icon row, the
    /// edit/delete actions and the empty island note (the field report:
    /// "instead of one box to type an IP into, a full section that asks
    /// for the pieces: name / address / port / type / icon").
    pub make_prefix: &'static str,
    pub edit_prefix: &'static str,
    pub prefix_field_name: &'static str,
    pub prefix_field_address: &'static str,
    pub prefix_field_port: &'static str,
    pub prefix_field_type: &'static str,
    pub prefix_field_icon: &'static str,
    pub prefix_kind_all: &'static str,
    pub prefix_kind_socks: &'static str,
    pub prefix_kind_http: &'static str,
    pub prefix_kind_https: &'static str,
    pub prefix_empty: &'static str,
    /// v0.9.27: the results menu title — the processes matching a prefix.
    pub prefix_results_title: &'static str,
    /// v0.9.27: the empty result line when nothing matches a prefix.
    pub prefix_no_matches: &'static str,
    /// v0.9.27: the match-count note inside the results menu.
    pub prefix_matching: &'static str,
    pub selected_connection: &'static str,
    pub process: &'static str,
    pub pid: &'static str,
    pub protocol_state: &'static str,
    pub local: &'static str,
    pub destination: &'static str,
    pub route: &'static str,
    pub interface: &'static str,
    pub interface_unknown: &'static str,
    pub updated: &'static str,
    pub auto_sampling_paused: &'static str,
    pub auto_sampling_on: &'static str,
    /// v0.9.56: the auto-refresh toggle's CONSTANT label — the button's
    /// colour carries the on/off state now (a field report: "instead of
    /// auto-refresh off/on, change the button's own colour: on reads
    /// lit, off reads unlit"), so the text no longer flips with the
    /// state.
    pub auto_refresh_toggle: &'static str,

    // ── Traffic usage measurement (v0.9.17) ──────────────────────────
    /// Toggle button beside auto-refresh: start a usage session.
    pub measure_start: &'static str,
    /// Toggle button while a session runs: stop it.
    pub measure_stop: &'static str,
    /// Table column header for the live session usage.
    pub usage_col: &'static str,
    /// Details row: lifetime total data usage of the process.
    pub usage_total: &'static str,
    /// Details row: usage of the last completed measurement session.
    pub usage_last_checked: &'static str,
    /// Placeholder when no measurement ever ran for the process.
    pub usage_none: &'static str,
    /// Process category badge: desktop application.
    pub cat_app: &'static str,
    /// Process category badge: system service.
    pub cat_system: &'static str,
    /// Process category badge: systemd child.
    pub cat_systemd: &'static str,
    /// Process category badge: kernel thread.
    pub cat_kernel: &'static str,
    /// Process category badge: plain process.
    pub cat_plain: &'static str,
    /// Info-island row label for the process category.
    pub cat_label: &'static str,
    /// TUI search-bar row label.
    pub tui_search_hint: &'static str,
    /// v0.9.92: the Traffic-watch search page's results-island title word
    /// (`connections ~ 12`).
    pub tui_traffic_matches: &'static str,
    /// v0.9.92: the `/` search page's own foot (the table's foot words do
    /// not apply while the page owns the keyboard).
    pub tui_foot_traffic_search: &'static str,

    // ── SSH ───────────────────────────────────────────────────────────────
    pub ssh_eyebrow: &'static str,
    pub ssh_server: &'static str,
    pub service: &'static str,
    pub boot: &'static str,
    pub port: &'static str,
    pub listeners: &'static str,
    pub no_manager_note: &'static str,
    pub advanced_settings: &'static str,
    pub connect_island: &'static str,
    pub quick_connect: &'static str,
    pub quick_connect_hint: &'static str,
    pub no_lan_address: &'static str,
    pub show_qr: &'static str,
    pub hide_qr: &'static str,
    pub copy_command: &'static str,
    pub host_field: &'static str,
    pub username_field: &'static str,
    pub port_field: &'static str,
    pub connect_terminal: &'static str,
    pub sessions_devices: &'static str,
    pub no_sessions: &'static str,
    pub no_devices: &'static str,
    pub incoming: &'static str,
    pub outgoing: &'static str,
    pub keys_access: &'static str,
    pub generate_key: &'static str,
    pub no_keys: &'static str,
    pub install_section: &'static str,
    pub remote_host_field: &'static str,
    pub remote_user_field: &'static str,
    pub remote_port_field: &'static str,
    pub install_key: &'static str,
    pub key_backups: &'static str,
    pub key_backup_on: &'static str,
    pub key_backup_off: &'static str,
    pub incoming_access: &'static str,
    pub no_authorized: &'static str,
    pub paste_public_key: &'static str,
    pub device_name: &'static str,
    pub allow_device: &'static str,
    pub setup_security: &'static str,
    pub run_audit: &'static str,
    pub run_privileged: &'static str,
    pub safe_baseline: &'static str,
    pub effective_settings: &'static str,
    pub config_unreadable: &'static str,
    pub listen_sockets: &'static str,
    pub host_keys: &'static str,
    pub firewall: &'static str,
    pub last_baseline: &'static str,
    pub confirm_service_change: &'static str,
    pub sudo_note: &'static str,
    pub generate_dialog_title: &'static str,
    pub generate_dialog_body: &'static str,
    pub generate_button: &'static str,
    pub revoke_title: &'static str,
    pub revoke_body: &'static str,
    pub revoke_button: &'static str,
    pub baseline_title: &'static str,
    pub baseline_body: &'static str,
    pub baseline_button: &'static str,
    pub rename_title: &'static str,
    pub rename_placeholder: &'static str,
    pub save_name: &'static str,
    pub lan_addresses_hidden: &'static str,

    // ── Settings ──────────────────────────────────────────────────────────
    pub category_appearance: &'static str,
    pub category_monitoring: &'static str,
    /// The canonical Default Interface label shared by the TUI General
    /// setting and the GUI first-run setup screen.
    pub default_interface_label: &'static str,
    /// v0.8.0: the Default Interface scope note — a different choice switches
    /// immediately and becomes the saved default for future launches.
    pub default_interface_note: &'static str,
    /// v0.7.0: scope note marking GUI-window settings inside the TUI.
    pub applies_to_gui_window: &'static str,
    pub theme_surfaces: &'static str,
    pub typography: &'static str,
    pub language_label: &'static str,
    pub theme_label: &'static str,
    pub mode_label: &'static str,
    pub density_label: &'static str,
    pub font_family_label: &'static str,
    pub font_size_label: &'static str,
    pub line_height_label: &'static str,
    pub window_controls_island: &'static str,
    pub use_native_title_bars: &'static str,
    pub native_title_bars_detail: &'static str,
    pub show_controls: &'static str,
    pub built_in_controls_detail: &'static str,
    pub control_style_label: &'static str,
    /// v0.9.49: the MATERIAL STYLE setting — the physical character of
    /// the surfaces (Default / Aero glass / Aqua enamel), independent of
    /// the theme and the appearance mode.
    pub material_style_label: &'static str,
    /// v0.9.49: the three material options. "Aero" and "Aqua" are
    /// product names — they stay untranslated in both languages.
    pub opt_material_default: &'static str,
    pub opt_material_aero: &'static str,
    pub opt_material_aqua: &'static str,
    pub icon_set_label: &'static str,
    pub control_size_label: &'static str,
    pub control_gap_label: &'static str,
    pub control_order_label: &'static str,
    pub animation_label: &'static str,
    pub reduced_motion: &'static str,
    /// v0.9.48: the reduce-motion row's scope line — the toggle governs
    /// the UI micro-animations alone now.
    pub reduced_motion_detail: &'static str,
    /// v0.9.48: the Animations island's rows — the re-cut ladder select
    /// (full / half / minimum / off) and the two PER-SURFACE backdrop
    /// switches (the sidebar's and the content panel's — separate, per
    /// the field report). v0.9.62: the rows renamed off "waterfall"
    /// (a field report: "rename the waterfall animations to something
    /// like background animations — and give the content and sidebar
    /// waterfalls new names too") — the sidebar's row and the content
    /// panel's row now speak as "backdrops".
    pub animation_level_label: &'static str,
    pub sidebar_waterfall_label: &'static str,
    pub sidebar_waterfall_detail: &'static str,
    pub content_waterfall_label: &'static str,
    pub content_waterfall_detail: &'static str,
    /// v0.9.54→v0.9.62: the BACKGROUND ANIMATION picker — the family BOTH
    /// surfaces fly, and its three options (flower / ocean / blink).
    /// v0.9.62 renamed the picker off "waterfall" (a field report:
    /// "rename the waterfall animations to something like background
    /// animations") and the Bubble family became OCEAN (a field report:
    /// "rename bubble to ocean") — the persisted slugs stay untouched.
    /// The v0.9.49 Transparency labels retired with the slider
    /// (a field report: "remove the transparency slider from the
    /// settings and just apply 50% on both Aqua and Aero").
    pub waterfall_animation_label: &'static str,
    pub opt_waterfall_flower: &'static str,
    pub opt_waterfall_bubble: &'static str,
    pub opt_waterfall_blink: &'static str,
    /// v0.9.97: the Rain and Snow families (the field report's own two
    /// new weathers — v0.9.100: both fly the shared three-mood sky).
    pub opt_waterfall_rain: &'static str,
    pub opt_waterfall_snow: &'static str,
    // ── v0.9.77: the Sound island (Personalization → Sound) ────────
    /// The island's own title.
    pub sound_island: &'static str,
    /// The master volume slider's label (percent 0..100, 0 = mute).
    pub sound_volume_label: &'static str,
    /// The slider's unit suffix.
    pub sound_volume_unit: &'static str,
    /// The click/toggle feedback row.
    pub sound_click_label: &'static str,
    /// The completion-sound row (config fetch / mirror test / speed test
    /// / installed update).
    pub sound_completion_label: &'static str,
    /// The notify-send bridge row — desktop notifications for finished
    /// background jobs.
    pub sound_notify_label: &'static str,
    /// The notify-send notification's summary line.
    pub sound_notify_summary: &'static str,
    /// The per-job notification bodies.
    pub sound_notify_configs: &'static str,
    pub sound_notify_copy: &'static str,
    pub sound_notify_mirrors: &'static str,
    pub sound_notify_speed: &'static str,
    pub sound_notify_update: &'static str,
    // ── v0.9.78: the Sound customize page (Personalization → Sound →
    // button) ──
    /// The "Customize sound" button — the report named it verbatim
    /// («زییر دکمه ی پخش نمونه یدونه دکمه دیگه بزار به اسم کاستومایز
    /// صدا»).
    pub sound_customize_button: &'static str,
    /// The customize page's back button (returns to the settings tabs).
    /// v0.9.79: one word («برگشت»), not a sentence.
    pub sound_customize_back: &'static str,
    /// The per-row preview (play this one sound now) button.
    pub sound_customize_preview: &'static str,
    /// v0.9.78 → v0.9.80: the per-row theme-catalog dropdown's one-word
    /// label — removed with the v0.9.79 dropdown, restored when the
    /// report brought the dropdown back («اونم برشگردون به اضافه ی
    /// چیزایی که الان داریم»). One word, the no-extra-copy rule.
    pub sound_customize_pick: &'static str,
    /// v0.9.79: the per-row CUSTOM-sound button — opens the native file
    /// picker (mp3/wav/ogg…) and binds the picked file to that event
    /// («دکمه کنار هر صدایی اضافه کن که نوشته باشه کاستوم»).
    pub sound_customize_custom: &'static str,
    /// The page-level "reset every binding and volume to the defaults"
    /// button. v0.9.79: one word («پیش‌فرض»), not a sentence.
    pub sound_customize_reset: &'static str,
    /// The per-event row names, in the customize page's row order.
    pub sound_event_click: &'static str,
    pub sound_event_toggle_on: &'static str,
    pub sound_event_toggle_off: &'static str,
    pub sound_event_config: &'static str,
    pub sound_event_copy: &'static str,
    pub sound_event_mirror: &'static str,
    pub sound_event_speed: &'static str,
    pub sound_event_update_installed: &'static str,
    pub sound_event_update_available: &'static str,
    pub sound_event_notify: &'static str,
    pub monitoring_intervals: &'static str,
    pub interval_label: &'static str,
    pub history_label: &'static str,
    pub timeout_label: &'static str,
    pub degraded_label: &'static str,
    pub parallel_label: &'static str,
    pub ip_refresh_label: &'static str,
    pub ip_family_label: &'static str,
    pub dns_host_label: &'static str,
    pub scanning_groups: &'static str,
    pub scan_global_providers: &'static str,
    pub scan_global_sites: &'static str,
    pub scan_global_mirrors: &'static str,
    pub scan_local_providers: &'static str,
    pub scan_local_sites: &'static str,
    pub scan_local_mirrors: &'static str,
    pub proxy_island: &'static str,
    pub proxy_host_label: &'static str,
    pub proxy_port_label: &'static str,
    pub proxy_type_label: &'static str,
    pub use_proxy_tests: &'static str,
    /// v0.9.81: the two state pills' on/off suffix («remove originals ~ on»)
    /// — one pair of words shared by every pill button.
    pub state_on: &'static str,
    pub state_off: &'static str,
    /// v0.9.81: the proxy prefix dialog + chips (name, icon, make default).
    pub proxy_prefix_name_label: &'static str,
    pub proxy_icon_label: &'static str,
    pub proxy_make_default: &'static str,
    pub proxy_edit_prefix: &'static str,
    pub proxy_no_prefixes: &'static str,
    pub proxy_prefix_exists: &'static str,
    pub proxy_invalid_port: &'static str,
    pub speedtest_proxy_label: &'static str,
    pub save_failed: &'static str,
    pub appearance_note: &'static str,

    // ── Diagnostics & About ───────────────────────────────────────────────
    pub requirements: &'static str,
    /// v0.9.19: the first-run setup island's title.
    pub setup_island: &'static str,
    /// v0.9.19: the single start action on the setup island — starts the
    /// interface chosen in the Default interface dropdown.
    pub setup_start: &'static str,
    /// v0.9.95: the TUI setup gate's LIVE action — use the program as it
    /// runs now, without installing it (the gate's safe default).
    pub setup_action_live: &'static str,
    /// v0.9.19: the Default interface dropdown's two option labels.
    pub setup_interface_gui: &'static str,
    pub setup_interface_tui: &'static str,
    pub tools_available: &'static str,
    pub recheck_tools: &'static str,
    pub available: &'static str,
    pub missing: &'static str,
    /// v0.9.4: green status for a missing tool whose alternative is
    /// installed (xclip ← wl-copy, xsel ← xclip, …).
    pub alternative_installed: &'static str,
    pub info: &'static str,
    pub app_version: &'static str,
    pub operating_system: &'static str,
    pub architecture: &'static str,
    pub gui_toolkit: &'static str,
    pub display_backend: &'static str,
    pub distribution: &'static str,
    pub diagnostics: &'static str,
    pub open_glossary: &'static str,
    pub open_shortcuts: &'static str,
    // v0.4.3: Uninstall / cleanup page reached from About.
    pub open_uninstall: &'static str,
    pub nav_uninstall: &'static str,
    pub uninstall_clean: &'static str,
    pub uninstall_farewell: &'static str,
    pub uninstall_missing: &'static str,
    /// v0.9.80: the uninstall page's restyled section headings (the
    /// install/update pages' own look — the report: «ظاهر این صفحه رو
    /// هم به روز کن مثل همون کاری که با صفحه ی نصب و اپدیت کردی»).
    pub uninstall_section_items: &'static str,
    /// v0.9.80: the backup section's heading.
    pub uninstall_section_backup: &'static str,
    /// v0.9.80: the "Backup this version" checkbox — OFF by default (the
    /// report: «به صورت دیفالت هم تیکشو خاموش کن»); ticked, the app's
    /// files are CUT to the Desktop instead of deleted («برای تست»).
    pub uninstall_backup_label: &'static str,
    pub uninstall_item_settings: &'static str,
    pub uninstall_item_data: &'static str,
    pub uninstall_item_cache: &'static str,
    pub uninstall_item_launcher: &'static str,
    pub uninstall_item_icon: &'static str,
    pub uninstall_item_suite: &'static str,
    pub uninstall_item_binary: &'static str,
    /// v0.5.3: desktop shortcut written by the Install flow (~/Desktop).
    pub uninstall_item_desktop_shortcut: &'static str,
    /// v0.5.3: AppImage copy in ~/Applications or ~/AppImages.
    pub uninstall_item_home_copy: &'static str,
    /// v0.9.22: the `sakura-netscope` terminal command in ~/.local/bin.
    pub uninstall_item_path_command: &'static str,

    // ── Install flow (About page, v0.5.3) ────────────────────────────────
    pub open_install: &'static str,
    /// v0.7.0 (Blueprint 4.1.0 §21.10): the fifth About action — the safe
    /// persistent restart switch to the other frontend.
    pub switch_to_tui: &'static str,
    pub install_title: &'static str,
    /// Option A: copy the AppImage into a home folder.
    pub install_option_home: &'static str,
    /// Option B: write the .desktop entry.
    pub install_option_entry: &'static str,
    /// Option C: create a desktop shortcut.
    pub install_option_desktop: &'static str,
    /// v0.9.22: Option D — the `sakura-netscope` terminal command in
    /// ~/.local/bin (always launches the TUI frontend).
    pub install_option_path: &'static str,
    pub install_apps_folder: &'static str,
    pub install_appimages_folder: &'static str,
    pub install_confirm: &'static str,
    pub install_cancel: &'static str,
    /// Note shown after a successful install (with the target path).
    pub install_done: &'static str,
    /// Shown when nothing was selected in the install dialog.
    pub install_nothing_selected: &'static str,
    /// Shown when the app is not running from an AppImage.
    pub install_needs_appimage: &'static str,
    /// Where the copied AppImage lives (label prefix in the dialog).
    pub install_location_label: &'static str,

    // ── Self-update (v0.9.63) ────────────────────────────────────────────
    /// The self-update popup's title.
    pub update_title: &'static str,
    /// The ✓ button: run the update.
    pub update_confirm: &'static str,
    /// The ✗ button: decline this run's update.
    pub update_decline: &'static str,
    /// Shown while the update runs.
    pub update_busy: &'static str,
    /// The ✗ button after the update ran (done or failed).
    pub update_close: &'static str,
    /// Prefix of the failure note.
    pub update_failed: &'static str,
    /// v0.9.64: the mini change summary's heading in the popup.
    pub update_notes_heading: &'static str,

    // ── v0.9.70: the update center (check · download · three-state button) ──
    /// The About install button while an install exists (opens the check).
    pub about_button_installed: &'static str,
    /// The About install button while an update waits (re-opens the offer).
    pub about_button_update: &'static str,
    /// The check dialog's title (also the offer's, as before).
    pub update_check_title: &'static str,
    /// Under the spinning blossom while GitHub is asked.
    pub update_check_looking: &'static str,
    /// The clickable headline when the check found a newer release.
    pub update_available_headline: &'static str,
    /// The note when the newest release is not newer than this build.
    pub update_check_uptodate: &'static str,
    /// The note when the repository has no releases yet.
    pub update_check_no_releases: &'static str,
    /// Prefix of a failed check / download note.
    pub update_check_failed: &'static str,
    /// Heading of the remote release's patch list.
    pub update_remote_notes_heading: &'static str,
    /// Under the spinner while the update downloads.
    pub update_download_busy: &'static str,
    /// Under the spinner while the downloaded update installs.
    pub update_install_busy: &'static str,
    /// The small hint under the check's spinner (which repo is asked).
    pub update_check_source: &'static str,

    // ── v0.9.71: the install dialog's second bloom (sections · picker · tidy-up · schedule) ──
    /// The refreshed install dialog's subtitle line under the title.
    pub install_subtitle: &'static str,
    /// The "where the app lands" section's heading.
    pub install_section_location: &'static str,
    /// The "desktop integration" section's heading.
    pub install_section_integration: &'static str,
    /// The "keep updated" section's heading.
    pub install_section_updates: &'static str,
    /// The file-picker option — the report's own "choose installation
    /// folder" ask («فایل پیکر سیستم رو باز کنه و بپرسه کدوم پوشه نصب شه").
    pub install_choose_folder: &'static str,
    /// The tidy-up checkbox — trash the RUNNING copy after the copy lands.
    pub install_option_trash_source: &'static str,
    /// Label of the scheduled-check dropdown in the install dialog.
    pub update_interval_label: &'static str,
    /// The caption under the dropdown (what the scheduled check does).
    pub update_interval_caption: &'static str,
    /// The dropdown's "never" rung (the shipped default).
    pub update_interval_never: &'static str,
    /// The dropdown's "every day" rung.
    pub update_interval_every_day: &'static str,
    /// The dropdown's "every N days" rung template ({days}).
    pub update_interval_every_days: &'static str,

    // ── Glossary ──────────────────────────────────────────────────────────
    pub glossary_intro: &'static str,
    pub glossary_title: &'static str,
    pub glossary: &'static [(&'static str, &'static str)],

    // ── Shortcuts page ────────────────────────────────────────────────────
    pub shortcuts_intro: &'static str,
    pub registered_shortcuts: &'static str,
    pub shortcuts_macos_note: &'static str,

    // ── Finding menu (Ctrl+F) ───────────────────────────────────────────────
    pub search_and_filter: &'static str,
    pub search_placeholder: &'static str,
    /// v0.5.1: the active placeholder shown while the empty field is focused.
    pub search_placeholder_active: &'static str,
    pub search_no_results: &'static str,
    pub search_no_results_detail: &'static str,
    // v0.4.3: the bottom hint row was replaced by per-kind toggle boxes
    // (page / target / mirror / process / term) that filter the results.
    pub search_kind_page: &'static str,
    pub search_kind_target: &'static str,
    pub search_kind_mirror: &'static str,
    pub search_kind_process: &'static str,
    pub search_kind_term: &'static str,

    // Known service-value translations used by map_value.
    pub value_not_detected: &'static str,
    pub value_not_sampled: &'static str,
    pub value_hidden_privacy: &'static str,
    pub value_not_configured: &'static str,
    pub value_reachable: &'static str,
    pub value_unreachable: &'static str,
    pub value_ethernet: &'static str,
    pub value_wifi: &'static str,
    pub value_unknown: &'static str,
    pub value_routing_traffic: &'static str,
    pub value_present_not_routing: &'static str,

    // ── Branding & window chrome ──────────────────────────────────────────
    pub brand_name: &'static str,
    pub window_title: &'static str,
    pub ui_scale_label: &'static str,
    pub tooltip_minimise: &'static str,
    pub tooltip_maximise: &'static str,
    pub tooltip_restore: &'static str,
    pub tooltip_close: &'static str,
    /// v0.9.36: the dock-side search launcher's tooltip / aria label (the
    /// magnifier beside the window-controls dock opens the finding menu).
    pub tooltip_search: &'static str,
    /// v0.9.22: tooltip on the small drag strip above the content area.
    pub window_drag_hint: &'static str,
    /// v0.9.31: tooltips on the sidebar collapse toggle — the button that
    /// slides the left panel away and back.
    pub sidebar_collapse: &'static str,
    pub sidebar_expand: &'static str,
    /// v0.9.32: the manage-item sort dropdown (Settings → Monitoring, one
    /// per manage island). The label names the control; the options order
    /// the selected prefix's items by live scan metrics, best or worst
    /// first, plus the manual default order.
    pub sort_label: &'static str,
    pub sort_default: &'static str,
    pub sort_fastest: &'static str,
    pub sort_slowest: &'static str,
    pub sort_best_ping: &'static str,
    pub sort_worst_ping: &'static str,
    pub sort_best_reachability: &'static str,
    pub sort_worst_reachability: &'static str,
    pub sort_best_response: &'static str,
    pub sort_worst_response: &'static str,

    // ── Generic values ────────────────────────────────────────────────────
    pub value_inactive: &'static str,
    pub value_running: &'static str,
    /// v0.5.2: scan-group toggle state shown inside section headers.
    pub value_paused: &'static str,
    pub value_not_running: &'static str,
    pub value_na: &'static str,

    // ── Probe status badges ──────────────────────────────────────────────
    pub status_up: &'static str,
    pub status_degraded: &'static str,
    pub status_down: &'static str,

    // ── Route chips and counts (Traffic Watch) ───────────────────────────
    pub route_all: &'static str,
    pub route_proxy: &'static str,
    pub route_proxy_upstream: &'static str,
    pub route_local: &'static str,
    pub route_tun: &'static str,
    pub route_bypass: &'static str,
    pub route_direct: &'static str,
    pub counts_live: &'static str,
    /// v0.9.23: the details-dialog row naming the local engine that
    /// serves a PROXY connection ("which app is this proxy taken from?").
    pub proxy_source: &'static str,
    /// v0.9.23: the details-dialog row listing the apps whose traffic an
    /// engine's UPSTREAM PROXY socket carries ("which apps use it?").
    pub proxy_users: &'static str,
    /// v0.9.24: the details-dialog row with the FULL onward path of a
    /// connection — every relay, chain hop and tunnel exit the app's
    /// traffic takes ("by what route does this app reach the other
    /// side?").
    pub path: &'static str,
    /// v0.9.25: the process-group header word — "Throne Qt · 3
    /// connections" (the count is localized digits via `num`).
    pub connections: &'static str,
    /// v0.9.25: the connection-details dialog title suffix
    /// ("Chrome — Connection details").
    pub connection_details: &'static str,
    /// v0.9.25: the details-dialog Status row (socket state).
    pub connection_status: &'static str,
    /// v0.9.25: the localized ESTAB state word.
    pub status_connected: &'static str,
    /// v0.9.25: the details-dialog row naming the protocol the proxy
    /// endpoint speaks (SOCKS5 / HTTP / …).
    pub connection_type: &'static str,
    /// v0.9.25: the details-dialog row with the proxy endpoint address
    /// on a PROXY row (its destination IS the proxy).
    pub proxy_address: &'static str,
    /// v0.9.25: the details-dialog row naming the provider behind a
    /// proxied connection — "Connected through: ThroneCore".
    pub connected_through: &'static str,
    /// v0.9.25: the proxy-source words — "app" / "manual / system proxy"
    /// (unknown reuses `value_unknown`).
    pub proxy_from_app: &'static str,
    pub proxy_from_manual: &'static str,
    /// v0.9.57: the Traffic Watch provider summary's title — the local
    /// apps carrying other apps' traffic (VPN / proxy PROVIDERS).
    pub traffic_providers_title: &'static str,
    /// v0.9.57: the provider summary's word for the inbound clients
    /// reach it on ("inbound tun0 · 127.0.0.1:2080").
    pub provider_inbound: &'static str,
    /// v0.9.57: the provider detail's word naming the apps riding it
    /// ("carries: brave, firefox").
    pub provider_carries: &'static str,
    /// v0.9.57: the provider detail's word naming where its own upstream
    /// leaves ("exit: 5.6.7.8:443").
    pub provider_exit: &'static str,
    /// v0.9.57: the provider detail's placeholder when no app currently
    /// rides it ("no apps connected yet").
    pub provider_no_clients: &'static str,
    /// v0.9.57: the details line on a `fake_ip` row — the destination is
    /// one of the synthetic addresses the tunnel's DNS handed out.
    pub fake_ip_destination: &'static str,

    // ── Endpoint list mode chips ─────────────────────────────────────────
    pub mode_working: &'static str,
    pub mode_all: &'static str,

    // ── Settings option labels ────────────────────────────────────────────
    pub opt_dark: &'static str,
    pub opt_light: &'static str,
    /// v0.4.3: appearance mode that follows the desktop's light/dark scheme.
    pub opt_system: &'static str,
    pub opt_compact: &'static str,
    pub opt_normal: &'static str,
    pub opt_comfortable: &'static str,
    /// v0.9.51: the three window-control FAMILIES the Settings →
    /// Theme & surfaces picker offers (a field report: "in control style
    /// three modes — normal / classic / traffic light") — "normal" (the
    /// historical sakura ✿ look), "classic" (Windows-style caption
    /// buttons) and "traffic" (the macOS traffic-light family). The
    /// material repaints whichever family is active.
    pub opt_control_normal: &'static str,
    pub opt_control_classic: &'static str,
    pub opt_control_traffic: &'static str,
    pub opt_font_system: &'static str,
    pub opt_font_sans: &'static str,
    pub opt_font_serif: &'static str,
    pub opt_font_mono: &'static str,
    pub opt_font_custom: &'static str,
    pub opt_style_square: &'static str,
    pub opt_style_round: &'static str,
    pub opt_style_classic: &'static str,
    pub opt_style_flower: &'static str,
    pub opt_order_min_max_close: &'static str,
    pub opt_order_close_max_min: &'static str,
    pub opt_order_max_min_close: &'static str,
    pub opt_icon_flower: &'static str,
    pub opt_icon_geometric: &'static str,
    pub opt_icon_minimal: &'static str,
    pub opt_anim_full: &'static str,
    pub opt_anim_half: &'static str,
    pub opt_anim_minimum: &'static str,
    pub opt_anim_off: &'static str,
    pub opt_ip_auto: &'static str,
    pub opt_speed_proxy_off: &'static str,
    pub opt_speed_proxy_failed: &'static str,
    pub opt_speed_proxy_everything: &'static str,

    // ── Units ─────────────────────────────────────────────────────────────
    pub unit_px: &'static str,
    pub unit_s: &'static str,
    pub unit_ms: &'static str,
    pub unit_mb: &'static str,
    pub unit_mbps: &'static str,
    /// v0.9.17: data-volume units for the usage measurements.
    pub unit_b: &'static str,
    pub unit_kb: &'static str,
    pub unit_gb: &'static str,

    // ── About ─────────────────────────────────────────────────────────────
    pub distribution_portable: &'static str,

    // ── SSH server states, actions and dialogs ─────────────────────────────
    pub ssh_state_active: &'static str,
    pub ssh_state_inactive: &'static str,
    pub ssh_state_failed: &'static str,
    pub ssh_state_starting: &'static str,
    pub ssh_state_stopping: &'static str,
    pub ssh_state_not_installed: &'static str,
    pub ssh_state_no_manager: &'static str,
    pub ssh_boot_enabled: &'static str,
    pub ssh_boot_disabled: &'static str,
    pub ssh_boot_masked: &'static str,
    pub ssh_boot_static: &'static str,
    pub ssh_boot_indirect: &'static str,
    pub ssh_boot_generated: &'static str,
    pub ssh_boot_unknown: &'static str,
    pub ssh_boot_unavailable: &'static str,
    pub ssh_service_not_detected: &'static str,
    pub ssh_action_stop_server: &'static str,
    pub ssh_action_start_server: &'static str,
    pub ssh_action_disable_boot: &'static str,
    pub ssh_action_enable_boot: &'static str,
    pub ssh_action_unmask_boot: &'static str,
    pub ssh_confirm_start: &'static str,
    pub ssh_confirm_stop: &'static str,
    pub ssh_confirm_enable: &'static str,
    pub ssh_confirm_disable: &'static str,
    pub fingerprint_hidden: &'static str,
    pub fingerprint_unavailable: &'static str,
    pub qr_error: &'static str,
    pub line_label: &'static str,
    pub verdict_ok: &'static str,
    pub verdict_review: &'static str,

    // ── System-mirrors notes ──────────────────────────────────────────────
    pub mirrors_none_found: &'static str,
    pub mirrors_no_client: &'static str,

    // ── TUI terminal presentation (v0.9.13) ───────────────────────────────
    // The terminal frontend's own chrome: title-bar fragments, terse row
    // labels, per-screen footer hint rows, editor prompts and transient
    // notes. Shared page content (tiles, columns, statuses, routes,
    // settings rows) reuses the fields above so both frontends speak one
    // language; only terminal-specific wording lives here.

    // Title bar / update states.
    pub tui_every_sec: &'static str,
    pub tui_updated: &'static str,
    pub tui_not_updated_yet: &'static str,
    pub tui_paused: &'static str,
    pub tui_active: &'static str,
    pub tui_off: &'static str,
    // Terse dashboard/details row labels.
    pub tui_internet: &'static str,
    pub tui_network: &'static str,
    pub tui_ssid: &'static str,
    pub tui_vpn_tunnel: &'static str,
    pub tui_measuring: &'static str,
    pub tui_unknown: &'static str,
    // Panel headers and quality block.
    pub tui_quality: &'static str,
    pub tui_reach: &'static str,
    pub tui_mean: &'static str,
    pub tui_privacy_mode: &'static str,
    // The too-small notice (pattern: need {w}×{h}, have {cols}×{rows}).
    pub tui_too_small: &'static str,
    // Settings rows (terminal-only) and section tabs.
    pub tui_terminal_background: &'static str,
    pub tui_ascii_mode: &'static str,
    // v0.9.19: the Persian kitty font pack installer row (an action row).
    // v0.9.21: the row became an install/REMOVE toggle — the value names
    // the action the current state calls for.
    pub tui_opt_on: &'static str,
    pub tui_opt_off: &'static str,
    pub tui_opt_custom: &'static str,
    pub tui_opt_default: &'static str,
    pub tui_opt_trash: &'static str,
    pub tui_opt_keep: &'static str,
    pub tui_opt_gpg: &'static str,
    pub tui_opt_gpg_off: &'static str,
    pub category_scanning: &'static str,
    pub category_security: &'static str,
    pub tui_foot_settings: &'static str,
    pub tui_scan_folders: &'static str,
    pub tui_remote_sources: &'static str,
    pub tui_vpn_folders_hint: &'static str,
    pub tui_vpn_sources_hint: &'static str,
    pub tui_no_folders_hint: &'static str,
    pub tui_no_sources_hint: &'static str,
    // Bottom-line editor prompts.
    pub tui_prompt_dns_host: &'static str,
    pub tui_prompt_proxy_host: &'static str,
    pub tui_prompt_proxy_port: &'static str,
    pub tui_prompt_folder: &'static str,
    pub tui_prompt_source_name: &'static str,
    pub tui_prompt_source_url: &'static str,
    /// v0.9.83: the Sound customize sub-page's custom-file path prompt.
    pub tui_prompt_sound_file: &'static str,
    pub tui_prompt_edit: &'static str,
    /// v0.9.83: the Customize sound action row's shown value.
    pub tui_open_value: &'static str,
    // In-screen validation / action notes (single-{} patterns).
    pub tui_note_invalid_host: &'static str,
    pub tui_note_invalid_port: &'static str,
    pub tui_note_proxy_required: &'static str,
    pub tui_note_folder_added: &'static str,
    pub tui_note_folder_removed: &'static str,
    pub tui_note_folder_missing: &'static str,
    pub tui_note_folder_duplicate: &'static str,
    pub tui_note_folders_restored: &'static str,
    pub tui_note_source_added: &'static str,
    pub tui_note_source_removed: &'static str,
    pub tui_note_invalid_url: &'static str,
    pub tui_note_gpg_required: &'static str,
    pub tui_note_prefs_load_failed: &'static str,
    // Per-screen footer hint rows.
    pub tui_foot_dashboard: &'static str,
    pub tui_foot_details: &'static str,
    pub tui_foot_configs: &'static str,
    pub tui_foot_diag: &'static str,
    pub tui_foot_mirrors: &'static str,
    pub tui_foot_mirrors_testing: &'static str,
    pub tui_foot_speedtest: &'static str,
    pub tui_foot_ssh_actions: &'static str,
    pub tui_foot_ssh_history: &'static str,
    pub tui_foot_traffic: &'static str,
    /// v0.9.91: the preset (prefix) island's own chord row while it holds
    /// the keyboard.
    pub tui_foot_traffic_presets: &'static str,
    /// v0.9.91: the connection detail PAGE's chord row.
    pub tui_foot_traffic_detail: &'static str,
    /// v0.9.91: the add/edit-prefix editor's own hint row (the chain runs
    /// one field at a time).
    pub tui_prefix_editor_hint: &'static str,
    /// v0.9.91: the preset island's empty state — one short line.
    pub tui_prefix_none: &'static str,
    pub tui_foot_find: &'static str,
    pub tui_foot_glossary: &'static str,
    pub tui_foot_about: &'static str,
    // Screen titles the nav_* fields do not carry.
    pub tui_provider_details: &'static str,
    pub tui_system_mirrors: &'static str,
    pub tui_find_title: &'static str,
    pub d_reach_summary: &'static str,
    pub tui_configs_title: &'static str,
    pub tui_foot_configs_full: &'static str,
    /// v0.9.85: the Passwords sub-page's own contextual footer row.
    pub tui_foot_configs_passwords: &'static str,
    pub tui_more_files: &'static str,
    /// v0.9.86: the update popup's patch-list tail ("… and N more").
    pub tui_more_notes: &'static str,
    pub tui_status_converted_word: &'static str,
    pub tui_diag_missing_tool: &'static str,
    pub tui_builtin_engines: &'static str,
    pub tui_resolvers: &'static str,
    pub tui_log_file: &'static str,
    pub tui_suggested_value: &'static str,
    pub tui_terminal_fact: &'static str,
    pub tui_speed_title: &'static str,
    pub tui_testing_word: &'static str,
    pub tui_done_word: &'static str,
    pub tui_idle_word: &'static str,
    pub tui_starting: &'static str,
    pub tui_space_starts: &'static str,
    pub tui_transfers_ok: &'static str,
    pub tui_health_scroll: &'static str,
    pub tui_m_toggles: &'static str,
    pub tui_ssh_title: &'static str,
    pub tui_server_information: &'static str,
    pub tui_ssh_facts: &'static str,
    pub tui_public_authorized: &'static str,
    pub tui_port_header: &'static str,
    pub ssh_action_start_stop: &'static str,
    pub ssh_action_boot_toggle: &'static str,
    pub tui_traffic_title: &'static str,
    pub tui_traffic_paused_title: &'static str,
    pub tui_filter_all: &'static str,
    pub tui_select_row_hint: &'static str,
    pub tui_switch_gui: &'static str,
    pub tui_actions_header: &'static str,
    pub tui_platform: &'static str,
    pub tui_frontends_value: &'static str,
    pub tui_toolkit: &'static str,
    pub tui_renderer_local_note: &'static str,
    pub tui_quit_alias_note: &'static str,
    pub tui_desktop_entry: &'static str,
    pub tui_desktop_entry_detail: &'static str,
    pub tui_taskbar_icon: &'static str,
    pub tui_taskbar_icon_detail: &'static str,
    pub tui_entry_target: &'static str,
    pub tui_entry_target_detail: &'static str,
    pub tui_uninstall_note: &'static str,
    pub tui_uninstall_preserved: &'static str,
    pub tui_foot_install: &'static str,
    pub tui_foot_uninstall: &'static str,
    /// v0.9.93: the in-app SETUP page's footer — v0.9.95 re-cut it for the
    /// NOT-INSTALLED gate: the requirement columns, the shared choices and
    /// the Install / Live pair.
    pub tui_foot_setup: &'static str,
    /// v0.9.93: the dedicated INSTALL page's footer — the GUI install
    /// dialog's checkbox family as its own screen.
    pub tui_foot_install_page: &'static str,
    /// v0.9.93: the dedicated UNINSTALL page's footer — the GUI uninstall
    /// page's per-item checkboxes and the backup switch.
    pub tui_foot_uninstall_page: &'static str,
    /// v0.9.93: the SSH page's ADVANCED menu's footer (the moved security
    /// section — key backups, the audits, the safe baseline).
    pub tui_foot_ssh_advanced: &'static str,
    pub tui_foot_about_main: &'static str,
    /// v0.9.83: the Sound customize sub-page's footer (TUI-only page; the
    /// TUI is English-only so the FA value is unused filler).
    pub tui_foot_sound_customize: &'static str,
    /// v0.9.84: the Manage targets sub-page's footer (TUI-only page — the
    /// terminal face of the GUI Settings Monitoring tab's four manage
    /// islands).
    pub tui_foot_manage: &'static str,
    /// v0.9.84: the NetScope proxy-prefix sub-page's footer (TUI-only page
    /// — the terminal face of the GUI VPN tab's proxy island chips).
    pub tui_foot_proxy_prefixes: &'static str,
    /// v0.9.84: the manage/proxy prompt chains (TUI-only).
    pub tui_prompt_prefix_name: &'static str,
    pub tui_prompt_item_name: &'static str,
    pub tui_prompt_item_host: &'static str,
    pub tui_prompt_px_name: &'static str,
    pub tui_prompt_px_host: &'static str,
    pub tui_prompt_px_port: &'static str,
    pub tui_prompt_px_type: &'static str,
    pub tui_note_prefix_added: &'static str,
    pub tui_note_prefix_removed: &'static str,
    pub tui_note_prefix_renamed: &'static str,
    pub tui_note_prefix_exists: &'static str,
    pub tui_note_last_prefix: &'static str,
    pub tui_note_item_added: &'static str,
    pub tui_note_item_removed: &'static str,
    /// v0.9.84: an item edit saved.
    pub tui_note_item_updated: &'static str,
    pub tui_note_name_required: &'static str,
    pub tui_note_invalid_type: &'static str,
    pub tui_note_px_saved: &'static str,
    pub tui_note_px_removed: &'static str,
    pub tui_note_px_default: &'static str,
    /// v0.9.83: the About update-offer sub-tab's footer.
    pub tui_foot_update_offer: &'static str,
    pub tui_collecting_tools: &'static str,
    pub tui_tools_available_line: &'static str,
    /// v0.9.108: the diagnostics island's scroll position hint (windowed
    /// manifest) — from-row, to-row, total rows.
    pub tui_diag_scroll: &'static str,
    pub tui_note_desktop_unavailable: &'static str,
    pub tui_note_rechecked: &'static str,
    pub tui_group_missing: &'static str,
    pub tui_group_alt: &'static str,
    pub tui_group_available: &'static str,
    pub tui_status_partially_word: &'static str,
    pub d_rtt_summary: &'static str,
    pub tui_ok_ms: &'static str,
    // Configs page.
    pub tui_tools: &'static str,
    pub tui_outputs_word: &'static str,
    pub tui_files: &'static str,
    pub tui_no_links_hint: &'static str,
    pub tui_copied_links: &'static str,
    pub tui_stats_links: &'static str,
    pub tui_stats_files: &'static str,
    /// v0.9.89: the progress island's compact live counters (dirs, files,
    /// converted, failed).
    pub tui_progress_counts: &'static str,
    /// v0.9.93: the progress island's outcome pair under the bar/counts —
    /// «failed 0 ~ succeeded 14» (the bare `failed` word retired with the
    /// report: «اون متن faild رو هم پاک کنه به جاش زیر progress bar بیا
    /// بنویس faild 0 ~ succsed 14»).
    pub tui_progress_outcome: &'static str,
    pub tui_state_word: &'static str,
    pub tui_cycles: &'static str,
    // Diagnostics page.
    pub tui_application: &'static str,
    pub tui_environment: &'static str,
    pub tui_capabilities: &'static str,
    pub tui_frontends: &'static str,
    pub tui_config_folder: &'static str,
    pub tui_data_folder: &'static str,
    pub tui_suggested_size: &'static str,
    pub tui_unicode: &'static str,
    pub tui_ascii_fallback: &'static str,
    pub tui_terminal: &'static str,
    pub tui_unset: &'static str,
    pub tui_icmp_ok: &'static str,
    pub tui_icmp_needs_ping: &'static str,
    // Mirrors page.
    pub tui_testing: &'static str,
    pub tui_wait: &'static str,
    pub tui_testing_stop: &'static str,
    pub tui_testing_stopped: &'static str,
    pub tui_mirrors_none: &'static str,
    // Speed test page.
    pub tui_scope: &'static str,
    pub tui_completed: &'static str,
    pub tui_wait_word: &'static str,
    pub tui_no_result: &'static str,
    pub tui_test_live: &'static str,
    pub tui_unsupported: &'static str,
    pub tui_cooling: &'static str,
    pub tui_retry: &'static str,
    pub tui_untested: &'static str,
    // SSH page.
    pub tui_client: &'static str,
    pub tui_agent: &'static str,
    pub tui_active_sessions: &'static str,
    pub tui_device_history: &'static str,
    pub tui_custom_name: &'static str,
    pub tui_last_date: &'static str,
    pub tui_real_name: &'static str,
    pub tui_connect_ssh: &'static str,
    pub tui_default: &'static str,
    // Traffic page.
    pub tui_proto: &'static str,
    pub tui_selected_hint: &'static str,
    pub tui_note_refreshing: &'static str,
    pub tui_note_no_sources: &'static str,
    pub tui_note_refreshed: &'static str,
    pub tui_note_refreshed_partial: &'static str,
    // Transient controller notes (single-{} patterns).
    pub tui_note_nothing_removed: &'static str,
    pub tui_note_removed_items: &'static str,
    pub tui_note_enter_host: &'static str,
    pub tui_note_ssh_opened: &'static str,
    pub tui_note_ssh_failed: &'static str,
    pub tui_note_ssh_unavailable: &'static str,
    pub tui_note_baseline_opened: &'static str,
    pub tui_note_baseline_failed: &'static str,
    /// v0.9.93: the SSH Advanced menu's transient states — the audit's
    /// running word and the privileged audit's terminal-window note.
    pub tui_ssh_audit_running: &'static str,
    pub tui_note_privileged_audit_opened: &'static str,
    /// v0.9.93: the effective-settings island's resting hint — no audit
    /// has run yet.
    pub tui_ssh_audit_hint: &'static str,
    pub tui_note_ssh_action_failed: &'static str,
    pub tui_note_clipboard: &'static str,
    pub tui_note_save_failed: &'static str,
    pub tui_remote_note: &'static str,
    pub tui_remote_done: &'static str,
    pub tui_proxy: &'static str,
    pub tui_version: &'static str,
    pub tui_history: &'static str,
    pub tui_state_ready: &'static str,
    pub tui_state_scanning: &'static str,
    pub tui_state_fetching: &'static str,
    pub tui_global_mirrors_box: &'static str,
    pub tui_inside_mirrors_box: &'static str,
    pub tui_stats_header: &'static str,
    pub tui_results_title: &'static str,
    pub tui_endpoint_health_title: &'static str,
    pub tui_no_devices_hint: &'static str,
    pub tui_row_interval: &'static str,
    pub tui_row_degraded: &'static str,
    pub tui_row_ip_refresh: &'static str,
    pub tui_row_ip_family: &'static str,
    pub tui_row_proxy_tests: &'static str,
    pub tui_row_speedtest_proxy: &'static str,
    pub tui_row_remove: &'static str,
    pub tui_row_scan_global_providers: &'static str,
    pub tui_row_scan_global_sites: &'static str,
    pub tui_row_scan_inside_providers: &'static str,
    pub tui_row_scan_inside_sites: &'static str,
    pub tui_row_scan_global_mirrors: &'static str,
    pub tui_row_scan_inside_mirrors: &'static str,
    pub tui_row_key_backups: &'static str,
    pub tui_local: &'static str,
    // Requirements bootstrap.
    pub req_class_must: &'static str,
    pub req_class_better: &'static str,
    pub req_class_optional: &'static str,
    pub req_scope_shared: &'static str,
    pub req_scope_gui: &'static str,
    pub req_scope_tui: &'static str,
    pub req_scope_feature: &'static str,
    pub tui_run: &'static str,
    pub tui_run_gui: &'static str,
    pub tui_run_tui: &'static str,
    pub tui_run_blocked: &'static str,
    pub tui_default_note: &'static str,
    pub tui_install_hint: &'static str,
    pub tui_foot_requirements: &'static str,
    pub tui_note_gui_blocked: &'static str,
    pub tui_note_tui_blocked: &'static str,
    // v0.9.68: the Library errors recovery screen (the launcher's
    // library-fallback landing page — see services::libprobe).
    pub tui_liberrors_title: &'static str,
    pub tui_liberrors_intro: &'static str,
    pub tui_liberrors_missing: &'static str,
    pub tui_liberrors_option_setup: &'static str,
    pub tui_liberrors_option_run_tui: &'static str,
    pub tui_liberrors_note_setup: &'static str,
    pub tui_liberrors_note_run_tui: &'static str,
    pub tui_liberrors_saved: &'static str,
    pub tui_liberrors_actions: &'static str,
    pub tui_foot_liberrors: &'static str,
    // Dashboard value words and quality grades (the internal metric codes
    // stay English; these carry their display forms).
    pub tui_inactive: &'static str,
    pub tui_pending: &'static str,
    pub tui_warming: &'static str,
    pub tui_local_only: &'static str,
    pub tui_excellent: &'static str,
    pub tui_good: &'static str,
    pub tui_decent: &'static str,
    pub tui_usable: &'static str,
    pub tui_poor: &'static str,
    pub tui_awful: &'static str,
    // Dashboard column headers and remaining value rows.
    pub tui_connection: &'static str,
    pub tui_routing: &'static str,
    pub tui_global: &'static str,
    pub tui_inside: &'static str,
    pub tui_system_endpoint: &'static str,
    pub tui_endpoint: &'static str,
    pub tui_tunnel_if: &'static str,
    pub tui_no_route: &'static str,
    pub tui_invalid_proxy: &'static str,
    pub tui_none_detected: &'static str,
    pub tui_active_with: &'static str,
    pub tui_up_not_default: &'static str,
    pub tui_sampling: &'static str,
    pub tui_gateway_reply: &'static str,
    pub tui_gateway_no_reply: &'static str,
    pub tui_reachable: &'static str,
    pub tui_reachability: &'static str,
    pub tui_mean_ping: &'static str,
    pub tui_packet_loss: &'static str,
    pub tui_median: &'static str,
    // Compact navigation-map tokens (the CTRL footer row).
    pub tui_nav_find: &'static str,
    pub tui_nav_dashboard: &'static str,
    pub tui_nav_mirrors: &'static str,
    pub tui_nav_configs: &'static str,
    pub tui_nav_speedtest: &'static str,
    pub tui_nav_traffic: &'static str,
    pub tui_nav_ssh: &'static str,
    pub tui_nav_settings: &'static str,
    pub tui_nav_about: &'static str,
    // v0.9.88→v0.9.89: the tabs island — its own title (renamed from
    // `global shortcuts` to `tabs`) and the compact-width page
    // abbreviations («1 dashboard میشه 1 dash»).
    pub tui_nav_tabs: &'static str,
    /// v0.9.90: the per-page shortcut island's own title — «tab
    /// shortcuts» («به جای اسم صفحه بنویس tab shortcuts»).
    pub tui_tab_shortcuts: &'static str,
    pub tui_nav_dash: &'static str,
    pub tui_nav_mirr: &'static str,
    pub tui_nav_cfg: &'static str,
    pub tui_nav_speed: &'static str,
    pub tui_nav_traf: &'static str,
    pub tui_nav_set: &'static str,
    pub tui_nav_abt: &'static str,
}

impl Texts {
    // ── Persian digits ────────────────────────────────────────────────────

    /// Map ASCII digits to Persian digits (۰-۹) when the UI language is
    /// Persian; English returns the input unchanged. Everything user-visible
    /// that contains numbers flows through here so the whole interface uses
    /// Persian numerals.
    pub fn digits(&self, text: impl AsRef<str>) -> String {
        let text = text.as_ref();
        if self.lang == Language::En {
            return text.to_string();
        }
        const PERSIAN: [&str; 10] = ["۰", "۱", "۲", "۳", "۴", "۵", "۶", "۷", "۸", "۹"];
        let mut out = String::with_capacity(text.len());
        for ch in text.chars() {
            if ch.is_ascii_digit() {
                out.push_str(PERSIAN[(ch as u8 - b'0') as usize]);
            } else {
                out.push(ch);
            }
        }
        out
    }

    /// Localised rendering of any numeric value.
    pub fn num(&self, value: impl std::fmt::Display) -> String {
        self.digits(value.to_string())
    }

    /// Integer percentage with the locale's percent sign.
    pub fn percent(&self, value: f64) -> String {
        match self.lang {
            Language::En => format!("{value:.0}%"),
            Language::Fa => format!("{}٪", self.digits(format!("{value:.0}"))),
        }
    }

    /// Localised "N ms" latency.
    pub fn ms(&self, value: u64) -> String {
        match self.lang {
            Language::En => format!("{value} ms"),
            Language::Fa => format!("{} {}", self.num(value), self.unit_ms),
        }
    }

    /// v0.9.13: compact "N s" / "N ms" for the TUI settings rows (no space
    /// in English, the localized unit word in Persian).
    pub fn ms_short(&self, value: u64) -> String {
        match self.lang {
            Language::En => format!("{value}ms"),
            Language::Fa => format!("{} {}", self.num(value), self.unit_ms),
        }
    }

    /// v0.9.13: compact "N s" seconds value for the TUI interval rows.
    pub fn seconds_short(&self, value: u64) -> String {
        match self.lang {
            Language::En => format!("{value} s"),
            Language::Fa => format!("{} {}", self.num(value), self.unit_s),
        }
    }

    /// Localised "N.NN Mbps" rate.
    pub fn mbps(&self, value: f64) -> String {
        self.decimal(value, 2, self.unit_mbps, "Mbps")
    }

    /// Localised "N.N MB" volume.
    pub fn mb(&self, value: f64) -> String {
        self.decimal(value, 1, self.unit_mb, "MB")
    }

    /// v0.9.28: "N items" for the manage-island footnotes.
    pub fn items_count(&self, count: usize) -> String {
        match self.lang {
            Language::En => format!("{count} items"),
            Language::Fa => format!("{} آیتم", self.num(count)),
        }
    }

    /// v0.9.29: the confirmation line inside the connection details dialog
    /// after "Save IP to prefix" / "Save app to prefix".
    pub fn prefix_saved_note(&self, value: &str) -> String {
        match self.lang {
            Language::En => format!("Saved to prefixes: {value}"),
            Language::Fa => format!("در پیشوندها ذخیره شد: {value}"),
        }
    }

    /// v0.9.28: localised display name for a target-preset country id
    /// ("iran" → "Iran" / "ایران"); `None` for unknown ids.
    pub fn country_name(&self, id: &str) -> Option<&'static str> {
        crate::model::targets::country_label(id, self.lang)
    }

    /// v0.9.17: auto-scaled data volume for the usage measurements —
    /// plain bytes below one KiB, one decimal from KB upward.
    pub fn data_bytes(&self, bytes: u64) -> String {
        const KIB: f64 = 1024.0;
        let value = bytes as f64;
        if bytes < 1024 {
            return match self.lang {
                Language::En => format!("{bytes} B"),
                Language::Fa => format!("{} {}", self.num(bytes), self.unit_b),
            };
        }
        if value < KIB * KIB {
            return self.decimal(value / KIB, 1, self.unit_kb, "KB");
        }
        if value < KIB * KIB * KIB {
            return self.decimal(value / (KIB * KIB), 1, self.unit_mb, "MB");
        }
        self.decimal(value / (KIB * KIB * KIB), 2, self.unit_gb, "GB")
    }

    /// v0.9.17: the process-category badge word.
    pub fn category_label(
        &self,
        category: crate::services::procmeta::ProcessCategory,
    ) -> &'static str {
        use crate::services::procmeta::ProcessCategory;
        match (self.lang, category) {
            (Language::En, ProcessCategory::App) => self.cat_app,
            (Language::En, ProcessCategory::System) => self.cat_system,
            (Language::En, ProcessCategory::Systemd) => self.cat_systemd,
            (Language::En, ProcessCategory::Kernel) => self.cat_kernel,
            (Language::En, ProcessCategory::Plain) => self.cat_plain,
            (_, ProcessCategory::App) => self.cat_app,
            (_, ProcessCategory::System) => self.cat_system,
            (_, ProcessCategory::Systemd) => self.cat_systemd,
            (_, ProcessCategory::Kernel) => self.cat_kernel,
            (_, ProcessCategory::Plain) => self.cat_plain,
        }
    }

    fn decimal(&self, value: f64, places: usize, fa_unit: &str, en_unit: &str) -> String {
        let text = match places {
            1 => format!("{value:.1}"),
            _ => format!("{value:.2}"),
        };
        match self.lang {
            Language::En => format!("{text} {en_unit}"),
            Language::Fa => format!("{} {}", self.digits(text.replace('.', "٫")), fa_unit),
        }
    }

    // ── Theme names ───────────────────────────────────────────────────────

    /// Localised theme display name (catalog names are English proper nouns).
    pub fn theme_name<'a>(&self, english_name: &'a str) -> &'a str {
        if self.lang == Language::En {
            return english_name;
        }
        match english_name {
            "Hanakage" => "سایهٔ گل",
            "Joyful Sea" => "دریای شاد",
            "Emerald Green" => "سبز زمرد",
            "Sunset Yellow" => "زرد غروب",
            "Clean White" => "سفید خالص",
            "Aqualume" => "درخشش آب",
            "Violet Purple" => "بنفش یاسی",
            "Coffee Brown" => "قهوه‌ای لاته",
            "Kōhaku" => "کهربا",
            "Matcha Garden" => "باغ ماتچا",
            "Midnight Tide" => "جزر و مد نیمه‌شب",
            "Momiji Ember" => "اخگر افرا",
            "Neon Shibuya" => "نئون شیبویا",
            "Wisteria Dream" => "رؤیای ویستریا",
            "Indigo Washi" => "کاغذ نیلی",
            "Jade Dynasty" => "سلطنت یشم",
            "Frostbite" => "سرمازدگی",
            "Cyberneon" => "سایبرنئون",
            // v0.9.44: the renamed theme (was "Anta Baka" / «آنتا باکا») —
            // same palette, new name.
            "Solar Fury" => "خشم خورشید",
            "Soulless Moon" => "ماه بی‌روح",
            "Calm Whisper" => "نجوای آرام",
            "Retro Bit" => "بیت رترو",
            "Wedding Rose" => "رز عروسی",
            "Galactic Silence" => "سکوت کهکشانی",
            _ => english_name,
        }
    }

    // ── Probe status badges ───────────────────────────────────────────────

    pub fn status_label(&self, status: crate::model::ProbeStatus) -> &'static str {
        use crate::model::ProbeStatus;
        match (self.lang, status) {
            (Language::En, ProbeStatus::Up) => "UP",
            (Language::En, ProbeStatus::Degraded) => "DEGRADED",
            (Language::En, ProbeStatus::Down) => "DOWN",
            (Language::En, ProbeStatus::Unknown) => "UNKNOWN",
            (Language::Fa, ProbeStatus::Up) => self.status_up,
            (Language::Fa, ProbeStatus::Degraded) => self.status_degraded,
            (Language::Fa, ProbeStatus::Down) => self.status_down,
            (Language::Fa, ProbeStatus::Unknown) => self.value_unknown,
        }
    }

    // ── Route classification (Traffic Watch) ───────────────────────────────

    pub fn route_label<'a>(&self, label: &'a str) -> &'a str {
        if self.lang == Language::En {
            return label;
        }
        match label {
            "ALL" => self.route_all,
            "PROXY" => self.route_proxy,
            "UPSTREAM PROXY" => self.route_proxy_upstream,
            "LOCAL" => self.route_local,
            "TUN" => self.route_tun,
            "BYPASS" => self.route_bypass,
            "DIRECT" => self.route_direct,
            "UNKNOWN" => self.value_unknown,
            _ => label,
        }
    }

    pub fn route_explanation(&self, class: crate::model::RouteClass) -> &'static str {
        use crate::model::RouteClass;
        match (self.lang, class) {
            (Language::En, RouteClass::Proxy) => "Connection into a local or configured proxy.",
            (Language::En, RouteClass::ProxyUpstream) => "The proxy engine's own outbound socket.",
            (Language::En, RouteClass::Local) => "Local loopback connection.",
            (Language::En, RouteClass::Tun) => "Kernel route uses a tunnel interface.",
            (Language::En, RouteClass::Bypass) => {
                "Tunnel is active; this socket uses another interface."
            }
            (Language::En, RouteClass::Direct) => "Socket uses the normal network route.",
            (Language::En, RouteClass::Unknown) => {
                "Route could not be determined from current tables."
            }
            (Language::Fa, RouteClass::Proxy) => "اتصال به یک پراکسی محلی یا تنظیم‌شده.",
            (Language::Fa, RouteClass::ProxyUpstream) => "سوکت خروجیِ خود موتور پراکسی.",
            (Language::Fa, RouteClass::Local) => "اتصال حلقه‌ای محلی.",
            (Language::Fa, RouteClass::Tun) => "مسیر هسته از اینترفیس تونل می‌رود.",
            (Language::Fa, RouteClass::Bypass) => {
                "تونل فعال است؛ این سوکت از اینترفیس دیگری می‌رود."
            }
            (Language::Fa, RouteClass::Direct) => "سوکت از مسیر عادی شبکه می‌رود.",
            (Language::Fa, RouteClass::Unknown) => "مسیر از جدول‌های فعلی قابل تعیین نشد.",
        }
    }

    /// v0.9.91 round two: the pairs the counts line joins — (the route
    /// word, its localized count) for ALL/PROXY/TUN/BYPASS/DIRECT, in
    /// order. The TUI's filter line styles each pair on its own (the
    /// active one braced and highlighted — «{ALL · 50} ~ PROXY · 17 …»),
    /// so the wording stays the catalogue's single source while the
    /// terminal paints the selection.
    pub fn traffic_counts_pairs(
        &self,
        total: usize,
        proxy: usize,
        tun: usize,
        bypass: usize,
        direct: usize,
    ) -> Vec<(&'static str, String)> {
        vec![
            (self.tui_filter_all, self.num(total)),
            (self.route_proxy, self.num(proxy)),
            (self.route_tun, self.num(tun)),
            (self.route_bypass, self.num(bypass)),
            (self.route_direct, self.num(direct)),
        ]
    }

    /// Traffic Watch title line, v0.9.91 — the report's own format:
    /// `ALL · 364 ~ PROXY · 0 ~ TUN · 0 ~ BYPASS · 0 ~ {DIRECT · 365} ~
    /// paused`. The ACTIVE route filter wears braces (the nav map's own
    /// active-page convention), the class pairs join with the shared
    /// ` ~ ` separator, and the pause word rides the end while the watch
    /// is parked.
    pub fn traffic_counts(
        &self,
        active: usize,
        total: usize,
        proxy: usize,
        tun: usize,
        bypass: usize,
        direct: usize,
        paused: bool,
    ) -> String {
        let pairs = self.traffic_counts_pairs(total, proxy, tun, bypass, direct);
        let parts: Vec<String> = pairs
            .iter()
            .enumerate()
            .map(|(index, (word, count))| {
                let pair = format!("{word} · {count}");
                if index == active {
                    format!("{{{pair}}}")
                } else {
                    pair
                }
            })
            .collect();
        let mut line = parts.join(" ~ ");
        if paused {
            // The report's own sample writes the pause word lowercase
            // (`… ~ paused`); the Persian word has no case.
            line = format!("{} ~ {}", line, self.tui_paused.to_lowercase());
        }
        line
    }

    /// Localised "N.N Mbps" live-progress rate (one decimal).
    pub fn mbps_live(&self, value: f64) -> String {
        self.decimal(value, 1, self.unit_mbps, "Mbps")
    }

    /// v0.9.57: the provider summary's HEAD — the app, what it is, and
    /// the inbound clients reach it on (`throne · TUN · tun0 ·
    /// 127.0.0.1:2080`). Technical tokens (interface names, endpoints,
    /// SOCKS5 / HTTP / TUN protocols) stay exactly as the classifier
    /// reports them; only the kind word localises.
    pub fn traffic_provider_head(&self, provider: &crate::model::TrafficProvider) -> String {
        let kind = match provider.kind.as_str() {
            "TUN" => self.route_tun.to_string(),
            "UNKNOWN" => self.value_unknown.to_string(),
            other => other.to_string(),
        };
        let mut parts: Vec<String> = vec![provider.process.clone(), kind];
        if !provider.inbound.is_empty() {
            parts.push(format!("{} {}", self.provider_inbound, provider.inbound));
        }
        let joined = parts.join(" · ");
        match self.lang {
            Language::En => joined,
            Language::Fa => self.digits(joined),
        }
    }

    /// v0.9.57: the provider summary's DETAIL — the apps riding it and
    /// where its own upstream leaves (`carries: brave, firefox · exit:
    /// 5.6.7.8:443`). An idle provider names no apps yet; a provider with
    /// no observed upstream drops the exit half rather than guessing.
    pub fn traffic_provider_detail(&self, provider: &crate::model::TrafficProvider) -> String {
        let riders = if provider.clients.is_empty() {
            self.provider_no_clients.to_string()
        } else {
            provider.clients.join(", ")
        };
        let carries = format!("{} {}", self.provider_carries, riders);
        let joined = match provider.exits.first() {
            Some(exit) => format!("{} · {} {}", carries, self.provider_exit, exit),
            None => carries,
        };
        match self.lang {
            Language::En => joined,
            Language::Fa => self.digits(joined),
        }
    }

    /// Localise a composed route detail such as "PROXY (127.0.0.1:8080)" or
    /// "LOCAL (loopback)": the leading class word is translated, the
    /// parenthetical technical detail (addresses, interface names) stays
    /// exactly as the kernel reports it.
    pub fn route_detail(&self, detail: &str) -> String {
        if self.lang == Language::En {
            return detail.to_string();
        }
        if let Some((label, rest)) = detail.split_once(" (") {
            let rest = rest.strip_suffix(')').unwrap_or(rest);
            return format!("{} ({})", self.route_label(label), rest);
        }
        self.route_label(detail).to_string()
    }

    /// v0.9.25: the localized socket state for the connection rows and
    /// the details dialog — ESTAB reads "Connected"; exotic ss states
    /// keep their raw word rather than a wrong translation.
    pub fn connection_state(&self, state: &str) -> String {
        match state {
            "ESTAB" => self.status_connected.to_string(),
            other => other.to_string(),
        }
    }

    // ── SSH server states and actions ─────────────────────────────────────

    /// Localise the SSH service state reported by the platform probe.
    pub fn ssh_state<'a>(&self, state: &'a str) -> &'a str {
        if self.lang == Language::En {
            return state;
        }
        match state {
            "ACTIVE" => self.ssh_state_active,
            "INACTIVE" => self.ssh_state_inactive,
            "FAILED" => self.ssh_state_failed,
            "STARTING" => self.ssh_state_starting,
            "STOPPING" => self.ssh_state_stopping,
            "NOT INSTALLED" => self.ssh_state_not_installed,
            "INSTALLED (NO SERVICE MANAGER)" => self.ssh_state_no_manager,
            _ => state,
        }
    }

    /// Localise the SSH boot-enablement state.
    pub fn ssh_boot_state<'a>(&self, state: &'a str) -> &'a str {
        if self.lang == Language::En {
            return state;
        }
        match state {
            "ENABLED" => self.ssh_boot_enabled,
            "DISABLED" => self.ssh_boot_disabled,
            "MASKED" => self.ssh_boot_masked,
            "STATIC" => self.ssh_boot_static,
            "INDIRECT" => self.ssh_boot_indirect,
            "GENERATED" => self.ssh_boot_generated,
            "UNKNOWN" => self.ssh_boot_unknown,
            "UNAVAILABLE" => self.ssh_boot_unavailable,
            _ => state,
        }
    }

    /// Confirmation copy for one pending SSH service action.
    pub fn ssh_confirm_description(&self, action: &str) -> &'static str {
        match (self.lang, action) {
            (Language::En, "start") => {
                "Start the SSH server? Remote users may be able to log in to this computer."
            }
            (Language::En, "stop") => {
                "Stop the SSH server? Existing incoming SSH sessions may be disconnected."
            }
            (Language::En, "enable") | (Language::En, "unmask-enable") => {
                "Enable the SSH server at boot? It will start automatically."
            }
            (Language::En, _) => "Disable automatic SSH server startup at boot?",
            (Language::Fa, "start") => self.ssh_confirm_start,
            (Language::Fa, "stop") => self.ssh_confirm_stop,
            (Language::Fa, "enable") | (Language::Fa, "unmask-enable") => self.ssh_confirm_enable,
            (Language::Fa, _) => self.ssh_confirm_disable,
        }
    }

    /// "line N" fragment for authorized_keys rows.
    pub fn line(&self, number: usize) -> String {
        match self.lang {
            Language::En => format!("line {number}"),
            Language::Fa => format!("{} {}", self.line_label, self.num(number)),
        }
    }

    /// Localised "updated HH:MM:SS" SSH scan stamp.
    pub fn ssh_scan_status(&self, raw: &str) -> String {
        let Some(time) = raw.strip_prefix("updated ") else {
            return self.digits(raw);
        };
        match self.lang {
            Language::En => format!("updated {}", self.digits(time)),
            Language::Fa => format!("به‌روز {}", self.digits(time)),
        }
    }

    // ── Diagnostics tool purposes ────────────────────────────────────────

    /// Localised one-line purpose for a diagnostics tool.
    pub fn tool_purpose(&self, name: &str) -> &'static str {
        if self.lang == Language::En {
            return english_tool_purpose(name);
        }
        match name {
            "ping" => "بررسی اتصال ICMP",
            "curl" => "جایگزینِ یافتن IP عمومی با اتصال به اینترفیس",
            "wget" => "بررسی‌های جایگزین HTTPS",
            "ip" => "مسیرها و آدرس اینترفیس‌ها",
            "timeout" => "محدودیت زمانی پروب‌ها",
            "ss" => "فهرست سوکت‌های ترافیک",
            "iwgetid" => "نام شبکهٔ وای‌فای",
            "iw" => "جزئیات اینترفیس بی‌سیم",
            "nmcli" => "یکپارچگی با NetworkManager",
            "getent" => "جایگزین جستجوی DNS",
            "ssh" => "اتصال‌های SSH خروجی",
            "sshd" => "کنترل‌های سرور SSH محلی",
            "ssh-keygen" => "مدیریت کلیدهای SSH",
            "ssh-copy-id" => "نصب کلید عمومی روی دستگاه‌های راه دور",
            "qrencode" => "نمایش اختیاری QR برای اتصال SSH",
            "gpg" => "بکاپ رمزشدهٔ اختیاری کلیدهای SSH",
            "wl-copy" => "کلیپ‌بورد ویلند",
            "xclip" => "کلیپ‌بورد X11",
            "xsel" => "کلیپ‌بورد X11 (جایگزین)",
            "systemctl" => "مدیریت سرویس SSH",
            "sudo" => "اقدامات ممتاز سرویس SSH",
            "flatpak" => "کشف ریموت‌های Flatpak",
            "pgrep" => "تشخیص پروسه",
            "pkill" => "پاک‌سازی‌های کمکی",
            _ => english_tool_purpose(name),
        }
    }

    // ── v0.9.61: the diagnostics hover card ───────────────────────────────

    /// The tool's importance word, straight from its requirement group
    /// (Must → high, Better → medium, Optional → low).
    pub fn tool_importance(&self, group: ToolGroup) -> &'static str {
        if self.lang == Language::En {
            match group {
                ToolGroup::Must => "High",
                ToolGroup::Better => "Medium",
                ToolGroup::Optional => "Low",
            }
        } else {
            match group {
                ToolGroup::Must => "زیاد",
                ToolGroup::Better => "متوسط",
                ToolGroup::Optional => "کم",
            }
        }
    }

    /// v0.9.61: the hover card a diagnostics row carries — which part of
    /// the app needs the tool, what it does, and how important it is. The
    /// four-line shape is the field report's own:
    /// «ابزار ping / کاربرد: پینگ کردن یک وب‌سایت / اهمیت: زیاد /
    /// این ابزار برای سنجش بالا بودن یک وب‌سایت است» — the last line names
    /// the needing app part and what it does with the tool.
    pub fn tool_hover(&self, tool: &ToolStatus) -> String {
        let purpose = self.tool_purpose(tool.name);
        let importance = self.tool_importance(tool.group);
        let note = self.tool_note(tool.name);
        if self.lang == Language::En {
            let mut card = format!(
                "Tool {}\nUse: {}\nImportance: {}",
                tool.name, purpose, importance
            );
            if !note.is_empty() {
                card.push('\n');
                card.push_str(note);
            }
            card
        } else {
            let mut card = format!(
                "ابزار {}\nکاربرد: {}\nاهمیت: {}",
                tool.name, purpose, importance
            );
            if !note.is_empty() {
                card.push('\n');
                card.push_str(note);
            }
            card
        }
    }

    /// The one-line "which app part needs it and what it does" story of a
    /// tool. Persian first, English mirrors it; an unknown tool gets the
    /// generic purpose line only.
    fn tool_note(&self, name: &str) -> &'static str {
        if self.lang == Language::En {
            return english_tool_note(name);
        }
        match name {
            "ping" => "داشبورد و مدیریت هدف‌ها با این ابزار بالا بودن هر سایت و سرور را می‌سنجد.",
            "curl" => "داشبورد با این ابزار IP عمومی را از طریق اینترفیس پیدا می‌کند.",
            "wget" => "داشبورد برای پروب‌های جایگزین HTTPS به آن نیاز دارد.",
            "ip" => "داشبورد و Traffic Watch با آن مسیر و آدرس اینترفیس‌ها را می‌خوانند.",
            "timeout" => "اسکن‌های داشبورد و تست‌های سرعت با آن برای پروب‌ها سقف زمانی می‌گیرند.",
            "ss" => "Traffic Watch فهرست سوکت‌های هر پروسه را با آن می‌خواند.",
            "iwgetid" => "داشبورد نام شبکهٔ وای‌فای را با آن می‌خواند.",
            "iw" => "داشبورد جزئیات اینترفیس بی‌سیم را با آن می‌خواند.",
            "nmcli" => "داشبورد وضعیت اتصال را از NetworkManager با آن می‌پرسد.",
            "getent" => "داشبورد برای جستجوی جایگزین DNS به آن نیاز دارد.",
            "ssh" => "صفحهٔ SSH اتصال‌های خروجی را با آن برقرار می‌کند.",
            "sshd" => "صفحهٔ SSH سرور محلی را با آن روشن و خاموش می‌کند.",
            "ssh-keygen" => "صفحهٔ SSH کلیدهای جدید را با آن می‌سازد.",
            "ssh-copy-id" => "صفحهٔ SSH کلید عمومی را با آن روی دستگاه‌های راه دور نصب می‌کند.",
            "qrencode" => "صفحهٔ SSH کد QR اتصال را با آن می‌سازد.",
            "gpg" => "صفحهٔ SSH بکاپ رمزشدهٔ کلیدها را با آن می‌گیرد.",
            "wl-copy" => "کپی کردن متن‌ها در کلیپ‌بورد ویلند با آن انجام می‌شود.",
            "xclip" => "کپی کردن متن‌ها در کلیپ‌بورد X11 با آن انجام می‌شود.",
            "xsel" => "جایگزین xclip برای کلیپ‌بورد X11.",
            "systemctl" => "صفحهٔ SSH سرویس SSH را با آن مدیریت می‌کند.",
            "sudo" => "صفحهٔ SSH اقدامات ممتاز سرور را با آن اجرا می‌کند.",
            "flatpak" => "صفحهٔ Configs ریموت‌های Flatpak را با آن می‌کشفد.",
            "pgrep" => "Traffic Watch و پاک‌سازها پروسه‌ها را با آن پیدا می‌کنند.",
            "pkill" => "پاک‌سازها پروسه‌های باقی‌مانده را با آن می‌بندند.",
            _ => "",
        }
    }

    // ── System-mirrors notes ─────────────────────────────────────────────

    /// Localise the note produced by the current-mirrors scan service.
    pub fn map_mirror_note(&self, note: &str) -> String {
        if self.lang == Language::En || note.is_empty() {
            return note.to_string();
        }
        if note.starts_with("Scan complete: ") {
            // "Scan complete: 12 endpoint(s) checked, 9 reachable."
            let numbers: Vec<&str> = note
                .split(|c: char| !c.is_ascii_digit())
                .filter(|part| !part.is_empty())
                .collect();
            let total = numbers
                .first()
                .and_then(|raw| raw.parse::<u64>().ok())
                .unwrap_or(0);
            let up = numbers
                .get(1)
                .and_then(|raw| raw.parse::<u64>().ok())
                .unwrap_or(0);
            return format!(
                "اسکن کامل شد: {} نقطه بررسی شد، {} در دسترس.",
                self.num(total),
                self.num(up)
            );
        }
        match note {
            "The HTTP client could not be created for mirror probes." => self.mirrors_no_client,
            _ => note,
        }
        .to_string()
    }

    // ── Composed strings ──────────────────────────────────────────────────

    /// "x / y responding" island count.
    pub fn responding_count(&self, up: usize, total: usize) -> String {
        self.digits(format!("{up} / {total} {}", self.responding))
    }

    /// "N targets" section status.
    pub fn targets_count(&self, count: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!("{} مورد", self.num(count)),
            Lang::En => format!("{count} targets"),
        }
    }

    /// Human "40 sec ago / 2 min ago" fragment for the paused indicator.
    pub fn ago(&self, seconds: i64) -> String {
        if seconds < 60 {
            return match self.language_hint() {
                Lang::Fa => format!("{} ثانیه پیش", self.num(seconds)),
                Lang::En => format!("{seconds} sec ago"),
            };
        }
        if seconds < 3600 {
            return match self.language_hint() {
                Lang::Fa => format!("{} دقیقه پیش", self.num(seconds / 60)),
                Lang::En => format!("{} min ago", seconds / 60),
            };
        }
        match self.language_hint() {
            Lang::Fa => format!(
                "{} ساعت و {} دقیقه پیش",
                self.num(seconds / 3600),
                self.num((seconds % 3600) / 60)
            ),
            Lang::En => format!("{} h {} min ago", seconds / 3600, (seconds % 3600) / 60),
        }
    }

    /// Full paused indicator line.
    pub fn paused_note(&self, ago: &str, clock: &str) -> String {
        format!("{} {ago} ({})", self.paused_prefix, self.digits(clock))
    }

    /// Details-dialog reachability line.
    pub fn cycles(&self, responding: usize, sampled: usize, window: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "{} از {} چرخه (پنجره {})",
                self.num(responding),
                self.num(sampled),
                self.num(window)
            ),
            Lang::En => format!("{responding}/{sampled} cycles (window {window}, warm-up 1)"),
        }
    }

    pub fn samples(&self, count: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!("{} نمونه", self.num(count)),
            Lang::En => format!("{count} samples"),
        }
    }

    pub fn last_tested_at(&self, time: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!("آخرین تست {}", self.digits(time)),
            Lang::En => format!("Last tested at {time}"),
        }
    }

    /// Combined footnote under the Current-mirrors list.
    pub fn last_tested_note(&self, time: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "آخرین تست {} · {}",
                self.digits(time),
                self.connection_check_note
            ),
            Lang::En => format!("Last tested at {time} · {}", self.connection_check_note),
        }
    }

    pub fn completed_at(&self, time: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!("تمام‌شده {}", self.digits(time)),
            Lang::En => format!("Completed {time}"),
        }
    }

    pub fn updated_at(&self, time: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!("به‌روز شده {}", self.digits(time)),
            Lang::En => format!("Updated {time}"),
        }
    }

    /// Details-dialog history footnote.
    pub fn history_note(&self, mean: &str, loss: &str, samples: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "میانگین پاسخ {mean} · اتلاف {loss} در {} چرخهٔ آخر.",
                self.num(samples)
            ),
            Lang::En => {
                format!("Mean response time {mean} · loss {loss} over the last {samples} cycles.")
            }
        }
    }

    pub fn sessions_summary(&self, incoming: usize, outgoing: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "ورودی {} · خروجی {}",
                self.num(incoming),
                self.num(outgoing)
            ),
            Lang::En => format!("Incoming {incoming} · Outgoing {outgoing}"),
        }
    }

    pub fn tools_summary(&self, installed: usize, total: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!("{} از {}", self.num(installed), self.num(total)),
            Lang::En => format!("{installed} / {total}"),
        }
    }

    /// v0.4.3: "N item(s) removed" confirmation after an uninstaller run.
    /// v0.9.80: a run that BACKED UP the app files appends the backup
    /// note (below) instead of counting them as plain removals.
    pub fn uninstalled_count(&self, removed: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!("{} مورد پاک شد", self.num(removed)),
            Lang::En => format!(
                "{removed} item{} removed",
                if removed == 1 { "" } else { "s" }
            ),
        }
    }

    /// v0.9.80: "N file(s) moved to Desktop" — the backup run's own
    /// result note (the report's «اپی که نصب شده رو کات میکنه میزاره توی
    /// /Desktop به جای حذف کردن فایلش»).
    pub fn uninstall_backup_note(&self, moved: usize) -> String {
        match self.language_hint() {
            Lang::Fa => format!("{} فایل به دسکتاپ منتقل شد", self.num(moved)),
            Lang::En => format!(
                "{moved} file{} moved to Desktop",
                if moved == 1 { "" } else { "s" }
            ),
        }
    }

    /// v0.4.3: localised checkbox label for one uninstaller cleanup item.
    pub fn cleanup_item_label(&self, id: &str) -> &'static str {
        match id {
            "settings" => self.uninstall_item_settings,
            "data" => self.uninstall_item_data,
            "cache" => self.uninstall_item_cache,
            "suite" => self.uninstall_item_suite,
            "launcher" => self.uninstall_item_launcher,
            "icon" => self.uninstall_item_icon,
            "binary" => self.uninstall_item_binary,
            "desktop-shortcut" => self.uninstall_item_desktop_shortcut,
            "home-copy" => self.uninstall_item_home_copy,
            "path-command" => self.uninstall_item_path_command,
            _ => self.uninstall_item_settings,
        }
    }

    /// v0.5.3→v0.9.71: "Installed to {path}" note after a successful run;
    /// v0.9.71 appends the tidy-up line when the RUNNING copy went to
    /// the freedesktop trash.
    pub fn install_done_note(&self, path: &str, trashed: bool) -> String {
        match self.language_hint() {
            Lang::Fa => {
                let mut note = format!("در {} نصب شد", path);
                if trashed {
                    note.push_str(" · نسخهٔ در حال اجرا به سطل زباله رفت");
                }
                note
            }
            Lang::En => {
                let mut note = format!("Installed to {path}");
                if trashed {
                    note.push_str(" · the running copy went to the trash");
                }
                note
            }
        }
    }

    /// v0.9.72: the live fetch island's one-line summary — "endpoints:
    /// checked ۳ of ۱۰ · ok ۲ · failed ۱" (localised digits).
    pub fn configs_fetch_progress(
        &self,
        done: usize,
        total: usize,
        ok: usize,
        failed: usize,
    ) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "{}: {} {} از {} · {}: {} · {}: {}",
                self.configs_progress_endpoints,
                self.configs_progress_done,
                self.num(done),
                self.num(total),
                self.configs_progress_ok,
                self.num(ok),
                self.configs_progress_failed,
                self.num(failed),
            ),
            Lang::En => format!(
                "{}: {} {done} of {total} · {}: {ok} · {}: {failed}",
                self.configs_progress_endpoints,
                self.configs_progress_done,
                self.configs_progress_ok,
                self.configs_progress_failed,
            ),
        }
    }

    /// v0.9.72: the live passphrase-trial line while a locked NPVS file is
    /// being worked — "passphrases: ۴ از ۲۰ · file.npvs".
    pub fn configs_passphrase_progress(&self, attempts: usize, total: usize, file: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "{}: {} از {} · {}",
                self.configs_passwords,
                self.num(attempts),
                self.num(total),
                file
            ),
            Lang::En => format!("{}: {attempts} of {total} · {file}", self.configs_passwords),
        }
    }

    /// v0.9.71: the scheduled-check dropdown's rung labels — 0 = never
    /// ("هیچ‌وقت"), 1 = every day, N = "هر N روز" with localised digits.
    pub fn update_interval_option(&self, days: u64) -> String {
        match self.language_hint() {
            Lang::Fa => match days {
                0 => self.update_interval_never.to_string(),
                1 => self.update_interval_every_day.to_string(),
                _ => self
                    .update_interval_every_days
                    .replace("{days}", &self.num(days)),
            },
            Lang::En => match days {
                0 => self.update_interval_never.to_string(),
                1 => self.update_interval_every_day.to_string(),
                _ => self
                    .update_interval_every_days
                    .replace("{days}", &days.to_string()),
            },
        }
    }

    /// v0.9.63: the self-update popup's one question — the OLDER installed
    /// version against this running build's version, digits localised.
    pub fn update_prompt(&self, old: &str, new: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "نسخهٔ {} روی این سیستم نصب است؛ اجرای فعلی نسخهٔ {} است. نسخهٔ نصب‌شده به‌روزرسانی شود؟",
                self.digits(old),
                self.digits(new)
            ),
            Lang::En => format!(
                "Version {old} is installed on this computer; this run is version {new}. Update the installed copy?"
            ),
        }
    }

    /// v0.9.64: the popup's mini change summary — what THIS build carries
    /// over the installed older one (a field report: "the update popup
    /// should also simply list what the new version adds — a tiny summary:
    /// performance, animations, bug fixes"). The notes describe the
    /// RUNNING build (the running AppImage is the new version offering
    /// itself), so every release re-cuts this one method beside its
    /// CHANGELOG entry.
    ///
    /// v0.9.74: this hand-cut list is now the FALLBACK only — the popup's
    /// primary list is [`Self::update_notes_between`], cut live from the
    /// changelog bundled into the binary ("الان سه نسخه اس این اپدیت
    /// نمیشه" — the static list had gone three releases without a
    /// re-cut). Kept so a dev tree without parseable changelog sections
    /// still shows an honest summary.
    pub fn update_notes(&self) -> Vec<String> {
        match self.language_hint() {
            Lang::Fa => [
                "قابلیت جدید: «بکاپ این نسخه» در صفحهٔ حذف — فایل اپ به‌جای حذف به دسکتاپ منتقل می‌شود",
                "دراپ‌داون انتخاب صدا از تم سیستم به صفحهٔ کاستومایز صدا برگشت",
                "تغییر متریال دیگر استایل دکمه‌ها و تنظیمات دیگر را عوض نمی‌کند",
                "علف‌های ocean بیشتر شدند و جزیره‌های شخصی‌سازی هم‌اندازه شدند",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
            Lang::En => [
                "New: \"Backup this version\" — the uninstall cut moves the app file to the Desktop",
                "The system sound-theme dropdown is back on the customize page",
                "Changing the material no longer restyles buttons or other settings",
                "More ocean seaweeds, and the personalization islands are perfectly equal",
            ]
            .into_iter()
            .map(str::to_string)
            .collect(),
        }
    }

    /// v0.9.74: the LOCAL update offer's patch list — the REAL notes of
    /// every version strictly between the installed `old` one and this
    /// running `new` build, cut from the changelog bundled INTO the
    /// binary at build time. Every release ships its own changelog, so
    /// the list updates itself with the app (the field report: "بهتره هر
    /// بار که اپدیت میکنی اپ رو اون پیام اپدیت که مینویسه change log رو
    /// بنویسی"). Digits localise for Persian; an empty cut (a dev tree
    /// without sections in range) falls back to the static hand-cut list.
    /// v0.9.77: the cut is LANGUAGE-AWARE — the changelog's bilingual
    /// format (per-bullet `fa:`/`en:` markers, `fa | en` titles) answers
    /// each interface in its own words, so an English popup no longer
    /// shows Persian bullets.
    pub fn update_notes_between(&self, old: &str, new: &str) -> Vec<String> {
        let lines = crate::services::release_notes::changelog_notes(
            crate::services::release_notes::BUNDLED_CHANGELOG,
            old,
            new,
            self.lang,
        );
        if lines.is_empty() {
            return self.update_notes();
        }
        // digits() localises for Persian and is a no-op for English.
        lines.iter().map(|line| self.digits(line)).collect()
    }

    /// v0.9.70: the version line under the check's clickable headline —
    /// WHICH version is available and that clicking downloads and installs.
    pub fn update_available_version(&self, version: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "نسخهٔ {} در دسترس است — برای دانلود و نصب، روی نوشتهٔ بالا کلیک کن",
                self.digits(version)
            ),
            Lang::En => format!(
                "Version {version} is available — click the line above to download and install it"
            ),
        }
    }

    /// v0.9.70: the remote offer's question — the ✓/✗ view opened from the
    /// Update button while a deferred release waits.
    pub fn update_remote_offer(&self, installed: &str, remote: &str) -> String {
        match self.language_hint() {
            Lang::Fa => format!(
                "نسخهٔ {} نصب است و نسخهٔ {} در دسترس است. به‌روزرسانی انجام شود؟",
                self.digits(installed),
                self.digits(remote)
            ),
            Lang::En => format!(
                "Version {installed} is installed; version {remote} is available. Update now?"
            ),
        }
    }

    /// v0.9.70: the download progress line — MB received of MB total,
    /// digits localised.
    pub fn update_progress_note(&self, received_bytes: u64, total_bytes: Option<u64>) -> String {
        let megabytes = |bytes: u64| format!("{:.1}", bytes as f64 / 1_048_576.0);
        match self.language_hint() {
            Lang::Fa => match total_bytes {
                Some(total) => format!(
                    "{} از {} مگابایت",
                    self.digits(megabytes(received_bytes)),
                    self.digits(megabytes(total))
                ),
                None => format!("{} مگابایت", self.digits(megabytes(received_bytes))),
            },
            Lang::En => match total_bytes {
                Some(total) => format!("{} of {} MB", megabytes(received_bytes), megabytes(total)),
                None => format!("{} MB", megabytes(received_bytes)),
            },
        }
    }

    /// v0.9.63→v0.9.64: the note after a successful update — new version
    /// in place of the old one, every desktop integration the run
    /// refreshed named in its own clause (a field report: "the update
    /// updates the .desktop file but not the desktop shortcut — and the
    /// add-to-path should be updated too, I think, so its execution never
    /// hits a problem": the flow ALREADY refreshes them wherever they
    /// exist, and the note now SAYS so, listing exactly what was
    /// rewritten), and the old file trashed.
    ///
    /// v0.9.74: `source_trashed` names the field report's own ask — after
    /// the ✓ the RUNNING copy (the file the update was offered FROM, e.g.
    /// the one in the Downloads folder) also went to the trash once the
    /// new build landed, exactly like the install dialog's own checkbox.
    pub fn update_done_note(
        &self,
        old: &str,
        new: &str,
        path: &str,
        shortcut_refreshed: bool,
        path_command_refreshed: bool,
        source_trashed: bool,
    ) -> String {
        let integrations: Vec<String> = match self.language_hint() {
            Lang::Fa => {
                let mut parts = vec!["راه‌انداز .desktop از نو ساخته شد".to_string()];
                if shortcut_refreshed {
                    parts.push("شورتکات دسکتاپ از نو نوشته شد".to_string());
                }
                if path_command_refreshed {
                    parts.push("فرمان sakura-netscope به فایل جدید اشاره می‌کند".to_string());
                }
                parts
            }
            Lang::En => {
                let mut parts = vec!["the .desktop launcher was rebuilt".to_string()];
                if shortcut_refreshed {
                    parts.push("the desktop shortcut was refreshed".to_string());
                }
                if path_command_refreshed {
                    parts
                        .push("the sakura-netscope command now points at the new file".to_string());
                }
                parts
            }
        };
        let integrations = integrations.join(", ");
        let source_clause = |trashed: bool| match self.language_hint() {
            Lang::Fa if trashed => "؛ نسخهٔ در حال اجرا هم به سطل زباله رفت",
            Lang::En if trashed => "; the running copy was moved to the trash too",
            _ => "",
        };
        match self.language_hint() {
            Lang::Fa => format!(
                "نسخهٔ {} به‌جای نسخهٔ {} در {} نصب شد؛ {}؛ نسخهٔ قدیمی به سطل زباله رفت{}.",
                self.digits(new),
                self.digits(old),
                path,
                integrations,
                source_clause(source_trashed)
            ),
            Lang::En => format!(
                "Version {new} replaced {old} at {path}; {integrations}; the old file was moved to the trash{}.",
                source_clause(source_trashed)
            ),
        }
    }

    /// v0.4.3: human byte size with localised digits (B / KB / MB / GB).
    pub fn byte_size(&self, bytes: u64) -> String {
        const KB: f64 = 1024.0;
        const MB: f64 = KB * KB;
        const GB: f64 = MB * KB;
        let value = bytes as f64;
        let (number, unit) = if value >= GB {
            (value / GB, "GB")
        } else if value >= MB {
            (value / MB, "MB")
        } else if value >= KB {
            (value / KB, "KB")
        } else {
            (value, "B")
        };
        let shown = if number >= 10.0 || unit == "B" {
            format!("{number:.0}")
        } else {
            format!("{number:.1}")
        };
        format!("{} {}", self.digits(shown), unit)
    }

    /// Translate known service-produced values (environment rows).
    pub fn map_value(&self, value: &str) -> String {
        match value {
            "Not detected" => self.value_not_detected.to_string(),
            "Not sampled yet" => self.value_not_sampled.to_string(),
            "Hidden by privacy mode" => self.value_hidden_privacy.to_string(),
            "Not configured" => self.value_not_configured.to_string(),
            "Reachable" => self.value_reachable.to_string(),
            "Unreachable" => self.value_unreachable.to_string(),
            "Ethernet" => self.value_ethernet.to_string(),
            "Wi-Fi" => self.value_wifi.to_string(),
            "Unknown" | "unknown" | "UNKNOWN" => self.value_unknown.to_string(),
            "routing traffic" => self.value_routing_traffic.to_string(),
            "present · not routing" => self.value_present_not_routing.to_string(),
            "INACTIVE" | "inactive" => self.value_inactive.to_string(),
            "running" => self.value_running.to_string(),
            "not running" => self.value_not_running.to_string(),
            "PROXY" => self.route_proxy.to_string(),
            "UPSTREAM PROXY" => self.route_proxy_upstream.to_string(),
            "LOCAL" => self.route_local.to_string(),
            "TUN" => self.route_tun.to_string(),
            "BYPASS" => self.route_bypass.to_string(),
            "DIRECT" => self.route_direct.to_string(),
            "ENABLED" => self.ssh_boot_enabled.to_string(),
            "DISABLED" => self.ssh_boot_disabled.to_string(),
            "MASKED" => self.ssh_boot_masked.to_string(),
            // Unknown values (IP addresses, hostnames, SSIDs) pass through
            // untouched — technical identifiers keep their exact form.
            _ => value.to_string(),
        }
    }

    fn language_hint(&self) -> Lang {
        match self.lang {
            Language::Fa => Lang::Fa,
            Language::En => Lang::En,
        }
    }

    /// Shortcuts reference descriptions.
    pub fn shortcut_description(&self, action: &crate::shortcuts::ShortcutAction) -> &'static str {
        use crate::shortcuts::ShortcutAction as A;
        match (self.language_hint(), action) {
            (Lang::En, A::OpenSettings) => "Open the Settings page",
            (Lang::Fa, A::OpenSettings) => "رفتن به تنظیمات",
            (Lang::En, A::PreviousTheme) => "Switch to the previous theme",
            (Lang::Fa, A::PreviousTheme) => "تم قبلی",
            (Lang::En, A::NextTheme) => "Switch to the next theme",
            (Lang::Fa, A::NextTheme) => "تم بعدی",
            (Lang::En, A::ToggleAppearance) => "Toggle light/dark appearance",
            (Lang::Fa, A::ToggleAppearance) => "تغییر حالت روشن/تاریک",
            (Lang::En, A::ToggleLanguage) => "Switch the interface language",
            (Lang::Fa, A::ToggleLanguage) => "تعویض زبان رابط",
            (Lang::En, A::TogglePrivacy) => "Toggle privacy mode (hide addresses and identities)",
            (Lang::Fa, A::TogglePrivacy) => "حالت پرایوسی (مخفی‌کردن آدرس‌ها)",
            (Lang::En, A::TogglePause) => "Pause or resume scanning",
            (Lang::Fa, A::TogglePause) => "توقف یا ادامهٔ اسکن",
            (Lang::En, A::RefreshData) => "Refresh the data of the active page",
            (Lang::Fa, A::RefreshData) => "رفرش دادهٔ همین صفحه",
            (Lang::En, A::Escape) => {
                "Close the finding menu, menus and dialogs; cancel a running speed test"
            }
            (Lang::Fa, A::Escape) => "بستن جستجو، منو و دیالوگ؛ لغو تست سرعت در حال اجرا",
            (Lang::En, A::OpenSearch) => {
                "Open the finding menu (pages, settings, targets, mirrors, processes)"
            }
            (Lang::Fa, A::OpenSearch) => {
                "باز کردن منوی جستجو (صفحه‌ها، تنظیمات، هدف‌ها، میرورها، پروسه‌ها)"
            }
            (Lang::En, A::QuitApplication) => "Quit Sakura NetScope safely",
            (Lang::Fa, A::QuitApplication) => "خروج ایمن از برنامه",
            (Lang::En, A::OpenAbout) => "Open the About page",
            (Lang::Fa, A::OpenAbout) => "رفتن به صفحهٔ درباره",
            (Lang::En, A::SwitchInterface) => {
                "Switch to the other frontend and make it the default for future launches"
            }
            (Lang::Fa, A::SwitchInterface) => {
                "رفتن به رابط دیگر و ثبت آن به‌عنوان پیش‌فرض اجراهای بعدی"
            }
            (Lang::En, A::Paste) => "Paste into the focused editable field",
            (Lang::Fa, A::Paste) => "چسباندن در فیلد قابل‌ویرایش فعال",
            (Lang::En, A::ListUp) => "Move the row selection up",
            (Lang::Fa, A::ListUp) => "رفتن به سطر بالاتر",
            (Lang::En, A::ListDown) => "Move the row selection down",
            (Lang::Fa, A::ListDown) => "رفتن به سطر پایین‌تر",
            (Lang::En, A::OpenSelected) => "Open the details of the selected row",
            (Lang::Fa, A::OpenSelected) => "باز کردن جزئیات سطر انتخاب‌شده",
            (Lang::En, A::CopyRowAddress) => "Copy the address of the selected row",
            (Lang::Fa, A::CopyRowAddress) => "کپی آدرس سطر انتخاب‌شده",
            (Lang::En, A::OpenRowMenu) => "Open the context menu of the selected row",
            (Lang::Fa, A::OpenRowMenu) => "باز کردن منوی سطر انتخاب‌شده",
            (_, A::NavigatePage { .. }) => "",
        }
    }
}

#[derive(Clone, Copy)]
enum Lang {
    En,
    Fa,
}

/// v0.5.3: glyph printed on one PHYSICAL key for the active language's
/// keyboard layout. Shortcuts bind to `KeyboardEvent.code` (layout
/// independent), and this table renders the label from the same code so each
/// language shows its own key cap: EN "Ctrl+F", FA "کنترل + ب". A new
/// language only adds its modifier word and its glyph table — no binding is
/// ever defined per language.
///
/// Persian glyphs follow the standard ISIRI 9147 layout base layer.
pub fn physical_key_glyph(code: &str, lang: Language) -> String {
    let fa = matches!(lang, Language::Fa);
    // Symbol / function / navigation keys render the same in every language.
    let universal = match code {
        "ArrowUp" => Some("↑"),
        "ArrowDown" => Some("↓"),
        "ArrowLeft" => Some("←"),
        "ArrowRight" => Some("→"),
        "Enter" => Some("Enter"),
        "Escape" => Some("Esc"),
        "Space" => Some(if fa { "اسپیس" } else { "Space" }),
        "ContextMenu" => Some(if fa { "منو" } else { "Menu" }),
        "Comma" => Some(if fa { "و" } else { "," }),
        "Period" => Some("."),
        "Slash" => Some("/"),
        "BracketLeft" => Some("["),
        "BracketRight" => Some("]"),
        "Semicolon" => Some(";"),
        "Quote" => Some("'"),
        "Backquote" => Some("`"),
        "Minus" => Some("-"),
        "Equal" => Some("="),
        _ => None,
    };
    if let Some(glyph) = universal {
        return glyph.to_string();
    }
    // Digits render as Persian numerals.
    if let Some(digit) = code.strip_prefix("Digit") {
        let persian = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];
        let shown: String = digit
            .chars()
            .map(|ch| {
                persian
                    .get(ch.to_digit(10).unwrap_or(0) as usize)
                    .copied()
                    .unwrap_or(ch)
            })
            .collect();
        return if fa { shown } else { digit.to_string() };
    }
    // F-row keys stay Latin.
    if code.starts_with('F') && code.len() <= 3 {
        return code.to_string();
    }
    // Letter keys: the Persian base-layer glyph for the same physical key.
    if let Some(letter) = code.strip_prefix("Key") {
        if fa {
            let glyph = match letter {
                "Q" => "ض",
                "W" => "ص",
                "E" => "ث",
                "R" => "ق",
                "T" => "ف",
                "Y" => "غ",
                "U" => "ع",
                "I" => "ه",
                "O" => "خ",
                "P" => "ح",
                "A" => "ش",
                "S" => "س",
                "D" => "ی",
                "F" => "ب",
                "G" => "ل",
                "H" => "ا",
                "J" => "ت",
                "K" => "ن",
                "L" => "م",
                "Z" => "ظ",
                "X" => "ط",
                "C" => "ز",
                "V" => "ر",
                "B" => "ذ",
                "N" => "د",
                "M" => "پ",
                _ => return letter.to_string(),
            };
            return glyph.to_string();
        }
        return letter.to_string();
    }
    // Unknown codes pass through unchanged.
    code.to_string()
}

pub const EN: Texts = Texts {
    lang: Language::En,
    product_name: "Sakura NetScope",
    nav_dashboard: "Dashboard",
    nav_configs: "Configs",
    nav_mirrors: "Linux mirrors",
    nav_speedtest: "Speed test",
    nav_traffic: "Traffic watch",
    nav_ssh: "SSH control",
    nav_diagnostics: "Diagnostics",
    nav_settings: "Settings",
    nav_glossary: "Glossary",
    nav_shortcuts: "Shortcuts",
    nav_about: "About",

    refresh: "Refresh",
    pause: "Pause",
    resume: "Resume",
    stop: "Stop",
    test: "Test",
    cancel: "Cancel",
    confirm: "Confirm",
    copy: "Copy",
    delete: "Delete",
    rename: "Rename",
    save: "Save",
    close: "Close",
    connect: "Connect",

    configs_scan_local: "NPV",
    configs_fetch_remote: "Remote",
    configs_refresh_all: "Refresh all",
    configs_copy_all: "Copy all",
    configs_links: "Links",
    configs_count: "links",
    configs_progress: "Progress",
    configs_ready: "Ready",
    configs_finished: "Finished",
    configs_scanning_short: "Scanning…",
    configs_fetching_short: "Fetching…",
    configs_scanning: "Scanning local files…",
    configs_fetching: "Fetching remote sources…",
    configs_no_links: "No configuration links found",
    configs_empty_hint: "Scan local NPV files or fetch remote sources",
    configs_copied: "All links copied",
    configs_error: "Unable to complete the operation",

    // ── Configs (v0.9.0) ─────────────────────────────────────────────────
    configs_cancel: "Cancel",
    configs_copy_link: "Copy",
    configs_filter_all: "All",
    configs_filter_local: "Local",
    configs_filter_remote: "Remote",
    configs_filter_protocol: "Protocol",
    configs_filter_source: "Source",
    configs_stats_total: "Total",
    configs_stats_local: "Local",
    configs_stats_remote: "Remote",
    configs_stats_files: "Files discovered",
    configs_stats_converted: "Converted",
    configs_stats_failed: "Failed",
    configs_stats_sources: "Sources processed",
    configs_stats_sources_failed: "Failed sources",
    configs_current_dir: "Scanning",
    configs_directories: "Directories",
    configs_file_results: "File results",
    configs_idle: "Idle",
    configs_success: "Completed",
    configs_partial: "Partially completed",
    configs_none_found: "Nothing found",
    configs_cancelled: "Cancelled",
    configs_status_converted: "Converted",
    configs_status_partially: "Partially converted",
    configs_status_empty: "Empty",
    configs_status_invalid: "Invalid",
    configs_status_unsupported: "Unsupported",
    configs_status_locked: "Locked",
    configs_status_read_error: "Read error",
    configs_status_parse_error: "Parse error",
    configs_status_conversion_error: "Conversion error",
    configs_status_trash_error: "Trash error",
    configs_locked_detail: "Encrypted NPVS container requires its authorized creator credential; it stays locked and preserved",
    configs_info: "Info",
    configs_stats_title: "Scan statistics",
    configs_file_deleted: "Deleted",
    configs_file_kept: "Kept",
    configs_clear: "Clear",
    configs_delete: "Delete",
    configs_delete_failed: "Delete failed",
    configs_passwords: "Passwords",
    configs_passwords_title: "NPV passphrases",
    configs_passwords_hint: "Your own creator passphrases, tried in order on every locked NPV file until one opens it. Only the name you chose is ever shown — never the secret itself.",
    configs_passwords_name: "Name",
    configs_passwords_secret: "Passphrase",
    configs_passwords_icon: "Icon",
    configs_passwords_add: "Add",
    configs_passwords_remove: "Remove",
    configs_passwords_empty: "No passphrases yet — add the ones you own.",
    configs_passwords_limit: "Up to 128 passphrases, 256 characters each",
    configs_passwords_invalid: "Each passphrase must be a single line of 1–256 characters",
    configs_passwords_stored_locally: "Stored only on this device (owner-only file)",
    configs_author_button: "Author info",
    configs_author_title: "Author information",
    configs_author_hint: "This file is an encrypted NPVS container. Everything below was readable without unlocking anything.",
    configs_author_methods: "Unlock method",
    configs_author_generation: "Generation",
    configs_author_empty: "This container carries no readable message.",
    configs_progress_endpoints: "Endpoints",
    configs_progress_done: "checked",
    configs_progress_ok: "ok",
    configs_progress_failed: "failed",

    // ── Settings → VPN ────────────────────────────────────────────────────
    category_vpn: "VPN",
    vpn_local_directories: "NPV sources",
    vpn_remote_sources: "Remote sources",
    vpn_add_folder: "Add folder",
    vpn_restore_defaults: "Restore default directories",
    vpn_missing_dir: "unavailable",
    vpn_remove_after: "Delete after convert",
    vpn_add_source: "Add source",
    vpn_edit_source: "Edit",
    vpn_remove_source: "Remove",
    vpn_delete: "Delete",
    vpn_source_name: "Name",
    vpn_source_url: "URL",
    vpn_refresh_source: "Refresh",
    vpn_enable: "Enable",
    vpn_disable: "Disable",
    vpn_refresh_all_sources: "Refresh all enabled",
    vpn_last_checked: "Last checked",
    vpn_never: "never",
    vpn_valid: "valid",
    vpn_invalid: "invalid",
    vpn_no_directories: "No scan directories configured",
    vpn_no_sources: "No remote sources configured",
    vpn_source_dialog_add_title: "Add remote source",
    vpn_source_dialog_edit_title: "Edit remote source",
    vpn_invalid_url: "Enter a valid http:// or https:// URL",
    vpn_status_ok: "OK",
    vpn_status_error: "Error",
    vpn_status_empty: "Empty",
    vpn_status_partial: "Partial",
    vpn_status_not_checked: "Not checked",
    vpn_status_disabled: "Disabled",
    vpn_status_unsupported: "Unsupported",
    vpn_source_info: "Info",
    vpn_source_details: "Details",
    vpn_source_status: "Status",
    vpn_source_error_label: "Last error",
    vpn_source_enabled_field: "Enabled",

    connected: "connected",
    local_only: "local only",
    offline: "offline",
    unknown_state: "unknown",
    scanning: "SCANNING",
    idle: "IDLE",
    paused_prefix: "paused ~ last updated",
    not_updated_yet: "paused ~ not updated yet",
    network_environment: "Network environment",
    sampled_at: "Sampled at",
    col_network: "NETWORK",
    col_addresses: "ADDRESSES",
    col_performance: "PERFORMANCE",
    col_proxy: "PROXY",
    tile_connection: "Connection",
    tile_interface: "Interface",
    tile_wifi: "Wi-Fi",
    tile_vpn: "VPN / TUN",
    tile_local_ip: "Local IP",
    tile_gateway: "Gateway",
    tile_gateway_rtt: "Gateway RTT",
    tile_public_ip: "Public IP",
    tile_public_location: "Public location",
    tile_direct_ip: "Direct IP",
    tile_direct_location: "Direct location",
    tile_dns: "DNS",
    tile_download_rate: "Download rate",
    tile_upload_rate: "Upload rate",
    tile_proxy_ip: "Proxy IP",
    tile_proxy_location: "Proxy location",
    tile_system_proxy: "System proxy",
    tile_proxy_name: "Proxy name",
    tile_netscope_proxy: "NetScope proxy",
    tile_proxy_status: "Proxy status",
    international_network: "International network",
    local_network: "Local network",
    international_sites: "International sites",
    local_sites: "Local sites",
    manage_items: "Manage items",
    prefix_label: "Prefix",
    add_item: "Add item",
    edit_item: "Edit item",
    add_prefix: "Add prefix",
    rename_label: "Rename",
    delete_prefix: "Delete prefix",
    delete_prefix_last_hint: "The last prefix cannot be deleted",
    item_name_label: "Name",
    item_host_label: "Host or address",
    no_items: "No items in this prefix yet — add the first one.",
    no_prefixes: "No prefixes yet — create one to start.",
    invalid_host: "Enter a valid host or IP address",
    duplicate_item: "This address is already in the prefix",
    name_required: "Enter a name",
    prefix_exists: "A prefix with this name already exists",
    responding: "responding",
    section_providers: "PROVIDERS",
    section_sites: "SITES",
    section_mirrors: "MIRRORS",
    scanning_disabled: "Scanning disabled",
    scanning_disabled_detail: "Enable this scan group in Settings to resume checks.",
    no_targets: "No targets configured",
    no_targets_detail: "Add items to the selected prefix from the manage islands below.",
    error_hidden_privacy: "Error details hidden by privacy mode",
    host_hidden_privacy: "Host hidden by privacy mode",
    right_click_hint: "Right-click a row for its address · click for details",
    d_host: "Host",
    d_checks: "Checks",
    d_note: "Note",
    d_state: "State",
    d_reachability: "Reachability",
    d_latest_rtt: "Latest RTT",
    d_rtt_stats: "RTT mean / min / max",
    d_loss: "Loss",
    d_check_outcomes: "CHECK OUTCOMES",
    d_history: "HISTORY",
    d_no_samples: "No samples yet.",
    d_region_global: "global",
    d_region_inside: "local",
    d_group_provider: "provider",
    d_group_site: "site",
    d_cycles: "cycles",
    d_samples: "samples",

    global_mirrors: "Global mirrors",
    local_mirrors: "Local mirrors",
    current_mirrors: "Current mirrors",
    not_scanned: "Not scanned yet",
    not_scanned_detail: "Press Test to probe the repositories configured on this machine.",
    enable_global_mirrors: "Enable Global mirrors in Settings.",
    enable_local_mirrors: "Enable Local mirrors in Settings.",
    last_tested: "Last tested at",
    fastest: "FASTEST",
    not_measured: "not measured yet",
    connection_check_note: "Results are connection checks, not a package-signature or mirror-sync validation.",

    choose_region: "Choose test region",
    scope_global: "GLOBAL",
    scope_local: "LOCAL",
    global_endpoints: "International endpoints",
    local_endpoints: "Domestic endpoints",
    test_running: "TEST RUNNING",
    result: "RESULT",
    download: "Download",
    upload: "Upload",
    latency: "Latency",
    jitter: "jitter",
    data_used: "Data used",
    failed: "Failed",
    server_hidden_privacy: "Server hidden by privacy mode",
    endpoint_hidden: "endpoint hidden",
    endpoint_health: "Endpoint health",
    refresh_health: "Refresh health",
    no_health: "No endpoint health recorded yet",
    no_health_detail: "Run a speed test or press Refresh health to load the endpoint status list.",
    speed_failed: "Speed test failed",

    connection_inventory: "Connection inventory",
    col_process: "PROCESS",
    col_local: "LOCAL",
    col_destination: "DESTINATION",
    col_route: "ROUTE",
    col_state: "STATE",
    no_connections: "No connections found",
    no_connections_detail: "Refresh after applications open network connections.",
    no_match_connections: "No matching connections in this sample",
    no_match_connections_detail: "Switch the route filter to see other connections.",
    traffic_unavailable: "Traffic inventory unavailable",
    traffic_find_placeholder: "find...",
    prefix_island: "Prefixes",
    prefix_placeholder: "new prefix, e.g. 127.0.0.1:20",
    prefix_save: "Save",
    prefix_saved: "Saved prefixes",
    prefix_remove: "Remove prefix",
    save_ip_prefix: "Save IP to prefix",
    save_app_prefix: "Save app to prefix",
    prefix_persist_error: "Couldn't save the prefix list to disk — it may be lost on restart.",
    // v0.9.56: the Make-prefix flow — the dialog the island's heading
    // button opens, its field labels, its type choices, its icon row and
    // the edit/delete actions.
    make_prefix: "Make prefix",
    edit_prefix: "Edit prefix",
    prefix_field_name: "Name",
    prefix_field_address: "Address",
    prefix_field_port: "Port",
    prefix_field_type: "Type",
    prefix_field_icon: "Icon",
    prefix_kind_all: "All",
    prefix_kind_socks: "Socks",
    prefix_kind_http: "HTTP",
    prefix_kind_https: "HTTPS",
    prefix_empty: "No prefixes yet — make one",
    prefix_results_title: "matching processes",
    prefix_no_matches: "No process matches this prefix in this sample.",
    prefix_matching: "matching connections",
    selected_connection: "Selected connection",
    process: "Process",
    pid: "PID",
    protocol_state: "Protocol · State",
    local: "Local",
    destination: "Destination",
    route: "Route",
    interface: "Interface",
    interface_unknown: "unknown",
    updated: "Updated",
    auto_sampling_paused: "Auto-refresh off",
    auto_sampling_on: "Auto-refresh on",
    auto_refresh_toggle: "Auto-refresh",

    measure_start: "Measure usage",
    measure_stop: "Stop measuring",
    usage_col: "USAGE",
    usage_total: "Total data usage",
    usage_last_checked: "Last checked data usage",
    usage_none: "not measured yet",
    cat_app: "app",
    cat_system: "system",
    cat_systemd: "systemd",
    cat_kernel: "kernel",
    cat_plain: "process",
    cat_label: "Type",
    tui_search_hint: "search",
    tui_traffic_matches: "connections",
    tui_foot_traffic_search: "Type to filter   Up/Down select   Enter apply   Esc back",

    ssh_eyebrow: "SECURE SHELL",
    ssh_server: "SSH server",
    service: "Service",
    boot: "Boot",
    port: "Port",
    listeners: "Listeners",
    no_manager_note: "No supported SSH service manager was found. Server control needs systemd, OpenRC or a SysV service script.",
    advanced_settings: "Advanced settings",
    connect_island: "Connect",
    quick_connect: "Quick connect",
    quick_connect_hint: "Run this on the other device to reach this computer.",
    no_lan_address: "No active LAN address found",
    show_qr: "Show QR",
    hide_qr: "Hide QR",
    copy_command: "Copy command",
    host_field: "Host or SSH name",
    username_field: "Username (optional)",
    port_field: "Port (optional · Termux: 8022)",
    connect_terminal: "Connect in new terminal",
    sessions_devices: "Sessions & devices",
    no_sessions: "No SSH sessions",
    no_devices: "No recent devices",
    incoming: "INCOMING",
    outgoing: "OUTGOING",
    keys_access: "Keys and access",
    generate_key: "Generate Ed25519 key",
    no_keys: "No public keys found",
    install_section: "INSTALL A PUBLIC KEY ON A REMOTE DEVICE",
    remote_host_field: "Remote host/IP",
    remote_user_field: "Remote username",
    remote_port_field: "Remote SSH port",
    install_key: "Install key (ssh-copy-id)",
    key_backups: "Encrypted key backups",
    key_backup_on: "Also write a GPG/AES-256 encrypted backup when NetScope generates a key.",
    key_backup_off: "GPG is required for encrypted SSH key backups; install gnupg to enable this option.",
    incoming_access: "Incoming access — authorized devices",
    no_authorized: "No authorized_keys entries",
    paste_public_key: "Paste the complete public key",
    device_name: "Device name (optional)",
    allow_device: "Allow this device",
    setup_security: "Setup & security",
    run_audit: "Run security audit",
    run_privileged: "Run privileged audit",
    safe_baseline: "Apply safe baseline",
    effective_settings: "EFFECTIVE SSH SECURITY SETTINGS",
    config_unreadable: "The effective sshd configuration could not be read without root. Use Run privileged audit (sudo, opens a terminal) and refresh.",
    listen_sockets: "Listen sockets",
    host_keys: "Host key fingerprints",
    firewall: "Firewall",
    last_baseline: "Last baseline result",
    confirm_service_change: "Confirm SSH service change",
    sudo_note: "The privileged command runs in a separate terminal window so sudo can ask for your password.",
    generate_dialog_title: "Generate a new Ed25519 key",
    generate_dialog_body: "A new Ed25519 key will be created in ~/.ssh. Existing keys are never changed. You can set a passphrase when prompted.",
    generate_button: "Generate key",
    revoke_title: "Revoke authorized device",
    revoke_body: "Remove authorized_keys line {line}? A timestamped backup is written first.",
    revoke_button: "Revoke",
    baseline_title: "Apply the safe SSH baseline",
    baseline_body: "This will create or update /etc/ssh/sshd_config.d/00-sakura-netscope.conf and disable root SSH login. PasswordAuthentication is left unchanged.",
    baseline_button: "Apply baseline",
    rename_title: "Rename SSH device",
    rename_placeholder: "Device name",
    save_name: "Save name",
    lan_addresses_hidden: "Local addresses are hidden by privacy mode.",

    category_appearance: "Personalization",
    category_monitoring: "Monitoring",
    default_interface_label: "Default interface",
    default_interface_note: "Choosing a different interface switches over immediately and makes it the default for future launches. F1 does the same; About → Switch to TUI changes only the current session.",
    applies_to_gui_window: "applies to the GUI window",
    theme_surfaces: "Theme and surfaces",
    typography: "Font & language",
    language_label: "Language",
    theme_label: "Theme",
    mode_label: "Mode",
    density_label: "UI density",
    font_family_label: "Font family",
    font_size_label: "Font size",
    line_height_label: "Line height",
    window_controls_island: "Window & title bar",
    use_native_title_bars: "Native window controls",
    native_title_bars_detail: "The desktop environment's own title bar and buttons. Turning it on switches the built-in controls off; turning it off does not switch them back on.",
    show_controls: "Built-in window controls",
    built_in_controls_detail: "Sakura's own buttons. Turning them off leaves a clean borderless window — the native controls stay off too, and the sidebar stays draggable.",
    control_style_label: "Control style",
    material_style_label: "Material style",
    opt_material_default: "Default",
    opt_material_aero: "Aero",
    opt_material_aqua: "Aqua",
    icon_set_label: "Icon set",
    control_size_label: "Control size",
    control_gap_label: "Control gap",
    control_order_label: "Control order",
    animation_label: "Animations",
    reduced_motion: "Reduce motion",
    reduced_motion_detail: "Dropdowns, the sidebar slide and button motion turn instant",
    animation_level_label: "Animation level",
    sidebar_waterfall_label: "Sidebar backdrop",
    sidebar_waterfall_detail: "The drifting animation inside the sidebar island",
    content_waterfall_label: "Content backdrop",
    content_waterfall_detail: "The drifting animation behind the content page",
    // v0.9.62: the background-animation family picker — renamed off
    // "waterfall" (a field report), the Bubble family renamed OCEAN.
    waterfall_animation_label: "Background animation",
    opt_waterfall_flower: "Flower",
    opt_waterfall_bubble: "Ocean",
    opt_waterfall_blink: "Blink",
    opt_waterfall_rain: "Rain",
    opt_waterfall_snow: "Snow",
    sound_island: "Sound",
    sound_volume_label: "Volume",
    sound_volume_unit: "%",
    sound_click_label: "Click sounds",
    sound_completion_label: "Task-finished sounds",
    sound_notify_label: "System notifications",
    sound_notify_summary: "A background task finished",
    sound_notify_configs: "The config fetch finished",
    sound_notify_copy: "The links were copied to the clipboard",
    sound_notify_mirrors: "The mirror speed test finished",
    sound_notify_speed: "The speed test finished",
    sound_notify_update: "The update finished installing",
    // ── v0.9.78: the Sound customize page ─────────────────────────
    sound_customize_button: "Customize sound",
    sound_customize_back: "Back",
    sound_customize_preview: "Preview",
    sound_customize_pick: "Sound",
    sound_customize_custom: "Custom",
    sound_customize_reset: "Default",
    sound_event_click: "Click",
    sound_event_toggle_on: "Toggle on",
    sound_event_toggle_off: "Toggle off",
    sound_event_config: "Fetch finished",
    sound_event_copy: "Copy all finished",
    sound_event_mirror: "Mirror test finished",
    sound_event_speed: "Speed test finished",
    sound_event_update_installed: "Update installed",
    sound_event_update_available: "Update found",
    sound_event_notify: "Notification",
    monitoring_intervals: "Intervals and limits",
    interval_label: "Scan interval",
    history_label: "History window",
    timeout_label: "Probe timeout",
    degraded_label: "Degraded threshold",
    parallel_label: "Parallel probes",
    ip_refresh_label: "Environment refresh",
    ip_family_label: "IP family",
    dns_host_label: "DNS test host",
    scanning_groups: "Scan groups and proxy",
    scan_global_providers: "Global providers",
    scan_global_sites: "Global sites",
    scan_global_mirrors: "Global mirrors",
    scan_local_providers: "Local providers",
    scan_local_sites: "Local sites",
    scan_local_mirrors: "Local mirrors",
    proxy_island: "NetScope proxy",
    proxy_host_label: "Proxy hostname",
    proxy_port_label: "Proxy port",
    proxy_type_label: "Proxy type",
    use_proxy_tests: "Prefix for monitoring",
    state_on: "on",
    state_off: "off",
    proxy_prefix_name_label: "Prefix name",
    proxy_icon_label: "Icon",
    proxy_make_default: "Make default",
    proxy_edit_prefix: "Edit prefix",
    proxy_no_prefixes: "No proxy prefixes yet — add the first one.",
    proxy_prefix_exists: "A prefix with this name already exists.",
    proxy_invalid_port: "The port must be a number.",
    speedtest_proxy_label: "Speed test proxy mode",
    save_failed: "Could not save settings",
    appearance_note: "Visual preferences apply across every page.",

    requirements: "Requirements",
    setup_island: "Setup",
    setup_start: "Start",
    setup_action_live: "Live",
    setup_interface_gui: "GUI",
    setup_interface_tui: "TUI",
    tools_available: "tools available",
    recheck_tools: "Recheck tools",
    available: "AVAILABLE",
    missing: "MISSING",
    alternative_installed: "Alternative installed",
    info: "Info",
    app_version: "Application version",
    operating_system: "Operating system",
    architecture: "Architecture",
    gui_toolkit: "GUI toolkit",
    display_backend: "Display backend preference",
    distribution: "Distribution",
    diagnostics: "Diagnostics",
    open_glossary: "Open glossary",
    open_shortcuts: "Open shortcuts",
    open_uninstall: "Uninstall",
    nav_uninstall: "Uninstall",
    uninstall_clean: "Clean selected",
    uninstall_farewell: "Sad to see you go — come back soon.",
    uninstall_missing: "already gone",
    // v0.9.80: the restyled page's sections + the backup checkbox.
    uninstall_section_items: "Removable items",
    uninstall_section_backup: "Backup",
    uninstall_backup_label: "Backup this version",
    uninstall_item_settings: "Settings (providers, keys, preferences)",
    uninstall_item_data: "Data (logs, speed-test lists, SSH history)",
    uninstall_item_cache: "Cache",
    uninstall_item_launcher: "Application launcher (.desktop)",
    uninstall_item_icon: "Launcher icon",
    uninstall_item_suite: "SakuraSuit suite folders (config + data + cache)",
    uninstall_item_binary: "The application file itself",
    uninstall_item_desktop_shortcut: "Desktop shortcut",
    uninstall_item_home_copy: "AppImage copy in the home folder (~/Applications or ~/AppImages)",
    uninstall_item_path_command: "Terminal command (~/.local/bin/sakura-netscope)",

    // v0.5.3: Install flow (About page).
    open_install: "Install",
    switch_to_tui: "Switch to TUI",
    install_title: "Install Sakura NetScope",
    install_option_home: "Copy the application into your home folder",
    install_option_entry: "Add to launcher",
    install_option_desktop: "Put a shortcut on the desktop",
    install_option_path: "Add to PATH — run the terminal version with sakura-netscope",
    install_apps_folder: "~/Applications",
    install_appimages_folder: "~/AppImages",
    install_confirm: "Install",
    install_cancel: "Cancel",
    install_done: "Installed to {path}",
    install_nothing_selected: "Pick at least one option first.",
    install_needs_appimage: "Installing needs the AppImage build — copy it into a home folder first.",
    install_location_label: "Application folder",

    // v0.9.63: self-update popup.
    update_title: "Update the installed version",
    update_confirm: "Update",
    update_decline: "No",
    update_busy: "Updating…",
    update_close: "Close",
    update_failed: "The update could not run.",
    update_notes_heading: "What's new",

    // v0.9.70: the update center.
    about_button_installed: "Installed",
    about_button_update: "Update",
    update_check_title: "Check for updates",
    update_check_looking: "Looking for an update…",
    update_available_headline: "An update is available",
    update_check_uptodate: "You are up to date — no newer release was found.",
    update_check_no_releases: "No release has been published on GitHub yet.",
    update_check_failed: "The update check failed.",
    update_remote_notes_heading: "What changes",
    update_download_busy: "Downloading the update…",
    update_install_busy: "Installing the update…",
    update_check_source: "asking GitHub · cherryCTL/SakuraSmollApps",

    // v0.9.71: the install dialog's second bloom.
    install_subtitle: "Choose what the install creates on this computer",
    install_section_location: "Where the app lands",
    install_section_integration: "Desktop integration",
    install_section_updates: "Keep updated",
    install_choose_folder: "Choose installation folder…",
    install_option_trash_source: "Move the running copy to the trash after installing",
    update_interval_label: "Look for updates",
    update_interval_caption: "at startup · GitHub releases",
    update_interval_never: "Never",
    update_interval_every_day: "Every day",
    update_interval_every_days: "Every {days} days",

    glossary_intro: "Plain-language explanations of the terms used in NetScope.",
    glossary_title: "Reading the screen",
    glossary: &[
        (
            "Internet",
            "Overall connection state. CONNECTED means a GLOBAL target answers; LOCAL ONLY means only LOCAL (domestic) targets answer; DISCONNECTED means no target answers; UNKNOWN means there are not enough results yet.",
        ),
        (
            "Network",
            "How this computer connects to a network, for example Wi-Fi, Ethernet or a mobile modem.",
        ),
        (
            "SSID",
            "The name broadcast by the Wi-Fi network you are connected to.",
        ),
        (
            "Interface",
            "The operating-system name for a network card, such as wlan0, wlp3s0 or enp2s0.",
        ),
        (
            "Local IP",
            "The address assigned to this computer inside a home or office network.",
        ),
        (
            "Public IP",
            "The public address seen through the system default route.",
        ),
        (
            "Proxy IP",
            "The public address seen by a request routed through the configured proxy.",
        ),
        (
            "Gateway",
            "Usually your router. A ping response measures the time it took to answer.",
        ),
        (
            "Proxy",
            "A middle server through which network requests can be routed.",
        ),
        (
            "Tunnel",
            "A virtual network interface, often used by VPN or TUN applications.",
        ),
        (
            "DNS",
            "The system that resolves a hostname such as example.com into an IP address.",
        ),
        (
            "Refresh interval",
            "How often the monitor starts another round of provider and site checks.",
        ),
        (
            "Degraded",
            "A reachable target whose measured response time is above the configured threshold.",
        ),
        (
            "Traffic Watch",
            "A view of local application sockets and the route used to reach each destination.",
        ),
        (
            "Flow",
            "A network conversation identified by local and remote addresses and ports.",
        ),
        (
            "Bypass",
            "A tunnel is active, but the kernel routes this particular socket through another interface.",
        ),
        (
            "ICMP",
            "A network protocol commonly used by ping to test reachability.",
        ),
        (
            "HTTPS",
            "Encrypted HTTP connectivity to a website or service.",
        ),
        (
            "Mirror",
            "A package repository that hosts copies of Linux distribution packages.",
        ),
        (
            "Authorized device",
            "A device whose public key is listed in ~/.ssh/authorized_keys and may log in to this computer.",
        ),
        (
            "Fingerprint",
            "A short unique identifier for an SSH public key, shown as SHA256 by ssh-keygen.",
        ),
        (
            "Cooldown",
            "The waiting period after a temporary speed-test endpoint failure before it is tried again (600 seconds).",
        ),
        (
            "Jitter",
            "The average variation between consecutive latency samples.",
        ),
        (
            "sshd -T",
            "A command that prints the OpenSSH server's effective configuration; reading it usually requires root.",
        ),
    ],

    shortcuts_intro: "Modifier shortcuts work anywhere — even while typing in fields. Plain-key shortcuts (arrows, Enter, Esc, F5) wait until no text field is focused.",
    registered_shortcuts: "Registered shortcuts",
    shortcuts_macos_note: "On macOS the Ctrl (⌃) modifier is replaced by ⌘. Standard text-editing chords like Ctrl+C / Ctrl+V are always left to the focused field; Ctrl+C copies a row address only when a row is selected, otherwise the browser's normal copy runs. Keys follow the physical layout, so the labels match what is printed on your keyboard in each language.",

    search_and_filter: "Search and filter",
    search_placeholder: "find",
    search_placeholder_active: "finding…",
    search_no_results: "Nothing matches",
    search_no_results_detail: "Try another word — pages, settings, targets, mirrors, processes and glossary terms are searched.",
    search_kind_page: "PAGE",
    search_kind_target: "TARGET",
    search_kind_mirror: "MIRROR",
    search_kind_process: "PROCESS",
    search_kind_term: "TERM",

    // map_value lookups
    value_not_detected: "Not detected",
    value_not_sampled: "Not sampled yet",
    value_hidden_privacy: "Hidden by privacy mode",
    value_not_configured: "Not configured",
    value_reachable: "Reachable",
    value_unreachable: "Unreachable",
    value_ethernet: "Ethernet",
    value_wifi: "Wi-Fi",
    value_unknown: "Unknown",
    value_routing_traffic: "routing traffic",
    value_present_not_routing: "present · not routing",

    brand_name: "Sakura NetScope",
    window_title: "Sakura NetScope",
    ui_scale_label: "UI scale",
    tooltip_minimise: "Minimise",
    tooltip_maximise: "Maximise",
    tooltip_restore: "Restore",
    tooltip_close: "Close",
    tooltip_search: "Open find",
    window_drag_hint: "Drag to move the window",
    sidebar_collapse: "Hide the sidebar",
    sidebar_expand: "Show the sidebar",

    sort_label: "Sort by",
    sort_default: "Default",
    sort_fastest: "Fastest",
    sort_slowest: "Slowest",
    sort_best_ping: "Best ping",
    sort_worst_ping: "Worst ping",
    sort_best_reachability: "Best reachability",
    sort_worst_reachability: "Worst reachability",
    sort_best_response: "Best response",
    sort_worst_response: "Worst response",

    value_inactive: "inactive",
    value_running: "scanning",
    value_paused: "paused",
    value_not_running: "not running",
    value_na: "N/A",

    status_up: "UP",
    status_degraded: "DEGRADED",
    status_down: "DOWN",

    route_all: "ALL",
    route_proxy: "PROXY",
    route_proxy_upstream: "UPSTREAM PROXY",
    route_local: "LOCAL",
    route_tun: "TUN",
    route_bypass: "BYPASS",
    route_direct: "DIRECT",
    counts_live: "LIVE",
    proxy_source: "Proxy source",
    proxy_users: "Proxy users",
    path: "Path",
    connections: "connections",
    connection_details: "Connection details",
    connection_status: "Status",
    status_connected: "Connected",
    connection_type: "Connection type",
    proxy_address: "Proxy address",
    connected_through: "Connected through",
    proxy_from_app: "app",
    proxy_from_manual: "manual / system proxy",
    traffic_providers_title: "VPN / PROXY PROVIDERS",
    provider_inbound: "inbound",
    provider_carries: "carries:",
    provider_exit: "exit:",
    provider_no_clients: "no apps connected yet",
    fake_ip_destination: "Fake-IP destination — handed out by the tunnel's DNS",

    mode_working: "WORKING",
    mode_all: "ALL",

    opt_dark: "dark",
    opt_light: "light",
    opt_system: "system (follows the desktop)",
    opt_compact: "Compact",
    opt_normal: "Normal",
    opt_comfortable: "Comfortable",
    opt_control_normal: "Normal",
    opt_control_classic: "Classic",
    opt_control_traffic: "Traffic light",
    opt_font_system: "System",
    opt_font_sans: "Sans-serif",
    opt_font_serif: "Serif",
    opt_font_mono: "Monospace",
    opt_font_custom: "Custom (bundled)",
    opt_style_square: "Square Traffic Lamp",
    opt_style_round: "Round Traffic Lamp",
    opt_style_classic: "Classic",
    opt_style_flower: "Flower",
    opt_order_min_max_close: "Minimise · Maximise · Close",
    opt_order_close_max_min: "Close · Maximise · Minimise",
    opt_order_max_min_close: "Maximise · Minimise · Close",
    opt_icon_flower: "Flower",
    opt_icon_geometric: "Geometric",
    opt_icon_minimal: "Minimal",
    opt_anim_full: "Full",
    opt_anim_half: "Half",
    opt_anim_minimum: "Minimum",
    opt_anim_off: "Off",
    opt_ip_auto: "auto",
    opt_speed_proxy_off: "No proxy",
    opt_speed_proxy_failed: "Retry through proxy if direct fails",
    opt_speed_proxy_everything: "Use proxy for all tests",

    unit_px: "px",
    unit_s: "s",
    unit_ms: "ms",
    unit_mb: "MB",
    unit_mbps: "Mbps",
    unit_b: "B",
    unit_kb: "KB",
    unit_gb: "GB",

    distribution_portable: "Portable (AppImage-ready, nothing installed)",

    ssh_state_active: "ACTIVE",
    ssh_state_inactive: "INACTIVE",
    ssh_state_failed: "FAILED",
    ssh_state_starting: "STARTING",
    ssh_state_stopping: "STOPPING",
    ssh_state_not_installed: "NOT INSTALLED",
    ssh_state_no_manager: "INSTALLED (NO SERVICE MANAGER)",
    ssh_boot_enabled: "ENABLED",
    ssh_boot_disabled: "DISABLED",
    ssh_boot_masked: "MASKED",
    ssh_boot_static: "STATIC",
    ssh_boot_indirect: "INDIRECT",
    ssh_boot_generated: "GENERATED",
    ssh_boot_unknown: "UNKNOWN",
    ssh_boot_unavailable: "UNAVAILABLE",
    ssh_service_not_detected: "not detected (no service manager)",
    ssh_action_stop_server: "Stop SSH server",
    ssh_action_start_server: "Start SSH server",
    ssh_action_disable_boot: "Disable start at boot",
    ssh_action_enable_boot: "Enable start at boot",
    ssh_action_unmask_boot: "Unmask and enable at boot",
    ssh_confirm_start: "Start the SSH server? Remote users may be able to log in to this computer.",
    ssh_confirm_stop: "Stop the SSH server? Existing incoming SSH sessions may be disconnected.",
    ssh_confirm_enable: "Enable the SSH server at boot? It will start automatically.",
    ssh_confirm_disable: "Disable automatic SSH server startup at boot?",
    fingerprint_hidden: "fingerprint hidden",
    fingerprint_unavailable: "fingerprint unavailable",
    qr_error: "qrencode is not installed or failed to render this address.",
    line_label: "line",
    verdict_ok: "OK",
    verdict_review: "REVIEW",

    mirrors_none_found: "No active HTTP(S) package mirrors found",
    mirrors_no_client: "The HTTP client could not be created for mirror probes.",

    // ── TUI terminal presentation (v0.9.13) ───────────────────────────────
    tui_every_sec: "EVERY {} SEC",
    tui_updated: "UPDATED {}",
    tui_not_updated_yet: "NOT UPDATED YET",
    tui_paused: "PAUSED",
    tui_active: "ACTIVE",
    tui_off: "OFF",
    tui_internet: "Internet",
    tui_network: "Network",
    tui_ssid: "SSID",
    tui_vpn_tunnel: "VPN/Tunnel",
    tui_measuring: "measuring...",
    tui_unknown: "UNKNOWN",
    tui_quality: "Quality",
    tui_reach: "Reach",
    tui_mean: "Mean",
    tui_privacy_mode: "Privacy Mode",
    tui_too_small: "Terminal too small: need {}x{}, have {}x{}",
    tui_terminal_background: "Terminal background",
    tui_ascii_mode: "ASCII mode",
    tui_opt_on: "on",
    tui_opt_off: "off",
    tui_opt_custom: "custom",
    tui_opt_default: "default",
    tui_opt_trash: "ON · TRASH",
    tui_opt_keep: "OFF (keep)",
    tui_opt_gpg: "ON · GPG AES-256",
    tui_opt_gpg_off: "OFF (default)",
    category_scanning: "Scanning",
    category_security: "Security",
    tui_foot_settings: "Tab section   Up/Down select   Left/Right change   Enter edit/toggle   Esc back",
    tui_scan_folders: "SCAN FOLDERS",
    tui_remote_sources: "REMOTE SOURCES",
    tui_vpn_folders_hint: "a add · d restore defaults · Enter/x remove",
    tui_vpn_sources_hint: "s add · t toggle · f refresh · r refresh all · x remove",
    tui_no_folders_hint: "no folders configured · a adds one · d restores the defaults",
    tui_no_sources_hint: "no sources configured · s adds one",
    tui_prompt_dns_host: "DNS test host:",
    tui_prompt_proxy_host: "Proxy hostname (empty = none):",
    tui_prompt_proxy_port: "Proxy port (1-65535):",
    tui_prompt_folder: "Scan folder path (must exist):",
    tui_prompt_source_name: "Source name:",
    tui_prompt_source_url: "Source URL (http/https):",
    tui_prompt_sound_file: "Audio file path (absolute, must exist):",
    tui_prompt_edit: "Edit:",
    tui_open_value: "open",
    tui_note_invalid_host: "Invalid proxy hostname",
    tui_note_invalid_port: "Invalid proxy port",
    tui_note_proxy_required: "Set a valid proxy host, port and type first.",
    tui_note_folder_added: "folder added.",
    tui_note_folder_removed: "folder removed.",
    tui_note_folder_missing: "folder not found.",
    tui_note_folder_duplicate: "folder already listed.",
    tui_note_folders_restored: "default scan folders restored.",
    tui_note_source_added: "source added.",
    tui_note_source_removed: "source removed.",
    tui_note_invalid_url: "the URL must be a valid http/https subscription link.",
    tui_note_gpg_required: "GPG is required for encrypted SSH key backups",
    tui_note_prefs_load_failed: "could not load VPN preferences: {}",
    tui_foot_dashboard: "Tab panels   Up/Down select   Enter details   [ ] prefix   Space pause   +/- interval",
    tui_foot_details: "Any key: back",
    tui_foot_configs: "Enter copy · f filters · Left/Right page   Esc back",
    tui_foot_diag: "Up/Down scroll   PgUp/PgDn page   Esc / d back",
    tui_foot_mirrors: "Space test mirrors   ↑/↓ scroll   Esc / t back",
    tui_foot_mirrors_testing: "Space stop testing   ↑/↓ scroll   Esc / t back",
    tui_foot_speedtest: "Space start/stop   Tab/L-R scope   m mode   r refresh   Esc back",
    tui_foot_ssh_actions: "Tab actions   Up/Down select   Enter connect   d delete   Esc/h back",
    tui_foot_ssh_history: "Tab history   Up/Down select   Enter action   Esc/h back",
    tui_foot_traffic: "Tab presets · ←/→ filter · ↑/↓ select · Enter details · / search · m measure · r refresh · Space pause · p privacy · Esc back",
    tui_foot_traffic_presets: "Tab table · ←/→ chips · Enter apply · Esc clear · a add · e edit · x delete",
    tui_foot_traffic_detail: "Esc/Enter back",
    tui_prefix_editor_hint: "Enter next · Esc cancel",
    tui_prefix_none: "No prefixes yet — a makes one",
    tui_foot_find: "Type to search   ←/→ kind   Space toggle   Up/Down select   Enter open   Esc close",
    tui_foot_glossary: "Up/Down PgUp/PgDn Home/End: scroll   q / Esc: back",
    tui_foot_about: "←/→ section · Enter action · Esc back",
    tui_provider_details: "Provider details",
    tui_system_mirrors: "System Mirrors",
    tui_find_title: "Find",
    d_reach_summary: "{}   ({}/{} cycles, window {}, warm-up {})",
    tui_configs_title: "Configs - {}",
    tui_foot_configs_full: "Tab area   ←/→ tool   ↑/↓ list   y copy all   d delete   x clear   Esc back",
    tui_foot_configs_passwords: "a add   Enter save   [/] icon   d remove   Esc back",
    tui_more_files: "... and {} more file(s)",
    tui_more_notes: "... and {} more",
    tui_status_converted_word: "converted",
    tui_diag_missing_tool: "{} missing ({})",
    tui_builtin_engines: " HTTPS and DNS probe engines are built in",
    tui_resolvers: "Resolvers",
    tui_log_file: "Log",
    tui_suggested_value: "980x600 (GUI)",
    tui_terminal_fact: "{}x{}, {}, TERM={}",
    tui_speed_title: "Speed Test · {} · {}",
    tui_testing_word: "testing",
    tui_done_word: "done",
    tui_idle_word: "idle",
    tui_starting: "  starting...",
    tui_space_starts: " Space starts the selected region's test",
    tui_transfers_ok: " {}/{} transfer(s) succeeded",
    tui_health_scroll: " {}-{}/{} - Up/Dn scroll ",
    tui_m_toggles: "   m toggles",
    tui_ssh_title: "SSH",
    tui_server_information: "Server Information",
    tui_ssh_facts: "{} · Boot: {} · Port {}",
    tui_public_authorized: "{} public · {} authorized devices",
    tui_port_header: "  PORT",
    ssh_action_start_stop: "Start/Stop SSH server",
    ssh_action_boot_toggle: "Enable/Disable start at boot",
    tui_traffic_title: "Traffic · LIVE {} | PROXY {} TUN {} BYPASS {} DIRECT {}",
    tui_traffic_paused_title: "Traffic · LIVE {} | PROXY {} TUN {} BYPASS {} DIRECT {} | PAUSED",
    tui_filter_all: "ALL",
    tui_select_row_hint: "Select a connection",
    tui_switch_gui: "Switch to GUI",
    tui_actions_header: "ACTIONS",
    tui_platform: "Platform",
    tui_frontends_value: "GUI + TUI from one shared Rust core",
    tui_toolkit: "Toolkit",
    tui_renderer_local_note: "Renderer-local: arrows/Enter select rows; Tab switches panels; Space pauses; +/- change the interval; p toggles privacy.",
    tui_quit_alias_note: "Quit Sakura NetScope safely (terminal quick-quit alias of Ctrl+Q)",
    tui_desktop_entry: "Desktop entry",
    tui_desktop_entry_detail: "the taskbar/menu launcher (user-local)",
    tui_taskbar_icon: "Taskbar icon",
    tui_taskbar_icon_detail: "the same artwork as the GUI window icon",
    tui_entry_target: "Entry target",
    tui_entry_target_detail: "sakura-netscope launcher (honours the saved default interface)",
    tui_uninstall_note: "Removes only app-owned configuration, history, cache and integration files.",
    tui_uninstall_preserved: "Downloads and user-created content are always preserved.",
    tui_foot_install: "Enter install   Left/Right update interval   u check updates   Esc back",
    tui_foot_uninstall: "Enter: remove the listed app-owned items   b: backup on/off   Esc: back",
    tui_foot_setup: "Up/Down rows   Left/Right/Space/Enter change   Enter runs the armed action   Esc skip",
    tui_foot_install_page: "Up/Down rows   Space/Enter toggle   Left/Right change   Esc back",
    tui_foot_uninstall_page: "Up/Down rows   Space/Enter select   b backup   Left/Right change   Esc back",
    tui_foot_ssh_advanced: "Up/Down select   Enter run   Left/Right change   Esc back",
    tui_foot_about_main: "Up/Down/Left/Right select   Enter open   r recheck tools   u update   Esc back",
    tui_foot_sound_customize: "Up/Down select   Left/Right change   Tab field   Enter preview   c custom   d default   Esc back",
    tui_foot_manage: "Tab group   [/] prefix   a item   p prefix   Enter edit   x del item   X del prefix   s sort   Esc back",
    tui_foot_proxy_prefixes: "a add   Enter edit   m make default   x delete   Esc back",
    tui_prompt_prefix_name: "Prefix name:",
    tui_prompt_item_name: "Item name:",
    tui_prompt_item_host: "Item host or IP:",
    tui_prompt_px_name: "Proxy prefix name:",
    tui_prompt_px_host: "Proxy host or IP:",
    tui_prompt_px_port: "Proxy port (empty = scheme default):",
    tui_prompt_px_type: "Proxy type (http/https/socks5/socks4):",
    tui_note_prefix_added: "prefix added.",
    tui_note_prefix_removed: "prefix removed.",
    tui_note_prefix_renamed: "prefix renamed.",
    tui_note_prefix_exists: "a prefix with this name already exists.",
    tui_note_last_prefix: "the last prefix cannot be removed.",
    tui_note_item_added: "item added.",
    tui_note_item_removed: "item removed.",
    tui_note_item_updated: "item updated.",
    tui_note_name_required: "enter a name.",
    tui_note_invalid_type: "type must be http, https, socks5 or socks4.",
    tui_note_px_saved: "proxy prefix saved.",
    tui_note_px_removed: "proxy prefix removed.",
    tui_note_px_default: "default proxy set.",
    tui_foot_update_offer: "u download & install   Esc back",
    tui_collecting_tools: "collecting the tool manifest... (r rechecks)",
    tui_tools_available_line: "{} of {} tools available   ·   r rechecks",
    tui_diag_scroll: "{}-{} of {}   ·   j/k scrolls",
    tui_note_desktop_unavailable: "Desktop integration is unavailable on this platform/build.",
    tui_note_rechecked: "Rechecked: {} of {} tools available.",
    tui_group_missing: "MISSING",
    tui_group_alt: "ALTERNATIVE INSTALLED",
    tui_group_available: "AVAILABLE",
    tui_status_partially_word: "partiallyconverted",
    d_rtt_summary: "mean {}, min {}, max {} over {} samples",
    tui_ok_ms: "ok {}ms",
    tui_tools: "TOOLS",
    tui_outputs_word: "Outputs",
    tui_files: "FILES",
    tui_no_links_hint: "No extracted links yet. Run scan local (or fetch remote) from the TOOLS row.",
    tui_copied_links: "copied {} link(s)",
    tui_stats_links: "links {} · local {} · remote {} · files {} · converted {}",
    // v0.9.93: `directories` shortened to the TUI compact dialect (`dirs`) so
    // the five-column two-row layout fits the stats island earlier.
    tui_stats_files: "failed {} · locked {} · unsupported {} · dirs {}",
    // v0.9.93: the `fail {}` cell retired from the counts row — the
    // outcome pair (`tui_progress_outcome`) carries it under the bar
    // instead («زیر progress bar بیا بنویس faild 0 ~ succsed 14»).
    tui_progress_counts: "dirs {} · files {} · conv {}",
    tui_progress_outcome: "failed {} ~ succeeded {}",
    tui_state_word: "state",
    tui_cycles: "cycles",
    tui_application: "APPLICATION",
    tui_environment: "ENVIRONMENT",
    tui_capabilities: "CAPABILITIES",
    tui_frontends: "Frontends",
    tui_config_folder: "Config folder",
    tui_data_folder: "Data",
    tui_suggested_size: "Suggested size",
    tui_unicode: "Unicode",
    tui_ascii_fallback: "ASCII fallback",
    tui_terminal: "Terminal",
    tui_unset: "unset",
    tui_icmp_ok: "ICMP usable (external ping)",
    tui_icmp_needs_ping: "ICMP needs an external ping; HTTPS/DNS probes are native",
    tui_testing: "TESTING",
    tui_wait: "WAIT",
    tui_testing_stop: "Testing... (Space stops)",
    tui_testing_stopped: "Testing stopped - partial results shown.",
    tui_mirrors_none: "No mirror state yet. Press Space to test the active system package sources.",
    tui_scope: "SCOPE",
    tui_completed: "COMPLETED",
    tui_wait_word: "wait",
    tui_no_result: "No result yet. Press Space to start the speed test.",
    tui_test_live: "test running · live mbps",
    tui_unsupported: "UNSUPPORTED",
    tui_cooling: "COOLING DOWN",
    tui_retry: "RETRY",
    tui_untested: "UNTESTED",
    tui_client: "Client",
    tui_agent: "Agent",
    tui_active_sessions: "ACTIVE SESSIONS",
    tui_device_history: "Device History",
    tui_custom_name: "CUSTOM NAME",
    tui_last_date: "LAST DATE",
    tui_real_name: "REAL NAME",
    tui_connect_ssh: "Connect to SSH device",
    tui_default: "default",
    tui_proto: "PROTO",
    tui_selected_hint: "Select a connection with Up / Down.",
    tui_note_refreshing: "refreshing sources…",
    tui_note_no_sources: "no enabled sources to refresh.",
    tui_note_refreshed: "refreshed {} source(s).",
    tui_note_refreshed_partial: "refreshed {}, {} returned nothing.",
    tui_note_nothing_removed: "Nothing to remove.",
    tui_note_removed_items: "Removed {} app-owned item(s).",
    tui_note_enter_host: "Enter a host to connect.",
    tui_note_ssh_opened: "SSH session opened in a new terminal window.",
    tui_note_ssh_failed: "SSH launch failed: {}",
    tui_note_ssh_unavailable: "SSH service state not loaded yet.",
    tui_note_baseline_opened: "Security baseline wizard opened in a terminal window.",
    tui_ssh_audit_running: "Reading the effective SSH security settings…",
    tui_note_privileged_audit_opened: "Privileged audit opened in a terminal window — confirm with your password, then run the audit again.",
    tui_ssh_audit_hint: "Run the security audit to read the effective sshd settings.",
    tui_note_baseline_failed: "Security baseline failed: {}",
    tui_note_ssh_action_failed: "SSH service action failed: {}",
    tui_note_clipboard: "clipboard unavailable: {}",
    tui_note_save_failed: "settings save failed: {}",
    tui_remote_note: "remote: {} ({})",
    tui_remote_done: "remote {} ({}): {} link(s)",
    tui_proxy: "Proxy",
    tui_version: "Version",
    tui_history: "History",
    tui_state_ready: "ready",
    tui_state_scanning: "scanning",
    tui_state_fetching: "fetching",
    tui_global_mirrors_box: "Global Linux Mirrors",
    tui_inside_mirrors_box: "Inside Linux Mirrors",
    tui_stats_header: "STATS",
    tui_results_title: "Results",
    tui_endpoint_health_title: "Endpoint Health",
    tui_no_devices_hint: "No devices yet. Successful SSH connections will appear here.",
    tui_row_interval: "Refresh interval",
    tui_row_degraded: "Degraded RTT",
    tui_row_ip_refresh: "IP refresh every",
    tui_row_ip_family: "IP address family",
    tui_row_proxy_tests: "Proxy for probes",
    tui_row_speedtest_proxy: "Speed test proxy",
    tui_row_remove: "Remove originals",
    tui_row_scan_global_providers: "GLOBAL providers",
    tui_row_scan_global_sites: "GLOBAL sites",
    tui_row_scan_inside_providers: "INSIDE providers",
    tui_row_scan_inside_sites: "INSIDE sites",
    tui_row_scan_global_mirrors: "GLOBAL mirrors",
    tui_row_scan_inside_mirrors: "INSIDE mirrors",
    tui_row_key_backups: "SSH key backups",
    tui_local: "LOCAL",
    req_class_must: "MUST BE INSTALLED",
    req_class_better: "BETTER TO INSTALL",
    req_class_optional: "OPTIONAL",
    req_scope_shared: "Shared",
    req_scope_gui: "GUI",
    req_scope_tui: "TUI",
    req_scope_feature: "Feature",
    tui_run: "RUN",
    tui_run_gui: "Run GUI",
    tui_run_tui: "Run TUI",
    tui_run_blocked: "A Run action stays disabled until its mandatory requirements pass.",
    tui_default_note: "The default interface changes only with F1 or on the About page.",
    tui_install_hint: "- install: {}",
    tui_foot_requirements: "Up/Down select   Left/Right change   Enter activate   Esc close",
    tui_note_gui_blocked: "GUI unavailable - missing: {}. Install it and reopen the app.",
    tui_note_tui_blocked: "TUI unavailable - missing: {}. Install it and reopen the app.",
    tui_liberrors_title: "Library errors",
    tui_liberrors_intro: "The graphical interface cannot start - these libraries resolve nowhere (neither the app's own bundle nor this system):",
    tui_liberrors_missing: "MISSING LIBRARIES",
    tui_liberrors_option_setup: "Open setup in the terminal interface",
    tui_liberrors_option_run_tui: "Use the terminal interface from now on",
    tui_liberrors_note_setup: "Setup lists every requirement with its install command; complete it, then run either interface.",
    tui_liberrors_note_run_tui: "Saves the terminal interface as the default and opens it right away.",
    tui_liberrors_saved: "The terminal interface is now the default. Use F1 or the About page to switch back later.",
    tui_liberrors_actions: "RECOVERY",
    tui_foot_liberrors: "Up/Down select   Enter activate   Esc close",
    tui_inactive: "INACTIVE",
    tui_pending: "PENDING",
    tui_warming: "WARMING UP",
    tui_local_only: "LOCAL ONLY",
    tui_excellent: "EXCELLENT",
    tui_good: "GOOD",
    tui_decent: "DECENT",
    tui_usable: "USABLE",
    tui_poor: "POOR",
    tui_awful: "AWFUL",
    tui_connection: "CONNECTION",
    tui_routing: "ROUTING & SETTINGS",
    tui_global: "GLOBAL",
    tui_inside: "INSIDE",
    tui_system_endpoint: "System endpoint",
    tui_endpoint: "Endpoint",
    tui_tunnel_if: "Tunnel IF",
    tui_no_route: "no default route",
    tui_invalid_proxy: "invalid proxy settings",
    tui_none_detected: "NONE detected",
    tui_active_with: "ACTIVE ({})",
    tui_up_not_default: "UP ({}, not default route)",
    tui_sampling: "sampling link rate...",
    tui_gateway_reply: "{} (reply {}ms)",
    tui_gateway_no_reply: "{} (no ICMP reply)",
    tui_reachable: "Reachable:",
    tui_reachability: "Reachability:",
    tui_mean_ping: "Mean ping:",
    tui_packet_loss: "Packet loss:",
    tui_median: "Median:",
    tui_nav_find: "find",
    tui_nav_dashboard: "dashboard",
    tui_nav_mirrors: "mirrors",
    tui_nav_configs: "configs",
    tui_nav_speedtest: "speedtest",
    tui_nav_traffic: "traffic",
    tui_nav_ssh: "ssh",
    tui_nav_settings: "settings",
    tui_nav_about: "about",
    tui_nav_tabs: "tabs",
    tui_tab_shortcuts: "tab shortcuts",
    tui_nav_dash: "dash",
    tui_nav_mirr: "mirr",
    tui_nav_cfg: "cfg",
    tui_nav_speed: "speed",
    tui_nav_traf: "traf",
    tui_nav_set: "set",
    tui_nav_abt: "abt",
};

pub const FA: Texts = Texts {
    lang: Language::Fa,
    // The terminal-facing product name. Written with the ZWNJ as proper
    // Persian orthography demands; the TUI's intake (`Ln::push`) renders it
    // as «ساکورا نت اسکوپ» — see rtl.rs for why the mark never reaches the
    // cells. The GUI renders the raw catalogue string with full shaping.
    product_name: "ساکورا نت‌اسکوپ",
    nav_dashboard: "داشبورد",
    nav_configs: "پیکربندی‌ها",
    nav_mirrors: "میرورهای لینوکس",
    nav_speedtest: "تست سرعت",
    nav_traffic: "ترافیک",
    nav_ssh: "کنترل SSH",
    nav_diagnostics: "عیب‌یابی",
    nav_settings: "تنظیمات",
    nav_glossary: "واژه‌نامه",
    nav_shortcuts: "میانبرها",
    nav_about: "درباره",

    refresh: "رفرش",
    pause: "توقف",
    resume: "ادامه",
    stop: "توقف تست",
    test: "تست",
    cancel: "لغو",
    confirm: "تأیید",
    copy: "کپی",
    delete: "حذف",
    rename: "تغییر نام",
    save: "ذخیره",
    close: "بستن",
    connect: "اتصال",

    configs_scan_local: "NPV",
    configs_fetch_remote: "راه دور",
    configs_refresh_all: "به‌روزرسانی همه",
    configs_copy_all: "کپی همه",
    configs_links: "لینک‌ها",
    configs_count: "لینک",
    configs_progress: "پیشرفت",
    configs_ready: "آماده",
    configs_finished: "تمام شد",
    configs_scanning_short: "اسکن…",
    configs_fetching_short: "دریافت…",
    configs_scanning: "در حال اسکن فایل‌های محلی…",
    configs_fetching: "در حال دریافت منابع…",
    configs_no_links: "لینک پیکربندی پیدا نشد",
    configs_empty_hint: "فایل‌های NPV محلی را اسکن یا منابع راه دور را دریافت کنید",
    configs_copied: "همه لینک‌ها کپی شد",
    configs_error: "عملیات انجام نشد",

    // ── Configs (نسخه ۰٫۹٫۰) ────────────────────────────────────────────
    configs_cancel: "لغو",
    configs_copy_link: "کپی",
    configs_filter_all: "همه",
    configs_filter_local: "محلی",
    configs_filter_remote: "راه دور",
    configs_filter_protocol: "پروتکل",
    configs_filter_source: "منبع",
    configs_stats_total: "کل",
    configs_stats_local: "محلی",
    configs_stats_remote: "راه دور",
    configs_stats_files: "فایل‌های یافت‌شده",
    configs_stats_converted: "تبدیل‌شده",
    configs_stats_failed: "ناموفق",
    configs_stats_sources: "منابع پردازش‌شده",
    configs_stats_sources_failed: "منابع ناموفق",
    configs_current_dir: "در حال اسکن",
    configs_directories: "پوشه‌ها",
    configs_file_results: "نتیجهٔ فایل‌ها",
    configs_idle: "بیکار",
    configs_success: "کامل شد",
    configs_partial: "تا حدی کامل شد",
    configs_none_found: "چیزی یافت نشد",
    configs_cancelled: "لغو شد",
    configs_status_converted: "تبدیل‌شده",
    configs_status_partially: "تا حدی تبدیل‌شده",
    configs_status_empty: "خالی",
    configs_status_invalid: "نامعتبر",
    configs_status_unsupported: "پشتیبانی‌نشده",
    configs_status_locked: "قفل‌شده",
    configs_status_read_error: "خطای خواندن",
    configs_status_parse_error: "خطای تجزیه",
    configs_status_conversion_error: "خطای تبدیل",
    configs_status_trash_error: "خطای سطل بازیافت",
    configs_locked_detail: "ظرف رمزنگاری‌شدهٔ NPVS به اعتبارنامهٔ مجاز سازنده نیاز دارد؛ قفل می‌ماند و محفوظ است",
    configs_info: "اطلاعات",
    configs_stats_title: "آمار اسکن",
    configs_file_deleted: "حذف شد",
    configs_file_kept: "حفظ شد",
    configs_clear: "پاک کردن",
    configs_delete: "حذف",
    configs_delete_failed: "حذف ناموفق",
    configs_passwords: "پسوردها",
    configs_passwords_title: "پسوردهای NPV",
    configs_passwords_hint: "پسوردهای سازندهٔ خودتان به‌ترتیب روی هر فایل قفل‌شدهٔ NPV امتحان می‌شوند تا یکی بازش کند. فقط نامی که انتخاب کرده‌اید نشان داده می‌شود — نه خود پسورد.",
    configs_passwords_name: "نام",
    configs_passwords_secret: "پسورد",
    configs_passwords_icon: "آیکون",
    configs_passwords_add: "افزودن",
    configs_passwords_remove: "حذف",
    configs_passwords_empty: "هنوز پسوردی نیست — آن‌هایی که دارید را اضافه کنید.",
    configs_passwords_limit: "حداکثر ۱۲۸ پسورد، هرکدام تا ۲۵۶ نویسه",
    configs_passwords_invalid: "هر پسورد باید یک خط و بین ۱ تا ۲۵۶ نویسه باشد",
    configs_passwords_stored_locally: "فقط روی همین دستگاه ذخیره می‌شود (فایل خصوصی)",
    configs_author_button: "اطلاعات نویسنده",
    configs_author_title: "اطلاعات نویسنده",
    configs_author_hint: "این فایل یک ظرف رمزنگاری‌شدهٔ NPVS است؛ همهٔ موارد زیر بدون باز کردن قفل خوانده شده‌اند.",
    configs_author_methods: "روش باز کردن قفل",
    configs_author_generation: "نسل",
    configs_author_empty: "این ظرف پیام خوانایی ندارد.",
    configs_progress_endpoints: "اندپوینت‌ها",
    configs_progress_done: "بررسی‌شده",
    configs_progress_ok: "موفق",
    configs_progress_failed: "ناموفق",

    // ── تنظیمات → وی‌پی‌ان ───────────────────────────────────────────────
    category_vpn: "وی‌پی‌ان",
    vpn_local_directories: "منابع NPV",
    vpn_remote_sources: "منابع راه دور",
    vpn_add_folder: "افزودن پوشه",
    vpn_restore_defaults: "بازگردانی پوشه‌های پیش‌فرض",
    vpn_missing_dir: "غیرقابل‌دسترس",
    vpn_remove_after: "حذف بعد از تبدیل",
    vpn_add_source: "افزودن منبع",
    vpn_edit_source: "ویرایش",
    vpn_remove_source: "حذف",
    vpn_delete: "حذف",
    vpn_source_name: "نام",
    vpn_source_url: "نشانی",
    vpn_refresh_source: "به‌روزرسانی",
    vpn_enable: "فعال‌کردن",
    vpn_disable: "غیرفعال‌کردن",
    vpn_refresh_all_sources: "به‌روزرسانی همهٔ فعال‌ها",
    vpn_last_checked: "آخرین بررسی",
    vpn_never: "هرگز",
    vpn_valid: "معتبر",
    vpn_invalid: "نامعتبر",
    vpn_no_directories: "هیچ پوشهٔ اسکنی پیکربندی نشده است",
    vpn_no_sources: "هیچ منبع راه دوری پیکربندی نشده است",
    vpn_source_dialog_add_title: "افزودن منبع راه دور",
    vpn_source_dialog_edit_title: "ویرایش منبع راه دور",
    vpn_invalid_url: "یک نشانی http:// یا https:// معتبر وارد کنید",
    vpn_status_ok: "سالم",
    vpn_status_error: "خطا",
    vpn_status_empty: "خالی",
    vpn_status_partial: "تا حدی",
    vpn_status_not_checked: "بررسی‌نشده",
    vpn_status_disabled: "غیرفعال",
    vpn_status_unsupported: "پشتیبانی‌نشده",
    vpn_source_info: "اطلاعات",
    vpn_source_details: "جزئیات",
    vpn_source_status: "وضعیت",
    vpn_source_error_label: "آخرین خطا",
    vpn_source_enabled_field: "فعال",

    connected: "متصل",
    local_only: "فقط شبکه داخلی",
    offline: "آفلاین",
    unknown_state: "نامشخص",
    scanning: "در حال اسکن",
    idle: "آماده",
    paused_prefix: "متوقف ~ آخرین به‌روزرسانی",
    not_updated_yet: "متوقف ~ هنوز به‌روز نشده",
    network_environment: "محیط شبکه",
    sampled_at: "نمونه‌برداری",
    col_network: "شبکه",
    col_addresses: "آدرس‌ها",
    col_performance: "کارایی",
    col_proxy: "پراکسی",
    tile_connection: "اتصال",
    tile_interface: "اینترفیس",
    tile_wifi: "وای‌فای",
    tile_vpn: "VPN / TUN",
    tile_local_ip: "IP داخلی",
    tile_gateway: "گیت‌وی",
    tile_gateway_rtt: "تأخیر گیت‌وی",
    tile_public_ip: "IP عمومی",
    tile_public_location: "موقعیت عمومی",
    tile_direct_ip: "IP مستقیم",
    tile_direct_location: "موقعیت مستقیم",
    tile_dns: "DNS",
    tile_download_rate: "سرعت دانلود",
    tile_upload_rate: "سرعت آپلود",
    tile_proxy_ip: "IP پراکسی",
    tile_proxy_location: "موقعیت پراکسی",
    tile_system_proxy: "پراکسی سیستم",
    tile_proxy_name: "اسم پراکسی",
    tile_netscope_proxy: "پراکسی نت‌اسکوپ",
    tile_proxy_status: "وضعیت پراکسی",
    international_network: "شبکه جهانی",
    local_network: "شبکه داخلی",
    international_sites: "سایت‌های جهانی",
    local_sites: "سایت‌های داخلی",
    manage_items: "مدیریت آیتم‌ها",
    prefix_label: "پریفیکس",
    add_item: "افزودن آیتم",
    edit_item: "ویرایش آیتم",
    add_prefix: "افزودن پریفیکس",
    rename_label: "تغییر نام",
    delete_prefix: "حذف پریفیکس",
    delete_prefix_last_hint: "آخرین پریفیکس قابل حذف نیست",
    item_name_label: "نام",
    item_host_label: "میزبان یا آدرس",
    no_items: "هنوز آیتمی در این پریفیکس نیست — اولین مورد را اضافه کنید.",
    no_prefixes: "هنوز پریفیکسی نیست — برای شروع یکی بسازید.",
    invalid_host: "یک میزبان یا آدرس IP معتبر وارد کنید",
    duplicate_item: "این آدرس از قبل در همین پریفیکس هست",
    name_required: "یک نام وارد کنید",
    prefix_exists: "پریفیکسی با این نام از قبل وجود دارد",
    responding: "پاسخگو",
    section_providers: "سرویس‌دهنده‌ها",
    section_sites: "سایت‌ها",
    section_mirrors: "میرورها",
    scanning_disabled: "اسکن خاموش است",
    scanning_disabled_detail: "برای فعال‌شدن، گروه اسکن را در تنظیمات روشن کنید.",
    no_targets: "هدفی تعریف نشده",
    no_targets_detail: "برای پریفیکس انتخاب‌شده، از جزیره‌های مدیریتِ پایین آیتم اضافه کنید.",
    error_hidden_privacy: "جزئیات خطا در حالت پرایوسی مخفی است",
    host_hidden_privacy: "هاست در حالت پرایوسی مخفی است",
    right_click_hint: "راست‌کلیک روی سطر = آدرس · کلیک = جزئیات",
    d_host: "هاست",
    d_checks: "چک‌ها",
    d_note: "یادداشت",
    d_state: "وضعیت",
    d_reachability: "دسترس‌پذیری",
    d_latest_rtt: "آخرین RTT",
    d_rtt_stats: "میانگین / کمترین / بیشترین RTT",
    d_loss: "اتلاف",
    d_check_outcomes: "نتیجه چک‌ها",
    d_history: "تاریخچه",
    d_no_samples: "هنوز نمونه‌ای نیست.",
    d_region_global: "جهانی",
    d_region_inside: "داخلی",
    d_group_provider: "سرویس‌دهنده",
    d_group_site: "سایت",
    d_cycles: "چرخه",
    d_samples: "نمونه",

    global_mirrors: "میرورهای جهانی",
    local_mirrors: "میرورهای داخلی",
    current_mirrors: "میرورهای فعلی",
    not_scanned: "هنوز اسکن نشده",
    not_scanned_detail: "برای بررسی مخازن این سیستم، تست را بزنید.",
    enable_global_mirrors: "میرورهای جهانی را در تنظیمات فعال کنید.",
    enable_local_mirrors: "میرورهای داخلی را در تنظیمات فعال کنید.",
    last_tested: "آخرین تست",
    fastest: "سریع‌ترین",
    not_measured: "هنوز اندازه گرفته نشده",
    connection_check_note: "این‌ها فقط بررسی اتصال‌اند، نه تأیید امضای پکیج یا همگام‌بودن میرور.",

    choose_region: "انتخاب ناحیه تست",
    scope_global: "جهانی",
    scope_local: "داخلی",
    global_endpoints: "سرورهای جهانی",
    local_endpoints: "سرورهای داخلی",
    test_running: "تست در حال اجرا",
    result: "نتیجه",
    download: "دانلود",
    upload: "آپلود",
    latency: "تأخیر",
    jitter: "جیتر",
    data_used: "داده مصرف‌شده",
    failed: "ناموفق",
    server_hidden_privacy: "سرور در حالت پرایوسی مخفی است",
    endpoint_hidden: "مخفی",
    endpoint_health: "سلامت سرورها",
    refresh_health: "رفرش سلامت",
    no_health: "هنوز چیزی ثبت نشده",
    no_health_detail: "یک تست سرعت بگیرید یا رفرش سلامت را بزنید.",
    speed_failed: "تست سرعت ناموفق بود",

    connection_inventory: "اتصال‌ها",
    col_process: "برنامه",
    col_local: "محلی",
    col_destination: "مقصد",
    col_route: "مسیر",
    col_state: "وضعیت",
    no_connections: "اتصالی پیدا نشد",
    no_connections_detail: "بعد از باز شدن اتصال‌های جدید، رفرش بزنید.",
    no_match_connections: "چیزی با فیلتر مطابقت ندارد",
    no_match_connections_detail: "برای دیدن بقیه، فیلتر مسیر را عوض کنید.",
    traffic_unavailable: "خواندن اتصال‌ها ممکن نشد",
    traffic_find_placeholder: "جستجو...",
    prefix_island: "پیشوندها",
    prefix_placeholder: "پیشوند جدید، مثلاً 127.0.0.1:20",
    prefix_save: "ذخیره",
    prefix_saved: "پیشوندهای ذخیره‌شده",
    prefix_remove: "حذف پیشوند",
    save_ip_prefix: "ذخیرهٔ IP در پیشوندها",
    save_app_prefix: "ذخیرهٔ برنامه در پیشوندها",
    prefix_persist_error: "ذخیرهٔ فهرست پیشوندها روی دیسک ممکن نشد — ممکن است پس از راه‌اندازی مجدد از بین برود.",
    // v0.9.56: the Make-prefix flow — the dialog the island's heading
    // button opens, its field labels, its type choices, its icon row and
    // the edit/delete actions.
    make_prefix: "ساخت پیشوند",
    edit_prefix: "ویرایش پیشوند",
    prefix_field_name: "نام",
    prefix_field_address: "آدرس",
    prefix_field_port: "پورت",
    prefix_field_type: "نوع",
    prefix_field_icon: "نماد",
    prefix_kind_all: "همه",
    prefix_kind_socks: "ساکس",
    prefix_kind_http: "HTTP",
    prefix_kind_https: "HTTPS",
    prefix_empty: "هنوز پیشوندی نیست — یکی بساز",
    prefix_results_title: "پروسس‌های منطبق",
    prefix_no_matches: "در این نمونه، پروسسی با این پیشوند پیدا نشد.",
    prefix_matching: "اتصال منطبق",
    selected_connection: "اتصال انتخاب‌شده",
    process: "برنامه",
    pid: "PID",
    protocol_state: "پروتکل · وضعیت",
    local: "محلی",
    destination: "مقصد",
    route: "مسیر",
    interface: "اینترفیس",
    interface_unknown: "نامشخص",
    updated: "به‌روز",
    auto_sampling_paused: "رفرش خودکار خاموش",
    auto_sampling_on: "رفرش خودکار روشن",
    auto_refresh_toggle: "رفرش خودکار",

    measure_start: "سنجش مصرف",
    measure_stop: "توقف سنجش",
    usage_col: "مصرف",
    usage_total: "مصرف کلی داده",
    usage_last_checked: "مصرف آخرین بررسی",
    usage_none: "هنوز سنجیده نشده",
    cat_app: "اپ",
    cat_system: "سیستمی",
    cat_systemd: "systemd",
    cat_kernel: "هسته",
    cat_plain: "پروسس",
    cat_label: "دسته",
    tui_search_hint: "جستجو",
    tui_traffic_matches: "اتصال‌ها",
    tui_foot_traffic_search: "برای صافی بنویسید · ↑/↓ انتخاب · Enter اعمال · Esc بازگشت",

    ssh_eyebrow: "SSH",
    ssh_server: "سرور SSH",
    service: "سرویس",
    boot: "بوت",
    port: "پورت",
    listeners: "لیسنرها",
    no_manager_note: "مدیر سرویس SSH پیدا نشد؛ کنترل سرور به systemd یا OpenRC یا اسکریپت SysV نیاز دارد.",
    advanced_settings: "تنظیمات پیشرفته",
    connect_island: "اتصال",
    quick_connect: "اتصال سریع",
    quick_connect_hint: "این را روی دستگاه مقابل اجرا کنید تا به این سیستم برسد.",
    no_lan_address: "آدرس LAN فعالی پیدا نشد",
    show_qr: "نمایش QR",
    hide_qr: "بستن QR",
    copy_command: "کپی دستور",
    host_field: "هاست یا نام SSH",
    username_field: "نام کاربری (اختیاری)",
    port_field: "پورت (اختیاری · ترموکس: ۸۰۲۲)",
    connect_terminal: "اتصال در ترمینال جدید",
    sessions_devices: "نشست‌ها و دستگاه‌ها",
    no_sessions: "نشست SSH‌ای نیست",
    no_devices: "دستگاهی ذخیره نشده",
    incoming: "ورودی",
    outgoing: "خروجی",
    keys_access: "کلیدها و دسترسی",
    generate_key: "ساخت کلید Ed25519",
    no_keys: "کلید عمومی‌ای پیدا نشد",
    install_section: "نصب کلید عمومی روی دستگاه دیگر",
    remote_host_field: "هاست/IP مقصد",
    remote_user_field: "نام کاربری مقصد",
    remote_port_field: "پورت SSH مقصد",
    install_key: "نصب کلید (ssh-copy-id)",
    key_backups: "بکاپ رمزشدهٔ کلیدها",
    key_backup_on: "هنگام ساخت کلید، یک بکاپ رمزشدهٔ GPG/AES-256 هم ساخته شود.",
    key_backup_off: "برای بکاپ رمزشدهٔ کلید، GPG لازم است؛ gnupg را نصب کنید.",
    incoming_access: "دسترسی ورودی — دستگاه‌های مجاز",
    no_authorized: "authorized_keys خالی است",
    paste_public_key: "کلید عمومی را کامل بچسبانید",
    device_name: "نام دستگاه (اختیاری)",
    allow_device: "اجازه به این دستگاه",
    setup_security: "امنیت و راه‌اندازی",
    run_audit: "بررسی امنیتی",
    run_privileged: "بررسی با sudo",
    safe_baseline: "اعمال پیکربندی امن",
    effective_settings: "تنظیمات امنیتی مؤثر SSH",
    config_unreadable: "خواندن پیکربندی مؤثر sshd بدون root ممکن نشد. «بررسی با sudo» را بزنید (ترمینال باز می‌شود) و بعد رفرش کنید.",
    listen_sockets: "سوکت‌های در حال شنود",
    host_keys: "اثر انگشت کلیدهای هاست",
    firewall: "فایروال",
    last_baseline: "نتیجهٔ آخرین بیس‌لاین",
    confirm_service_change: "تأیید تغییر سرویس SSH",
    sudo_note: "دستور ممتاز در یک ترمینال جدا اجرا می‌شود تا sudo بتواند رمز بپرسد.",
    generate_dialog_title: "ساخت کلید Ed25519 جدید",
    generate_dialog_body: "یک کلید Ed25519 در ‎~/.ssh ساخته می‌شود؛ کلیدهای قبلی دست نمی‌خورند. موقع ساخت می‌توانید passphrase بگذارید.",
    generate_button: "ساخت کلید",
    revoke_title: "لغو دسترسی دستگاه",
    revoke_body: "خط {line} از authorized_keys حذف شود؟ اول یک بکاپ زمان‌دار نوشته می‌شود.",
    revoke_button: "لغو دسترسی",
    baseline_title: "اعمال بیس‌لاین امن SSH",
    baseline_body: "فایل ‎/etc/ssh/sshd_config.d/00-sakura-netscope.conf ساخته/به‌روز می‌شود و ورود root با SSH خاموش می‌شود؛ PasswordAuthentication دست نمی‌خورد.",
    baseline_button: "اعمال",
    rename_title: "تغییر نام دستگاه",
    rename_placeholder: "نام دستگاه",
    save_name: "ذخیره نام",
    lan_addresses_hidden: "آدرس‌های محلی در حالت پرایوسی مخفی‌اند.",

    category_appearance: "شخصی‌سازی",
    category_monitoring: "پایش",
    default_interface_label: "رابط پیش‌فرض",
    default_interface_note: "انتخاب رابط دیگر، بلافاصله به آن سوییچ می‌کند و پیش‌فرض اجراهای بعدی می‌شود. کلید F1 هم رابط مقصد را پیش‌فرض می‌کند؛ اما گزینهٔ تغییر رابط در صفحهٔ درباره فقط برای همین نشست است.",
    applies_to_gui_window: "مربوط به پنجرهٔ رابط گرافیکی",
    theme_surfaces: "تم و رنگ‌ها",
    typography: "فونت و زبان",
    language_label: "زبان",
    theme_label: "تم",
    mode_label: "حالت",
    density_label: "تراکم UI",
    font_family_label: "نوع فونت",
    font_size_label: "اندازه فونت",
    line_height_label: "ارتفاع خط",
    window_controls_island: "پنجره و نوار عنوان",
    use_native_title_bars: "کنترل‌های بومی پنجره",
    native_title_bars_detail: "نوار عنوان و دکمه‌های خودِ محیط دسکتاپ. روشن کردن آن کنترل‌های داخلی را خاموش می‌کند؛ خاموش کردن آن، آن‌ها را خودکار روشن نمی‌کند.",
    show_controls: "کنترل‌های داخلی پنجره",
    built_in_controls_detail: "دکمه‌های خودِ ساکورا. خاموش کردنشان یک پنجرهٔ بی‌قاب تمیز می‌سازد — کنترل‌های بومی هم خاموش می‌مانند و نوار کنار، پنجره را می‌کشد.",
    control_style_label: "سبک کنترل‌ها",
    material_style_label: "سبک متریال",
    opt_material_default: "پیش‌فرض",
    opt_material_aero: "آئرو",
    opt_material_aqua: "آکوا",
    icon_set_label: "ست آیکون",
    control_size_label: "اندازه کنترل‌ها",
    control_gap_label: "فاصله کنترل‌ها",
    control_order_label: "ترتیب کنترل‌ها",
    animation_label: "انیمیشن‌ها",
    reduced_motion: "کاهش حرکت",
    reduced_motion_detail: "دراپ‌داون‌ها، اسلایدِ سایدبار و حرکتِ دکمه‌ها بی‌درنگ می‌شوند",
    animation_level_label: "شدت انیمیشن",
    sidebar_waterfall_label: "پس‌زمینهٔ سایدبار",
    sidebar_waterfall_detail: "انیمیشنِ شناورِ داخلِ جزیرهٔ سایدبار",
    content_waterfall_label: "پس‌زمینهٔ محتوا",
    content_waterfall_detail: "انیمیشنِ شناورِ پشتِ صفحهٔ محتوا",
    // v0.9.62: انیمیشنِ پس‌زمینه — گلبرگ / اقیانوس / چشمک.
    waterfall_animation_label: "انیمیشنِ پس‌زمینه",
    opt_waterfall_flower: "گلبرگ",
    opt_waterfall_bubble: "اقیانوس",
    opt_waterfall_blink: "چشمک",
    opt_waterfall_rain: "باران",
    opt_waterfall_snow: "برف",
    sound_island: "صدا",
    sound_volume_label: "بلندی صدا",
    sound_volume_unit: "درصد",
    sound_click_label: "صدای کلیک",
    sound_completion_label: "صدای تمام‌شدن کار",
    sound_notify_label: "نوتفیکیشن سیستم",
    sound_notify_summary: "یک کارِ پس‌زمینه تمام شد",
    sound_notify_configs: "فچِ کانفیگ‌ها تمام شد",
    sound_notify_copy: "کانفیگ‌ها به کلیپ‌بورد کپی شد",
    sound_notify_mirrors: "تستِ سرعتِ میرورها تمام شد",
    sound_notify_speed: "تستِ سرعت تمام شد",
    sound_notify_update: "نصبِ بروزرسانی تمام شد",
    // ── v0.9.78: صفحهٔ کاستومایز صدا ──────────────────────────
    sound_customize_button: "کاستومایز صدا",
    sound_customize_back: "برگشت",
    sound_customize_preview: "پخش",
    sound_customize_pick: "صدا",
    sound_customize_custom: "کاستوم",
    sound_customize_reset: "پیش‌فرض",
    sound_event_click: "کلیک",
    sound_event_toggle_on: "روشن‌شدن کلید",
    sound_event_toggle_off: "خاموش‌شدن کلید",
    sound_event_config: "پایان فچ",
    sound_event_copy: "پایان کپی همه",
    sound_event_mirror: "تمام‌شدن تست میرور",
    sound_event_speed: "تمام‌شدن تست سرعت",
    sound_event_update_installed: "نصب‌شدن بروزرسانی",
    sound_event_update_available: "پیدا‌شدن بروزرسانی",
    sound_event_notify: "نوتفیکیشن",
    monitoring_intervals: "بازه‌ها و محدودیت‌ها",
    interval_label: "بازه اسکن",
    history_label: "پنجره تاریخچه",
    timeout_label: "تایم‌اوت پروب",
    degraded_label: "آستانه کندی",
    parallel_label: "پروب موازی",
    ip_refresh_label: "رفرش محیط شبکه",
    ip_family_label: "نسل IP",
    dns_host_label: "هاست تست DNS",
    scanning_groups: "گروه‌های اسکن و پراکسی",
    scan_global_providers: "سرویس‌دهنده‌های جهانی",
    scan_global_sites: "سایت‌های جهانی",
    scan_global_mirrors: "میرورهای جهانی",
    scan_local_providers: "سرویس‌دهنده‌های داخلی",
    scan_local_sites: "سایت‌های داخلی",
    scan_local_mirrors: "میرورهای داخلی",
    proxy_island: "پراکسی نت‌اسکوپ",
    proxy_host_label: "هاست پراکسی",
    proxy_port_label: "پورت پراکسی",
    proxy_type_label: "نوع پراکسی",
    use_proxy_tests: "پریفیکس برای پایش",
    state_on: "روشن",
    state_off: "خاموش",
    proxy_prefix_name_label: "نام پریفیکس",
    proxy_icon_label: "آیکن",
    proxy_make_default: "پیش‌فرض کردن",
    proxy_edit_prefix: "ویرایش پریفیکس",
    proxy_no_prefixes: "هنوز پریفیکسِ پراکسی‌ای نیست — اولین را بسازید.",
    proxy_prefix_exists: "پریفیکسی با این نام از قبل وجود دارد.",
    proxy_invalid_port: "پورت باید عدد باشد.",
    speedtest_proxy_label: "حالت پراکسی تست سرعت",
    save_failed: "ذخیرهٔ تنظیمات نشد",
    appearance_note: "این تنظیمات روی همهٔ صفحه‌ها اعمال می‌شود.",

    requirements: "پیش‌نیازها",
    setup_island: "راه‌اندازی",
    setup_start: "شروع",
    setup_action_live: "لایو",
    setup_interface_gui: "رابط گرافیکی",
    setup_interface_tui: "رابط ترمینال",
    tools_available: "ابزار موجود",
    recheck_tools: "بررسی مجدد ابزارها",
    available: "موجود",
    missing: "نصب نیست",
    alternative_installed: "جایگزین نصب است",
    info: "اطلاعات",
    app_version: "نسخه برنامه",
    operating_system: "سیستم‌عامل",
    architecture: "معماری",
    gui_toolkit: "تولکیت GUI",
    display_backend: "بک‌اند نمایش",
    distribution: "توزیع",
    diagnostics: "عیب‌یابی",
    open_glossary: "واژه‌نامه",
    open_shortcuts: "میانبرها",
    open_uninstall: "حذف برنامه",
    nav_uninstall: "حذف برنامه",
    uninstall_clean: "پاک کردن انتخاب‌شده‌ها",
    uninstall_farewell: "از رفتنت ناراحت شدم، زود برگرد.",
    uninstall_missing: "وجود ندارد",
    // v0.9.80: بخش‌بندی صفحهٔ حذف + گذینهٔ بکاپ.
    uninstall_section_items: "اقلام قابل حذف",
    uninstall_section_backup: "بکاپ",
    uninstall_backup_label: "بکاپ این نسخه",
    uninstall_item_settings: "تنظیمات و پیکربندی",
    uninstall_item_data: "داده‌های برنامه",
    uninstall_item_cache: "کش",
    uninstall_item_launcher: "راه‌انداز برنامه (.desktop)",
    uninstall_item_icon: "آیکون راه‌انداز",
    uninstall_item_suite: "پوشه‌های SakuraSuit (کل سوئیت)",
    uninstall_item_binary: "فایل برنامه",
    uninstall_item_desktop_shortcut: "میان‌بر دسکتاپ",
    uninstall_item_home_copy: "کپی AppImage در پوشهٔ خانه (~/Applications یا ~/AppImages)",
    uninstall_item_path_command: "فرمان ترمینال (~/.local/bin/sakura-netscope)",

    // v0.5.3: نصب برنامه (صفحهٔ درباره).
    open_install: "نصب",
    switch_to_tui: "رفتن به رابط ترمینال",
    install_title: "نصب ساکورا نت‌اسکوپ",
    install_option_home: "کپی برنامه داخل پوشهٔ خانه",
    install_option_entry: "اضافه کردن به لانچر",
    install_option_desktop: "گذاشتن میان‌بر روی دسکتاپ",
    install_option_path: "افزودن به PATH — اجرای نسخهٔ ترمینالی با فرمان sakura-netscope",
    install_apps_folder: "~/Applications",
    install_appimages_folder: "~/AppImages",
    install_confirm: "نصب",
    install_cancel: "لغو",
    install_done: "در {path} نصب شد",
    install_nothing_selected: "حداقل یک گزینه را انتخاب کن.",
    install_needs_appimage: "نصب نسخهٔ AppImage ممکن است — اول آن را داخل پوشهٔ خانه کپی کن.",
    install_location_label: "پوشهٔ برنامه",

    // v0.9.63: پاپ‌آپ به‌روزرسانی.
    update_title: "به‌روزرسانی نسخهٔ نصب‌شده",
    update_confirm: "به‌روزرسانی",
    update_decline: "نه",
    update_busy: "در حال به‌روزرسانی…",
    update_close: "بستن",
    update_failed: "به‌روزرسانی انجام نشد.",
    update_notes_heading: "تازه‌های این نسخه",

    // v0.9.70: مرکز به‌روزرسانی.
    about_button_installed: "نصب‌شده",
    about_button_update: "به‌روزرسانی",
    update_check_title: "بررسی به‌روزرسانی",
    update_check_looking: "در حال جستجوی به‌روزرسانی…",
    update_available_headline: "یک به‌روزرسانی در دسترس است",
    update_check_uptodate: "به‌روز هستید — نسخهٔ جدیدتری پیدا نشد.",
    update_check_no_releases: "هنوز هیچ نسخه‌ای روی GitHub منتشر نشده است.",
    update_check_failed: "بررسی به‌روزرسانی انجام نشد.",
    update_remote_notes_heading: "چه چیزهایی عوض می‌شود",
    update_download_busy: "در حال دانلود به‌روزرسانی…",
    update_install_busy: "در حال نصب به‌روزرسانی…",
    update_check_source: "پرس‌وجو از گیتهاب · cherryCTL/SakuraSmollApps",

    // v0.9.71: شکوفایی دومِ دیالوگِ نصب.
    install_subtitle: "انتخاب کن نصب چه چیزهایی روی این سیستم بسازد",
    install_section_location: "برنامه کجا نصب شود",
    install_section_integration: "یکپارچه‌سازی با دسکتاپ",
    install_section_updates: "به‌روز نگه‌داشتن",
    install_choose_folder: "انتخاب پوشهٔ نصب…",
    install_option_trash_source: "بعد از نصب، نسخهٔ در حال اجرا را به سطل زباله بینداز",
    update_interval_label: "بررسی نسخهٔ جدید",
    update_interval_caption: "در شروع برنامه · ریلیزهای گیتهاب",
    update_interval_never: "هیچ‌وقت",
    update_interval_every_day: "هر روز",
    update_interval_every_days: "هر {days} روز",

    glossary_intro: "توضیح سادهٔ واژه‌هایی که در نت‌اسکوپ می‌بینید.",
    glossary_title: "راهنمای صفحه",
    glossary: &[
        (
            "Internet",
            "وضعیت کلی اتصال. CONNECTED یعنی یک هدف جهانی جواب می‌دهد؛ LOCAL ONLY یعنی فقط هدف‌های داخلی جواب می‌دهند؛ DISCONNECTED یعنی هیچ‌کدام؛ UNKNOWN یعنی هنوز نتیجه کافی نیست.",
        ),
        (
            "Network",
            "نوع اتصال این سیستم به شبکه؛ مثلاً وای‌فای، اترنت یا مودم.",
        ),
        ("SSID", "نامی که شبکهٔ وای‌فای پخش می‌کند."),
        (
            "Interface",
            "نامی که سیستم‌عامل برای کارت شبکه می‌گذارد؛ مثل wlan0 یا enp2s0.",
        ),
        (
            "Local IP",
            "آدرسی که داخل شبکهٔ خانه یا اداره به این سیستم داده شده.",
        ),
        (
            "Public IP",
            "آدرس عمومی‌ای که از مسیر پیش‌فرض سیستم دیده می‌شود.",
        ),
        (
            "Proxy IP",
            "آدرس عمومی‌ای که از مسیر پراکسی تنظیم‌شده دیده می‌شود.",
        ),
        (
            "Gateway",
            "معمولاً روتر شما؛ زمان پاسخ پینگ همان تاخیر تا آن است.",
        ),
        (
            "Proxy",
            "سروری میانی که می‌شود درخواست‌های شبکه را از آن رد کرد.",
        ),
        (
            "Tunnel",
            "اینترفیس مجازی که معمولاً برنامه‌های VPN یا TUN می‌سازند.",
        ),
        (
            "DNS",
            "سیستمی که نام دامنه مثل example.com را به IP تبدیل می‌کند.",
        ),
        (
            "Refresh interval",
            "هر چند ثانیه یک دور چک سرویس‌دهنده‌ها و سایت‌ها شروع شود.",
        ),
        (
            "Degraded",
            "هدفی که می‌رسد ولی زمان پاسخش بالاتر از آستانه است.",
        ),
        (
            "Traffic Watch",
            "نمایش سوکت‌های برنامه‌های محلی و مسیر احتمالی هر کدام.",
        ),
        (
            "Flow",
            "یک مکالمهٔ شبکه که با آدرس و پورت دو طرف شناخته می‌شود.",
        ),
        (
            "Bypass",
            "تونل فعال است ولی این سوکت خاص از اینترفیس دیگری می‌رود.",
        ),
        ("ICMP", "پروتکلی که ping با آن کار می‌کند."),
        ("HTTPS", "اتصال HTTP رمزشده به یک سایت یا سرویس."),
        (
            "Mirror",
            "مخزنی که کپی پکیج‌های توزیع‌های لینوکس را نگه می‌دارد.",
        ),
        (
            "Authorized device",
            "دستگاهی که کلید عمومی‌اش در ‎~/.ssh/authorized_keys است و می‌تواند وارد این سیستم شود.",
        ),
        (
            "Fingerprint",
            "شناسهٔ کوتاه یکتای یک کلید عمومی SSH (به شکل SHA256).",
        ),
        (
            "Cooldown",
            "مدت صبر بعد از شکست موقت یک سرور تست سرعت تا دوباره امتحان شود (۶۰۰ ثانیه).",
        ),
        ("Jitter", "میانگین نوسان بین نمونه‌های تأخیر پشت سر هم."),
        (
            "sshd -T",
            "دستوری که پیکربندی مؤثر سرور OpenSSH را چاپ می‌کند؛ خواندنش معمولاً root می‌خواهد.",
        ),
    ],

    shortcuts_intro: "میانبرهای دارای Ctrl همه‌جا کار می‌کنند — حتی داخل فیلدهای متنی. کلیدهای تکی (جهت‌ها، Enter، Esc، F5) فقط وقتی فیلدی فعال نیست کار می‌کنند.",
    registered_shortcuts: "میانبرهای ثبت‌شده",
    shortcuts_macos_note: "در مک، ⌘ جای Ctrl را می‌گیرد. میانبرهای معمول ویرایش مثل Ctrl+C/V برای فیلد فعال می‌مانند؛ Ctrl+C فقط وقتی سطری انتخاب شده آدرسش را کپی می‌کند. کلیدها از چیدمان فیزیکی خوانده می‌شوند، پس برچسب هر زبان با حرف روی همان کلید کیبورد خودت نشان داده می‌شود.",

    search_and_filter: "جستجو و فیلتر",
    search_placeholder: "جستجو",
    search_placeholder_active: "در حال جستجو…",
    search_no_results: "چیزی پیدا نشد",
    search_no_results_detail: "کلمهٔ دیگری را امتحان کنید — صفحه‌ها، تنظیمات، هدف‌ها، میرورها، پروسه‌ها و واژه‌های راهنما جستجو می‌شوند.",
    search_kind_page: "صفحه",
    search_kind_target: "هدف",
    search_kind_mirror: "میرور",
    search_kind_process: "پروسه",
    search_kind_term: "واژه",

    // map_value lookups
    value_not_detected: "پیدا نشد",
    value_not_sampled: "هنوز نمونه‌برداری نشده",
    value_hidden_privacy: "در حالت پرایوسی مخفی است",
    value_not_configured: "تنظیم نشده",
    value_reachable: "در دسترس",
    value_unreachable: "در دسترس نیست",
    value_ethernet: "اترنت",
    value_wifi: "وای‌فای",
    value_unknown: "نامشخص",
    value_routing_traffic: "مسیریابی فعال",
    value_present_not_routing: "موجود · بدون مسیریابی",

    brand_name: "رصدگر شبکهٔ ساکورا",
    window_title: "رصدگر شبکهٔ ساکورا",
    ui_scale_label: "مقیاس رابط",
    tooltip_minimise: "کمینه‌کردن",
    tooltip_maximise: "بیشینه‌کردن",
    tooltip_restore: "بازگردانی",
    tooltip_close: "بستن",
    tooltip_search: "باز کردن یافتن",
    window_drag_hint: "برای جابه‌جایی پنجره بکشید",
    sidebar_collapse: "جمع کردن نوار کناری",
    sidebar_expand: "نمایش نوار کناری",

    sort_label: "دسته‌بندی بر اساس",
    sort_default: "پیش‌فرض",
    sort_fastest: "سریع‌ترین",
    sort_slowest: "کندترین",
    sort_best_ping: "بهترین پینگ",
    sort_worst_ping: "بدترین پینگ",
    sort_best_reachability: "بهترین دسترس‌پذیری",
    sort_worst_reachability: "بدترین دسترس‌پذیری",
    sort_best_response: "بهترین پاسخ‌دهی",
    sort_worst_response: "بدترین پاسخ‌دهی",

    value_inactive: "غیرفعال",
    value_running: "در حال اسکن",
    value_paused: "متوقف",
    value_not_running: "غیرفعال",
    value_na: "—",

    status_up: "سالم",
    status_degraded: "کند",
    status_down: "قطع",

    route_all: "همه",
    route_proxy: "پراکسی",
    route_proxy_upstream: "بالادست پراکسی",
    route_local: "محلی",
    route_tun: "تونل",
    route_bypass: "بای‌پس",
    route_direct: "مستقیم",
    counts_live: "زنده",
    proxy_source: "منبع پراکسی",
    proxy_users: "استفاده‌کنندگان از پراکسی",
    path: "مسیر",
    connections: "اتصال",
    connection_details: "جزئیات اتصال",
    connection_status: "وضعیت",
    status_connected: "متصل",
    connection_type: "نوع اتصال",
    proxy_address: "آدرس پراکسی",
    connected_through: "اتصال از طریق",
    proxy_from_app: "اپلیکیشن",
    proxy_from_manual: "پراکسی دستی یا سیستمی",
    traffic_providers_title: "تأمین‌کنندگان وی‌پی‌ان و پراکسی",
    provider_inbound: "ورودی",
    provider_carries: "حامل:",
    provider_exit: "خروجی:",
    provider_no_clients: "هنوز اپی متصل نیست",
    fake_ip_destination: "مقصدِ فیک-آی‌پی — ساختهٔ DNS تونل",

    mode_working: "سالم",
    mode_all: "همه",

    opt_dark: "تاریک",
    opt_light: "روشن",
    opt_system: "سیستم (همانند دسکتاپ)",
    opt_compact: "فشرده",
    opt_normal: "معمولی",
    opt_comfortable: "راحت",
    opt_control_normal: "نرمال",
    opt_control_classic: "کلاسیک",
    opt_control_traffic: "ترافیک لایت",
    opt_font_system: "سیستمی",
    opt_font_sans: "سانس-سریف",
    opt_font_serif: "سریف",
    opt_font_mono: "هم‌عرض",
    opt_font_custom: "فونت همراه برنامه",
    opt_style_square: "چراغ راهِ مربعی",
    opt_style_round: "چراغ راهِ گرد",
    opt_style_classic: "کلاسیک",
    opt_style_flower: "گل",
    opt_order_min_max_close: "کمینه · بیشینه · بستن",
    opt_order_close_max_min: "بستن · بیشینه · کمینه",
    opt_order_max_min_close: "بیشینه · کمینه · بستن",
    opt_icon_flower: "گل",
    opt_icon_geometric: "هندسی",
    opt_icon_minimal: "مینیمال",
    opt_anim_full: "کامل",
    opt_anim_half: "نیمه",
    opt_anim_minimum: "حداقلی",
    opt_anim_off: "خاموش",
    opt_ip_auto: "خودکار",
    opt_speed_proxy_off: "بدون پراکسی",
    opt_speed_proxy_failed: "اگر مسیر مستقیم شکست خورد، از پراکسی",
    opt_speed_proxy_everything: "پراکسی برای همهٔ تست‌ها",

    unit_px: "پیکسل",
    unit_s: "ثانیه",
    unit_ms: "میلی‌ثانیه",
    unit_mb: "مگابایت",
    unit_mbps: "مگابیت بر ثانیه",
    unit_b: "بایت",
    unit_kb: "کیلوبایت",
    unit_gb: "گیگابایت",

    distribution_portable: "قابل‌حمل (آمادهٔ AppImage؛ چیزی نصب نمی‌شود)",

    ssh_state_active: "فعال",
    ssh_state_inactive: "غیرفعال",
    ssh_state_failed: "خراب",
    ssh_state_starting: "در حال راه‌اندازی",
    ssh_state_stopping: "در حال توقف",
    ssh_state_not_installed: "نصب نیست",
    ssh_state_no_manager: "نصب است (بدون مدیر سرویس)",
    ssh_boot_enabled: "فعال در بوت",
    ssh_boot_disabled: "غیرفعال در بوت",
    ssh_boot_masked: "ماسک‌شده",
    ssh_boot_static: "ایستا",
    ssh_boot_indirect: "غیرمستقیم",
    ssh_boot_generated: "تولیدشده",
    ssh_boot_unknown: "نامشخص",
    ssh_boot_unavailable: "در دسترس نیست",
    ssh_service_not_detected: "شناسایی نشد (بدون مدیر سرویس)",
    ssh_action_stop_server: "توقف سرور SSH",
    ssh_action_start_server: "راه‌اندازی سرور SSH",
    ssh_action_disable_boot: "غیرفعال‌کردن شروع در بوت",
    ssh_action_enable_boot: "فعال‌کردن شروع در بوت",
    ssh_action_unmask_boot: "برداشتن ماسک و فعال‌سازی در بوت",
    ssh_confirm_start: "سرور SSH راه‌اندازی شود؟ کاربران راه دور ممکن است بتوانند وارد این رایانه شوند.",
    ssh_confirm_stop: "سرور SSH متوقف شود؟ نشست‌های ورودیِ موجود ممکن است قطع شوند.",
    ssh_confirm_enable: "سرور SSH در بوت فعال شود؟ به‌طور خودکار راه‌اندازی خواهد شد.",
    ssh_confirm_disable: "راه‌اندازی خودکار سرور SSH در بوت غیرفعال شود؟",
    fingerprint_hidden: "اثر انگشت مخفی است",
    fingerprint_unavailable: "اثر انگشت موجود نیست",
    qr_error: "qrencode نصب نیست یا رندر این آدرس ممکن نشد.",
    line_label: "خط",
    verdict_ok: "درست",
    verdict_review: "بررسی",

    mirrors_none_found: "هیچ میرور HTTP(S) فعالی در فایل‌های پیکربندی پشتیبانی‌شده پیدا نشد.",
    mirrors_no_client: "کلاینت HTTP برای بررسی میرورها ساخته نشد.",

    // ── TUI terminal presentation (v0.9.13) ───────────────────────────────
    tui_every_sec: "هر {} ثانیه",
    tui_updated: "به‌روز {}",
    tui_not_updated_yet: "هنوز به‌روز نشده",
    tui_paused: "مکث",
    tui_active: "فعال",
    tui_off: "خاموش",
    tui_internet: "اینترنت",
    tui_network: "شبکه",
    tui_ssid: "SSID",
    tui_vpn_tunnel: "تونل/VPN",
    tui_measuring: "در حال اندازه‌گیری…",
    tui_unknown: "نامشخص",
    tui_quality: "کیفیت",
    tui_reach: "دسترس",
    tui_mean: "میانگین",
    tui_privacy_mode: "حالت حریم خصوصی",
    tui_too_small: "ترمینال کوچک است: حداقل {}×{} لازم است، فعلی {}×{}",
    tui_terminal_background: "پس‌زمینهٔ ترمینال",
    tui_ascii_mode: "حالت ASCII",
    tui_opt_on: "روشن",
    tui_opt_off: "خاموش",
    tui_opt_custom: "سفارشی",
    tui_opt_default: "پیش‌فرض",
    tui_opt_trash: "روشن · سطل بازیافت",
    tui_opt_keep: "خاموش (نگه‌داشتن)",
    tui_opt_gpg: "روشن · GPG AES-256",
    tui_opt_gpg_off: "خاموش (پیش‌فرض)",
    category_scanning: "اسکن",
    category_security: "امنیت",
    tui_foot_settings: "Tab بخش · ↑/↓ انتخاب · ←/→ تغییر · Enter ویرایش · Esc بازگشت",
    tui_scan_folders: "پوشه‌های اسکن",
    tui_remote_sources: "منابع راه دور",
    tui_vpn_folders_hint: "a افزودن · d پیش‌فرض‌ها · Enter/x حذف",
    tui_vpn_sources_hint: "s افزودن · t وضعیت · f رفرش · r رفرش همه · x حذف",
    tui_no_folders_hint: "پوشه‌ای تنظیم نشده · a می‌افزاید · d پیش‌فرض‌ها را برمی‌گرداند",
    tui_no_sources_hint: "منبعی تنظیم نشده · s می‌افزاید",
    tui_prompt_dns_host: "میزبان تست DNS:",
    tui_prompt_proxy_host: "نام میزبان پراکسی (خالی = بدون پراکسی):",
    tui_prompt_proxy_port: "پورت پراکسی (۱-۶۵۵۳۵):",
    tui_prompt_folder: "مسیر پوشهٔ اسکن (باید موجود باشد):",
    tui_prompt_source_name: "نام منبع:",
    tui_prompt_source_url: "نشانی منبع (http/https):",
    tui_prompt_sound_file: "مسیر فایل صدا (مطلق، باید موجود باشد):",
    tui_prompt_edit: "ویرایش:",
    tui_open_value: "باز کردن",
    tui_note_invalid_host: "نام میزبان پراکسی نامعتبر است",
    tui_note_invalid_port: "پورت پراکسی نامعتبر است",
    tui_note_proxy_required: "اول میزبان، پورت و نوع پراکسیِ معتبر را تنظیم کنید.",
    tui_note_folder_added: "پوشه اضافه شد.",
    tui_note_folder_removed: "پوشه حذف شد.",
    tui_note_folder_missing: "پوشه پیدا نشد.",
    tui_note_folder_duplicate: "این پوشه از قبل در فهرست هست.",
    tui_note_folders_restored: "پوشه‌های پیش‌فرض اسکن بازگردانی شدند.",
    tui_note_source_added: "منبع اضافه شد.",
    tui_note_source_removed: "منبع حذف شد.",
    tui_note_invalid_url: "نشانی باید یک لینک اشتراک http/https معتبر باشد.",
    tui_note_gpg_required: "برای پشتیبان‌گیری رمزنگاری‌شدهٔ کلیدهای SSH باید GPG نصب باشد",
    tui_note_prefs_load_failed: "بارگذاری ترجیحات VPN ناموفق بود: {}",
    tui_foot_dashboard: "Tab پنل‌ها · ↑/↓ انتخاب · Enter جزئیات · [ ] پریفیکس · Space مکث · +/- بازه",
    tui_foot_details: "هر کلید: بازگشت",
    tui_foot_configs: "Enter کپی · f صافی‌ها · ←/→ صفحه · Esc بازگشت",
    tui_foot_diag: "↑/↓ پیمایش · PgUp/PgDn صفحه · Esc / d بازگشت",
    tui_foot_mirrors: "Space تست میرورها · ↑/↓ پیمایش · Esc / t بازگشت",
    tui_foot_mirrors_testing: "Space توقف تست · ↑/↓ پیمایش · Esc / t بازگشت",
    tui_foot_speedtest: "Space شروع/توقف · Tab/←→ دامنه · m حالت · r رفرش · Esc بازگشت",
    tui_foot_ssh_actions: "Tab اقدام‌ها · ↑/↓ انتخاب · Enter اتصال · d حذف · Esc/h بازگشت",
    tui_foot_ssh_history: "Tab تاریخچه · ↑/↓ انتخاب · Enter اقدام · Esc/h بازگشت",
    tui_foot_traffic: "Tab پریفیکس‌ها · ←/→ صافی · ↑/↓ انتخاب · Enter جزئیات · / جستجو · m سنجش · r رفرش · Space مکث · p حریم خصوصی · Esc بازگشت",
    tui_foot_traffic_presets: "Tab جدول · ←/→ چیپ‌ها · Enter اعمال · Esc پاک‌کردن · a افزودن · e ویرایش · x حذف",
    tui_foot_traffic_detail: "Esc/Enter بازگشت",
    tui_prefix_editor_hint: "Enter بعدی · Esc لغو",
    tui_prefix_none: "هنوز پیشوندی نیست — با a یکی بساز",
    tui_foot_find: "برای صافی بنویسید · ←/→ نوع · Space روشن/خاموش · ↑/↓ انتخاب · Enter باز کردن · Esc بازگشت",
    tui_foot_glossary: "↑/↓ پیمایش · Esc بازگشت",
    tui_foot_about: "←/→ بخش · Enter اقدام · Esc بازگشت",
    tui_provider_details: "جزئیات ارائه‌دهنده",
    tui_system_mirrors: "میرورهای سیستم",
    tui_find_title: "جستجو",
    d_reach_summary: "{}   ({}/{} چرخه، پنجره {}، گرم‌کردن {})",
    tui_configs_title: "پیکربندی‌ها - {}",
    tui_foot_configs_full: "Tab ناحیه · ←/→ ابزار · ↑/↓ فهرست · y کپی همه · d حذف · x پاک کردن · Esc بازگشت",
    tui_foot_configs_passwords: "a افزودن · Enter ذخیره · [/] آیکن · d حذف · Esc بازگشت",
    tui_more_files: "… و {} فایل دیگر",
    tui_more_notes: "… و {} مورد دیگر",
    tui_status_converted_word: "تبدیل‌شده",
    tui_diag_missing_tool: "{} نصب نیست ({})",
    tui_builtin_engines: " موتورهای پروب HTTPS و DNS داخلی‌اند",
    tui_resolvers: "حل‌کننده‌ها",
    tui_log_file: "گزارش",
    tui_suggested_value: "۹۸۰×۶۰۰ (GUI)",
    tui_terminal_fact: "{}×{}، {}، TERM={}",
    tui_speed_title: "تست سرعت · {} · {}",
    tui_testing_word: "در حال تست",
    tui_done_word: "کامل شد",
    tui_idle_word: "بیکار",
    tui_starting: "  در حال شروع…",
    tui_space_starts: " با Space تست منطقهٔ انتخابی شروع می‌شود",
    tui_transfers_ok: " {}/{} انتقال موفق بود",
    tui_health_scroll: " {}-{}/{} - ↑/↓ پیمایش ",
    tui_m_toggles: "   m تغییر حالت",
    tui_ssh_title: "SSH",
    tui_server_information: "اطلاعات سرور",
    tui_ssh_facts: "{} · بوت: {} · پورت {}",
    tui_public_authorized: "{} عمومی · {} دستگاه مجاز",
    tui_port_header: "  پورت",
    ssh_action_start_stop: "راه‌اندازی/توقف سرویس SSH",
    ssh_action_boot_toggle: "فعال/غیرفعال راه‌اندازی در بوت",
    tui_traffic_title: "ترافیک · زنده {} | پراکسی {} تونل {} بایپس {} مستقیم {}",
    tui_traffic_paused_title: "ترافیک · زنده {} | پراکسی {} تونل {} بایپس {} مستقیم {} | مکوف",
    tui_filter_all: "همه",
    tui_select_row_hint: "یک اتصال انتخاب کنید",
    tui_switch_gui: "رفتن به GUI",
    tui_actions_header: "اقدام‌ها",
    tui_platform: "پلتفرم",
    tui_frontends_value: "GUI و TUI از یک هستهٔ مشترک Rust",
    tui_toolkit: "تولکیت",
    tui_renderer_local_note: "محلی راستر: جهت‌نماها/Enter انتخاب ردیفها؛ Tab جابه‌جایی پنل‌ها؛ Space مکوف؛ +/- تغییر بازه؛ p حریم خصوصی.",
    tui_quit_alias_note: "خروج امن از Sakura NetScope (معادل ترمینالی سریع Ctrl+Q)",
    tui_desktop_entry: "مداخ دسکتاپ",
    tui_desktop_entry_detail: "لانچر منوی تاسک‌بار (برای کاربر)",
    tui_taskbar_icon: "آیکون تاسک‌بار",
    tui_taskbar_icon_detail: "همان تصویر آیکون پنجرهٔ GUI",
    tui_entry_target: "مقصد مداخ",
    tui_entry_target_detail: "لانچر sakura-netscope (رابط پیش‌فرض ذخیره‌شده را ملاحظه می‌کند)",
    tui_uninstall_note: "فقط فایل‌های مالک برنامه (پیکربندی، تاریخچه، کش و یکپارچگی) حذف می‌شوند.",
    tui_uninstall_preserved: "دانلودها و محتویات ساختهٔ کاربر همیشه محفوظ می‌مانند.",
    tui_foot_install: "Enter نصب · ←/→ بازهٔ بروزرسانی · u بررسی نسخه · Esc بازگشت",
    tui_foot_uninstall: "Enter: حذف موارد فهرست‌شده · b: بکاپ روشن/خاموش · Esc: بازگشت",
    tui_foot_setup: "↑/↓ ردیف‌ها · ←/→/Space/Enter تغییر · Enter دکمهٔ فعال را اجرا می‌کند · Esc رد شدن",
    tui_foot_install_page: "↑/↓ ردیف‌ها · Space/Enter روشن/خاموش · ←/→ تغییر · Esc بازگشت",
    tui_foot_uninstall_page: "↑/↓ ردیف‌ها · Space/Enter انتخاب · b بکاپ · ←/→ تغییر · Esc بازگشت",
    tui_foot_ssh_advanced: "↑/↓ انتخاب · Enter اجرا · ←/→ تغییر · Esc بازگشت",
    tui_foot_about_main: "↑/↓/←/→ انتخاب · Enter باز کردن · r بررسی مجدد ابزارها · u بروزرسانی · Esc بازگشت",
    tui_foot_sound_customize: "↑/↓ انتخاب · ←/→ تغییر · Tab فیلد · Enter پخش · c کاستوم · d پیش‌فرض · Esc بازگشت",
    tui_foot_manage: "Tab گروه · [/] پریفیکس · a آیتم · p پریفیکس · Enter ویرایش · x حذف آیتم · X حذف پریفیکس · s مرتب‌سازی · Esc بازگشت",
    tui_foot_proxy_prefixes: "a افزودن · Enter ویرایش · m پیش‌فرض · x حذف · Esc بازگشت",
    tui_prompt_prefix_name: "نام پریفیکس:",
    tui_prompt_item_name: "نام آیتم:",
    tui_prompt_item_host: "میزبان یا IP آیتم:",
    tui_prompt_px_name: "نام پریفیکس پراکسی:",
    tui_prompt_px_host: "میزبان یا IP پراکسی:",
    tui_prompt_px_port: "پورت پراکسی (خالی = پیش‌فرض طرح):",
    tui_prompt_px_type: "نوع پراکسی (http/https/socks5/socks4):",
    tui_note_prefix_added: "پریفیکس اضافه شد.",
    tui_note_prefix_removed: "پریفیکس حذف شد.",
    tui_note_prefix_renamed: "نام پریفیکس تغییر کرد.",
    tui_note_prefix_exists: "پریفیکسی با این نام وجود دارد.",
    tui_note_last_prefix: "آخرین پریفیکس قابل حذف نیست.",
    tui_note_item_added: "آیتم اضافه شد.",
    tui_note_item_removed: "آیتم حذف شد.",
    tui_note_item_updated: "آیتم به‌روزرسانی شد.",
    tui_note_name_required: "یک نام وارد کنید.",
    tui_note_invalid_type: "نوع باید http یا https یا socks5 یا socks4 باشد.",
    tui_note_px_saved: "پریفیکس پراکسی ذخیره شد.",
    tui_note_px_removed: "پریفیکس پراکسی حذف شد.",
    tui_note_px_default: "پراکسی پیش‌فرض تنظیم شد.",
    tui_foot_update_offer: "u دانلود و نصب · Esc بازگشت",
    tui_collecting_tools: "در حال جمع‌آوری فهرست ابزارها… (r بررسی می‌کند)",
    tui_tools_available_line: "{} از {} ابزار در دسترس · r بررسی می‌کند",
    tui_diag_scroll: "{}-{} از {}   ·   j/k اسکرول",
    tui_note_desktop_unavailable: "یکپارچگی دسکتاپ در این پلتفرم/نسخه در دسترس نیست.",
    tui_note_rechecked: "بررسی مجدد: {} از {} ابزار در دسترس است.",
    tui_group_missing: "مفقود",
    tui_group_alt: "جایگزین نصب شده",
    tui_group_available: "در دسترس",
    tui_status_partially_word: "تا حدی تبدیل‌شده",
    d_rtt_summary: "میانگین {}، کمینه {}، بیشینه {} در {} نمونه",
    tui_ok_ms: "سالم {}ms",
    tui_tools: "ابزارها",
    tui_outputs_word: "خروجی‌ها",
    tui_files: "فایل‌ها",
    tui_no_links_hint: "هنوز لینکی استخراج نشده. از ردیف ابزارها، اسکن محلی (یا دریافت راه دور) را اجرا کنید.",
    tui_copied_links: "{} لینک کپی شد",
    tui_stats_links: "لینک {} · محلی {} · راه دور {} · فایل {} · تبدیل‌شده {}",
    tui_stats_files: "ناموفق {} · قفل‌شده {} · پشتیبانی‌نشده {} · پوشه {}",
    // v0.9.93: the `ناموفق {}` cell retired with the EN twin — the
    // outcome pair carries it under the bar instead.
    tui_progress_counts: "پوشه {} · فایل {} · تبدیل {}",
    tui_progress_outcome: "ناموفق {} ~ موفق {}",
    tui_state_word: "وضعیت",
    tui_cycles: "چرخه",
    tui_application: "برنامه",
    tui_environment: "محیط",
    tui_capabilities: "قابلیت‌ها",
    tui_frontends: "رابط‌ها",
    tui_config_folder: "پوشهٔ پیکربندی",
    tui_data_folder: "داده‌ها",
    tui_suggested_size: "اندازهٔ پیشنهادی",
    tui_unicode: "یونیکد",
    tui_ascii_fallback: "جایگزین ASCII",
    tui_terminal: "ترمینال",
    tui_unset: "تنظیم‌نشده",
    tui_icmp_ok: "ICMP در دسترس است (ping خارجی)",
    tui_icmp_needs_ping: "ICMP به ping خارجی نیاز دارد؛ پروب‌های HTTPS/DNS بومی‌اند",
    tui_testing: "در حال تست",
    tui_wait: "در انتظار",
    tui_testing_stop: "در حال تست… (Space متوقف می‌کند)",
    tui_testing_stopped: "تست متوقف شد — نتایج جزئی نمایش داده می‌شود.",
    tui_mirrors_none: "هنوز داده‌ای نیست. با Space منابع بستهٔ فعال سیستم را تست کنید.",
    tui_scope: "دامنه",
    tui_completed: "کامل شد",
    tui_wait_word: "انتظار",
    tui_no_result: "هنوز نتیجه‌ای نیست. با Space تست سرعت را شروع کنید.",
    tui_test_live: "تست در حال اجرا · مگابیتِ لحظه‌ای",
    tui_unsupported: "پشتیبانی‌نشده",
    tui_cooling: "در حال خنک‌شدن",
    tui_retry: "تلاش مجدد",
    tui_untested: "تست‌نشده",
    tui_client: "کلاینت",
    tui_agent: "ایجنت",
    tui_active_sessions: "نشست‌های فعال",
    tui_device_history: "تاریخچهٔ دستگاه‌ها",
    tui_custom_name: "نام سفارشی",
    tui_last_date: "آخرین تاریخ",
    tui_real_name: "نام واقعی",
    tui_connect_ssh: "اتصال به دستگاه SSH",
    tui_default: "پیش‌فرض",
    tui_proto: "پروتکل",
    tui_selected_hint: "با ↑/↓ یک اتصال انتخاب کنید.",
    tui_note_refreshing: "در حال رفرش منابع…",
    tui_note_no_sources: "منبع فعالی برای رفرش نیست.",
    tui_note_refreshed: "{} منبع رفرش شد.",
    tui_note_refreshed_partial: "{} منبع رفرش شد، {} چیزی برنگرداند.",
    tui_note_nothing_removed: "چیزی برای حذف نیست.",
    tui_note_removed_items: "{} موردِ متعلق به برنامه حذف شد.",
    tui_note_enter_host: "یک میزبان برای اتصال وارد کنید.",
    tui_note_ssh_opened: "نشست SSH در یک پنجرهٔ ترمینال جدید باز شد.",
    tui_note_ssh_failed: "اجرای SSH ناموفق بود: {}",
    tui_note_ssh_unavailable: "وضعیت سرویس SSH هنوز بارگذاری نشده است.",
    tui_note_baseline_opened: "ویزارد خط پایهٔ امنیتی در یک پنجرهٔ ترمینال باز شد.",
    tui_ssh_audit_running: "در حال خواندن تنظیمات امنیتی مؤثر SSH…",
    tui_note_privileged_audit_opened: "بررسی با sudo در یک پنجرهٔ ترمینال باز شد — با رمز عبور تأیید کنید و دوباره بررسی را اجرا کنید.",
    tui_ssh_audit_hint: "بررسی امنیتی را اجرا کنید تا تنظیمات مؤثر sshd خوانده شود.",
    tui_note_baseline_failed: "خط پایهٔ امنیتی ناموفق بود: {}",
    tui_note_ssh_action_failed: "عملیات سرویس SSH ناموفق بود: {}",
    tui_note_clipboard: "دسترسی به کلیپ‌بورد ممکن نیست: {}",
    tui_note_save_failed: "ذخیرهٔ تنظیمات ناموفق بود: {}",
    tui_remote_note: "راه دور: {} ({})",
    tui_remote_done: "راه دور {} ({}): {} لینک",
    tui_proxy: "پراکسی",
    tui_version: "نسخه",
    tui_history: "تاریخچه",
    tui_state_ready: "آماده",
    tui_state_scanning: "در حال اسکن",
    tui_state_fetching: "در حال دریافت",
    tui_global_mirrors_box: "میرورهای لینوکس جهانی",
    tui_inside_mirrors_box: "میرورهای لینوکس داخلی",
    tui_stats_header: "آمار",
    tui_results_title: "نتایج",
    tui_endpoint_health_title: "سلامت سرورها",
    tui_no_devices_hint: "هنوز دستگاهی نیست. اتصال‌های SSH موفق اینجا نمایش داده می‌شوند.",
    tui_row_interval: "بازهٔ رفرش",
    tui_row_degraded: "آستانهٔ افت کیفیت",
    tui_row_ip_refresh: "رفرش IP هر",
    tui_row_ip_family: "نسل آدرس IP",
    tui_row_proxy_tests: "پراکسی برای پروب‌ها",
    tui_row_speedtest_proxy: "پراکسی تست سرعت",
    tui_row_remove: "حذف نسخه‌های اصلی",
    tui_row_scan_global_providers: "ارائه‌دهنده‌های جهانی",
    tui_row_scan_global_sites: "سایت‌های جهانی",
    tui_row_scan_inside_providers: "ارائه‌دهنده‌های داخلی",
    tui_row_scan_inside_sites: "سایت‌های داخلی",
    tui_row_scan_global_mirrors: "میرورهای جهانی",
    tui_row_scan_inside_mirrors: "میرورهای داخلی",
    tui_row_key_backups: "پشتیبان کلیدهای SSH",
    tui_local: "داخلی",
    req_class_must: "باید نصب باشد",
    req_class_better: "بهتر است نصب باشد",
    req_class_optional: "اختیاری",
    req_scope_shared: "مشترک",
    req_scope_gui: "GUI",
    req_scope_tui: "TUI",
    req_scope_feature: "ویژگی",
    tui_run: "اجرا",
    tui_run_gui: "اجرای رابط گرافیکی",
    tui_run_tui: "اجرای رابط ترمینال",
    tui_run_blocked: "تا وقتی نیازهای اجباری برآورده نشوند، دکمهٔ اجرا فعال نمی‌شود.",
    tui_default_note: "رابط پیش‌فرض فقط با F1 یا از صفحهٔ درباره تغییر می‌کند.",
    tui_install_hint: "— نصب: {}",
    tui_foot_requirements: "↑/↓ انتخاب · ←/→ تغییر · Enter اجرا · Esc بستن",
    tui_note_gui_blocked: "رابط گرافیکی در دسترس نیست — نیازمند: {}. نصب کنید و برنامه را دوباره باز کنید.",
    tui_note_tui_blocked: "رابط ترمینال در دسترس نیست — نیازمند: {}. نصب کنید و برنامه را دوباره باز کنید.",
    tui_liberrors_title: "خطاهای کتابخانه",
    tui_liberrors_intro: "رابط گرافیکی اجرا نمی‌شود — این کتابخانه‌ها نه در بستهٔ خود برنامه و نه روی سیستم شما پیدا شدند:",
    tui_liberrors_missing: "کتابخانه‌های گمشده",
    tui_liberrors_option_setup: "باز کردن نصب و راه‌اندازی در رابط ترمینال",
    tui_liberrors_option_run_tui: "از این به بعد رابط ترمینال را استفاده کن",
    tui_liberrors_note_setup: "صفحهٔ نصب، همهٔ نیازها را با فرمان نصبشان نشان می‌دهد؛ کاملش کنید و بعد هر رابطی را که خواستید اجرا کنید.",
    tui_liberrors_note_run_tui: "رابط ترمینال را به‌عنوان پیش‌فرض ذخیره می‌کند و همین حالا بازش می‌کند.",
    tui_liberrors_saved: "رابط ترمینال از الان پیش‌فرض است. برای برگشت، بعداً F1 یا صفحهٔ درباره را ببینید.",
    tui_liberrors_actions: "بازیابی",
    tui_foot_liberrors: "↑/↓ انتخاب · Enter اجرا · Esc بستن",
    tui_inactive: "غیرفعال",
    tui_pending: "در انتظار",
    tui_warming: "در حال گرم‌شدن",
    tui_local_only: "فقط شبکه داخلی",
    tui_excellent: "عالی",
    tui_good: "خوب",
    tui_decent: "قابل قبول",
    tui_usable: "قابل استفاده",
    tui_poor: "ضعیف",
    tui_awful: "بسیار ضعیف",
    tui_connection: "اتصال",
    tui_routing: "مسیریابی و تنظیمات",
    tui_global: "جهانی",
    tui_inside: "داخلی",
    tui_system_endpoint: "نقطهٔ پایانی سیستم",
    tui_endpoint: "نقطهٔ پایانی",
    tui_tunnel_if: "اینترفیس تونل",
    tui_no_route: "بدون مسیر پیش‌فرض",
    tui_invalid_proxy: "تنظیمات پراکسی نامعتبر",
    tui_none_detected: "مشخص نشد",
    tui_active_with: "فعال ({})",
    tui_up_not_default: "بالا ({}, مسیر پیش‌فرض نیست)",
    tui_sampling: "در حال نمونه‌برداری نرخ…",
    tui_gateway_reply: "{} (پاسخ {}ms)",
    tui_gateway_no_reply: "{} (بدون پاسخ ICMP)",
    tui_reachable: "دسترس:",
    tui_reachability: "دسترس‌پذیری:",
    tui_mean_ping: "میانگین پینگ:",
    tui_packet_loss: "اتلاف بسته:",
    tui_median: "میانه:",
    tui_nav_find: "جستجو",
    tui_nav_dashboard: "داشبورد",
    tui_nav_mirrors: "میرورها",
    tui_nav_configs: "پیکربندی",
    tui_nav_speedtest: "تست سرعت",
    tui_nav_traffic: "ترافیک",
    tui_nav_ssh: "ssh",
    tui_nav_settings: "تنظیمات",
    tui_nav_about: "درباره",
    tui_nav_tabs: "تب‌ها",
    tui_tab_shortcuts: "شورتکات همین تب",
    tui_nav_dash: "داش",
    tui_nav_mirr: "میر",
    tui_nav_cfg: "کانف",
    tui_nav_speed: "سرعت",
    tui_nav_traf: "تراف",
    tui_nav_set: "تنظ",
    tui_nav_abt: "درب",
};

/// English tool purposes (single source; matches `services::diagnostics`).
fn english_tool_purpose(name: &str) -> &'static str {
    match name {
        "ping" => "ICMP connectivity probes",
        "curl" => "Interface-bound public IP lookup fallback",
        "wget" => "HTTPS fallback probes",
        "ip" => "Routes and interface addresses",
        "timeout" => "Probe limits",
        "ss" => "Traffic Watch socket inventory",
        "iwgetid" => "Wi-Fi network name",
        "iw" => "Wireless interface details",
        "nmcli" => "NetworkManager integration",
        "getent" => "DNS lookup fallback",
        "ssh" => "Outgoing SSH connections",
        "sshd" => "Local SSH server controls",
        "ssh-keygen" => "SSH key management",
        "ssh-copy-id" => "Install public keys on remote devices",
        "qrencode" => "Optional SSH connection QR codes",
        "gpg" => "Optional encrypted SSH key backups",
        "wl-copy" => "Wayland clipboard",
        "xclip" => "X11 clipboard",
        "xsel" => "X11 clipboard (alternative)",
        "systemctl" => "SSH service management",
        "sudo" => "Privileged SSH service actions",
        "flatpak" => "Flatpak remote discovery",
        "pgrep" => "Process detection",
        "pkill" => "Cleanup helpers",
        _ => "",
    }
}

/// v0.9.61: the English side of `Texts::tool_note` — which app part needs
/// the tool and what it does with it.
fn english_tool_note(name: &str) -> &'static str {
    match name {
        "ping" => {
            "The dashboard and target management use it to measure whether a site or server is up."
        }
        "curl" => "The dashboard uses it to find the public IP through a bound interface.",
        "wget" => "The dashboard needs it for the HTTPS fallback probes.",
        "ip" => "The dashboard and Traffic Watch read routes and interface addresses through it.",
        "timeout" => "Dashboard scans and speed tests put time limits on their probes with it.",
        "ss" => "Traffic Watch reads each process's socket inventory through it.",
        "iwgetid" => "The dashboard reads the Wi-Fi network name through it.",
        "iw" => "The dashboard reads wireless interface details through it.",
        "nmcli" => "The dashboard asks NetworkManager about the connection through it.",
        "getent" => "The dashboard needs it as the DNS lookup fallback.",
        "ssh" => "The SSH page opens outgoing connections through it.",
        "sshd" => "The SSH page starts and stops the local server through it.",
        "ssh-keygen" => "The SSH page generates new keys through it.",
        "ssh-copy-id" => "The SSH page installs a public key on remote devices with it.",
        "qrencode" => "The SSH page renders connection QR codes with it.",
        "gpg" => "The SSH page takes encrypted key backups with it.",
        "wl-copy" => "Copying text to the Wayland clipboard goes through it.",
        "xclip" => "Copying text to the X11 clipboard goes through it.",
        "xsel" => "An xclip alternative for the X11 clipboard.",
        "systemctl" => "The SSH page manages the SSH service through it.",
        "sudo" => "The SSH page runs privileged server actions through it.",
        "flatpak" => "The Configs page discovers Flatpak remotes through it.",
        "pgrep" => "Traffic Watch and the cleaner find processes with it.",
        "pkill" => "The cleaner closes leftover processes with it.",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_parse_from_settings_codes() {
        assert_eq!(Language::from_code("en"), Language::En);
        assert_eq!(Language::from_code("fa"), Language::Fa);
        assert_eq!(Language::from_code("FA"), Language::Fa);
        assert_eq!(Language::from_code("farsi"), Language::Fa);
        assert_eq!(Language::from_code("de"), Language::En);
    }

    #[test]
    fn persian_flips_direction_and_font_stack() {
        assert_eq!(Language::Fa.dir(), "rtl");
        assert!(Language::Fa.is_rtl());
        assert_eq!(Language::En.dir(), "ltr");
        assert!(Language::Fa.font_stack("system").contains("Vazirmatn"));
        assert!(!Language::En.font_stack("system").contains("Vazirmatn"));
        // Bundled fonts are preferred for every Persian family choice.
        for family in ["system", "sans", "serif", "mono", "custom"] {
            if crate::platform::fonts::fonts_embedded() {
                assert!(
                    Language::Fa
                        .font_stack(family)
                        .contains(crate::platform::fonts::CUSTOM_FONT_FAMILY),
                    "Persian stack must prefer the bundled font for {family}"
                );
            }
        }
    }

    #[test]
    fn persian_digits_replace_arabic_numerals_everywhere() {
        let fa = texts(Language::Fa);
        assert_eq!(fa.digits("0123456789"), "۰۱۲۳۴۵۶۷۸۹");
        assert_eq!(fa.num(42), "۴۲");
        assert_eq!(fa.num(1234), "۱۲۳۴");
        assert_eq!(fa.digits("18:52:04"), "۱۸:۵۲:۰۴");
        assert_eq!(fa.percent(12.5), "۱۲٪");
        assert_eq!(fa.ms(23), "۲۳ میلی‌ثانیه");
        assert_eq!(fa.mbps(12.34), "۱۲٫۳۴ مگابیت بر ثانیه");
        // English is untouched.
        let en = texts(Language::En);
        assert_eq!(en.digits("0123456789"), "0123456789");
        assert_eq!(en.ms(23), "23 ms");
    }

    #[test]
    fn product_name_localizes_for_the_terminal_brand_rows() {
        // v0.9.16: the dashboard title bar, the About identity block and the
        // logo tree read the localized product name — the Persian interface
        // brands itself in Persian, not "Sakura NetScope".
        assert_eq!(texts(Language::En).product_name, "Sakura NetScope");
        assert_eq!(texts(Language::Fa).product_name, "ساکورا نت‌اسکوپ");
    }

    #[test]
    fn option_labels_are_localised_for_both_languages() {
        let fa = texts(Language::Fa);
        assert_eq!(fa.opt_font_system, "سیستمی");
        assert_eq!(fa.opt_normal, "معمولی");
        assert_eq!(fa.ui_scale_label, "مقیاس رابط");
        assert_eq!(fa.brand_name, "رصدگر شبکهٔ ساکورا");
        let en = texts(Language::En);
        assert_eq!(en.opt_font_system, "System");
        assert_eq!(en.opt_normal, "Normal");
        assert_eq!(en.ui_scale_label, "UI scale");
    }

    #[test]
    fn v0949_material_labels_and_v0954_waterfall_animation_labels_exist_in_both_languages() {
        // v0.9.49: the Material Style setting and its three options —
        // every string localised for both languages, "Aero"/"Aqua" riding
        // as product names. v0.9.54: the Transparency labels retired with
        // the slider (the material engine flies the fixed 50% now); the
        // animation-family picker's label and its three family options
        // join the battery. v0.9.62: the picker renamed BACKGROUND
        // ANIMATION and the Bubble family renamed OCEAN; the per-surface
        // rows renamed backdrops (a field report: "rename the waterfall
        // animations to something like background animations — and give
        // the content and sidebar waterfalls new names too").
        let en = texts(Language::En);
        assert_eq!(en.material_style_label, "Material style");
        assert_eq!(en.opt_material_default, "Default");
        assert_eq!(en.opt_material_aero, "Aero");
        assert_eq!(en.opt_material_aqua, "Aqua");
        assert_eq!(en.waterfall_animation_label, "Background animation");
        assert_eq!(en.opt_waterfall_flower, "Flower");
        assert_eq!(en.opt_waterfall_bubble, "Ocean");
        assert_eq!(en.opt_waterfall_blink, "Blink");
        assert_eq!(en.opt_waterfall_rain, "Rain");
        assert_eq!(en.opt_waterfall_snow, "Snow");
        assert_eq!(en.sidebar_waterfall_label, "Sidebar backdrop");
        assert_eq!(en.content_waterfall_label, "Content backdrop");
        let fa = texts(Language::Fa);
        assert_eq!(fa.material_style_label, "سبک متریال");
        assert_eq!(fa.opt_material_default, "پیش‌فرض");
        assert_eq!(fa.opt_material_aero, "آئرو");
        assert_eq!(fa.opt_material_aqua, "آکوا");
        assert_eq!(fa.waterfall_animation_label, "انیمیشنِ پس‌زمینه");
        assert_eq!(fa.opt_waterfall_flower, "گلبرگ");
        assert_eq!(fa.opt_waterfall_bubble, "اقیانوس");
        assert_eq!(fa.opt_waterfall_blink, "چشمک");
        assert_eq!(fa.opt_waterfall_rain, "باران");
        assert_eq!(fa.opt_waterfall_snow, "برف");
        assert_eq!(fa.sidebar_waterfall_label, "پس‌زمینهٔ سایدبار");
        assert_eq!(fa.content_waterfall_label, "پس‌زمینهٔ محتوا");
    }

    #[test]
    fn every_catalog_theme_has_a_persian_name() {
        let fa = texts(Language::Fa);
        for theme in crate::theme::catalog::themes() {
            let persian = fa.theme_name(theme.name);
            assert!(
                persian
                    .chars()
                    .any(|c| c as u32 >= 0x0600 && c as u32 <= 0x06FF),
                "theme {} needs a Persian name",
                theme.name
            );
        }
        let en = texts(Language::En);
        assert_eq!(en.theme_name("Hanakage"), "Hanakage");
    }

    #[test]
    fn ssh_and_route_states_translate_in_persian() {
        let fa = texts(Language::Fa);
        assert_eq!(fa.ssh_state("ACTIVE"), "فعال");
        assert_eq!(fa.ssh_boot_state("ENABLED"), "فعال در بوت");
        assert_eq!(fa.route_label("TUN"), "تونل");
        assert_eq!(fa.map_value("PROXY"), "پراکسی");
        assert!(fa.traffic_counts(0, 3, 2, 1, 0, 0, false).contains("۳"));
        assert!(fa.traffic_counts(4, 3, 2, 1, 0, 0, false).contains("{مستقیم"));
        assert!(fa.traffic_counts(0, 3, 2, 1, 0, 0, true).contains("مکث"));
        assert!(fa.ssh_confirm_description("start").contains("راه‌اندازی"));
        assert_eq!(
            fa.map_mirror_note("Scan complete: 12 endpoint(s) checked, 9 reachable."),
            "اسکن کامل شد: ۱۲ نقطه بررسی شد، ۹ در دسترس."
        );
        let en = texts(Language::En);
        assert_eq!(en.ssh_state("ACTIVE"), "ACTIVE");
        assert_eq!(en.route_label("TUN"), "TUN");
        // v0.9.91: the report's own title-line format — the ACTIVE filter
        // wears braces, the pairs join with ` ~ `, the pause word rides
        // the end.
        assert!(en.traffic_counts(2, 3, 2, 1, 0, 0, true).contains("{TUN ·"));
        assert!(en.traffic_counts(2, 3, 2, 1, 0, 0, true).ends_with("paused"));
        assert_eq!(
            en.traffic_counts(0, 364, 0, 0, 0, 363, false),
            "{ALL · 364} ~ PROXY · 0 ~ TUN · 0 ~ BYPASS · 0 ~ DIRECT · 363"
        );
    }

    #[test]
    fn data_bytes_scales_and_localises() {
        let fa = texts(Language::Fa);
        assert_eq!(fa.data_bytes(512), "۵۱۲ بایت");
        assert_eq!(fa.data_bytes(2048), "۲٫۰ کیلوبایت");
        assert_eq!(fa.data_bytes(5 * 1024 * 1024), "۵٫۰ مگابایت");
        assert!(fa.data_bytes(3 * 1024 * 1024 * 1024).contains("گیگابایت"));
        let en = texts(Language::En);
        assert_eq!(en.data_bytes(512), "512 B");
        assert_eq!(en.data_bytes(2048), "2.0 KB");
        assert_eq!(en.data_bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(en.data_bytes(3 * 1024 * 1024 * 1024), "3.00 GB");
    }

    #[test]
    fn process_category_labels_translate() {
        let fa = texts(Language::Fa);
        let en = texts(Language::En);
        use crate::services::procmeta::ProcessCategory;
        assert_eq!(fa.category_label(ProcessCategory::App), "اپ");
        assert_eq!(fa.category_label(ProcessCategory::Systemd), "systemd");
        assert_eq!(en.category_label(ProcessCategory::App), "app");
        assert_eq!(en.category_label(ProcessCategory::Kernel), "kernel");
    }

    #[test]
    fn tool_purposes_translate_in_persian() {
        let fa = texts(Language::Fa);
        assert_eq!(fa.tool_purpose("ping"), "بررسی اتصال ICMP");
        let en = texts(Language::En);
        assert_eq!(en.tool_purpose("ping"), "ICMP connectivity probes");
        // Unknown tools fall back to the English purpose.
        assert_eq!(en.tool_purpose("definitely-not-a-tool"), "");
    }

    #[test]
    fn v0961_tool_hover_card_names_the_need_and_the_importance() {
        let ping = crate::services::diagnostics::ToolStatus {
            name: "ping",
            installed: true,
            purpose: "ICMP connectivity probes",
            package: "iputils",
            group: crate::services::diagnostics::ToolGroup::Must,
        };
        let ss = crate::services::diagnostics::ToolStatus {
            name: "ss",
            installed: true,
            purpose: "Traffic Watch socket inventory",
            package: "iproute2",
            group: crate::services::diagnostics::ToolGroup::Optional,
        };
        // The Persian card: tool / use / importance / needing app part.
        let fa = texts(Language::Fa);
        let card = fa.tool_hover(&ping);
        assert_eq!(card.lines().count(), 4);
        assert!(card.contains("ابزار ping"));
        assert!(card.contains("کاربرد: بررسی اتصال ICMP"));
        assert!(card.contains("اهمیت: زیاد"));
        assert!(card.contains("داشبورد"));
        // The importance follows the requirement group.
        assert!(fa.tool_hover(&ss).contains("اهمیت: کم"));
        // The English card mirrors the same four lines.
        let en = texts(Language::En);
        let card = en.tool_hover(&ping);
        assert_eq!(card.lines().count(), 4);
        assert!(card.contains("Tool ping"));
        assert!(card.contains("Use: ICMP connectivity probes"));
        assert!(card.contains("Importance: High"));
        assert!(card.contains("dashboard"));
        assert!(en.tool_hover(&ss).contains("Importance: Low"));
    }

    #[test]
    fn known_service_values_are_translated_in_persian() {
        let fa = texts(Language::Fa);
        assert_eq!(fa.map_value("Not detected"), "پیدا نشد");
        assert_eq!(fa.map_value("Reachable"), "در دسترس");
        assert_eq!(fa.map_value("Ethernet"), "اترنت");
        // Unknown values pass through untouched.
        assert_eq!(fa.map_value("1.1.1.1"), "1.1.1.1");
        let en = texts(Language::En);
        assert_eq!(en.map_value("Not detected"), "Not detected");
    }

    #[test]
    fn composed_strings_follow_the_language() {
        let fa = texts(Language::Fa);
        assert!(fa.paused_note("۴۰ ثانیه پیش", "18:52:04").contains("متوقف"));
        assert!(fa.responding_count(2, 5).contains("پاسخگو"));
        let en = texts(Language::En);
        assert!(en.paused_note("40 sec ago", "18:52:04").contains("paused"));
        assert!(en.responding_count(2, 5).contains("responding"));
    }

    #[test]
    fn shortcut_descriptions_exist_in_both_languages() {
        use crate::shortcuts::ShortcutAction;
        for action in [
            ShortcutAction::OpenSettings,
            ShortcutAction::TogglePause,
            ShortcutAction::RefreshData,
            ShortcutAction::Escape,
            ShortcutAction::ListUp,
            ShortcutAction::CopyRowAddress,
            ShortcutAction::OpenRowMenu,
            ShortcutAction::ToggleLanguage,
        ] {
            assert!(!texts(Language::En).shortcut_description(&action).is_empty());
            assert!(!texts(Language::Fa).shortcut_description(&action).is_empty());
        }
    }

    #[test]
    fn physical_key_glyphs_follow_the_language_key_caps() {
        // v0.5.3: the same physical code renders the glyph printed on that
        // key for the active layout — QWERTY letters in English, ISIRI 9147
        // base-layer letters in Persian.
        assert_eq!(physical_key_glyph("KeyF", Language::En), "F");
        assert_eq!(physical_key_glyph("KeyF", Language::Fa), "ب");
        assert_eq!(physical_key_glyph("KeyL", Language::En), "L");
        assert_eq!(physical_key_glyph("KeyL", Language::Fa), "م");
        assert_eq!(physical_key_glyph("KeyD", Language::En), "D");
        assert_eq!(physical_key_glyph("KeyD", Language::Fa), "ی");
        assert_eq!(physical_key_glyph("Comma", Language::En), ",");
        assert_eq!(physical_key_glyph("Comma", Language::Fa), "و");
        // Digits localise.
        assert_eq!(physical_key_glyph("Digit3", Language::En), "3");
        assert_eq!(physical_key_glyph("Digit3", Language::Fa), "۳");
        // Arrows and function keys are universal.
        assert_eq!(physical_key_glyph("ArrowLeft", Language::Fa), "←");
        assert_eq!(physical_key_glyph("F5", Language::Fa), "F5");
        assert_eq!(physical_key_glyph("Enter", Language::En), "Enter");
        // Unknown codes pass through.
        assert_eq!(
            physical_key_glyph("AudioVolumeUp", Language::En),
            "AudioVolumeUp"
        );
    }

    #[test]
    fn install_flow_copy_exists_in_both_languages() {
        let en = texts(Language::En);
        let fa = texts(Language::Fa);
        assert!(!en.open_install.is_empty() && !fa.open_install.is_empty());
        assert!(!en.install_option_home.is_empty() && !fa.install_option_home.is_empty());
        assert!(!en.install_option_entry.is_empty() && !fa.install_option_entry.is_empty());
        assert!(!en.install_option_desktop.is_empty() && !fa.install_option_desktop.is_empty());
        // v0.9.22: the Add-to-PATH checkbox and its uninstall counterpart.
        assert!(!en.install_option_path.is_empty() && !fa.install_option_path.is_empty());
        assert!(
            !en.uninstall_item_path_command.is_empty()
                && !fa.uninstall_item_path_command.is_empty()
        );
        assert_eq!(
            en.cleanup_item_label("path-command"),
            en.uninstall_item_path_command
        );
        assert_eq!(
            fa.cleanup_item_label("path-command"),
            fa.uninstall_item_path_command
        );
        assert!(
            !en.uninstall_item_desktop_shortcut.is_empty()
                && !fa.uninstall_item_desktop_shortcut.is_empty()
        );
        assert!(!en.uninstall_item_home_copy.is_empty() && !fa.uninstall_item_home_copy.is_empty());
        assert_eq!(
            en.cleanup_item_label("home-copy"),
            en.uninstall_item_home_copy
        );
        assert_eq!(
            fa.cleanup_item_label("home-copy"),
            fa.uninstall_item_home_copy
        );
        assert_eq!(
            en.cleanup_item_label("desktop-shortcut"),
            en.uninstall_item_desktop_shortcut
        );
        assert_eq!(
            en.install_done_note("/home/u/Applications", false),
            "Installed to /home/u/Applications"
        );
        assert_eq!(
            fa.install_done_note("/home/u/Applications", false),
            "در /home/u/Applications نصب شد"
        );
        // v0.9.71: the tidy-up line rides the note only when the running
        // copy really went to the trash.
        assert_eq!(
            en.install_done_note("/home/u/Applications", true),
            "Installed to /home/u/Applications · the running copy went to the trash"
        );
        assert_eq!(
            fa.install_done_note("/home/u/Applications", true),
            "در /home/u/Applications نصب شد · نسخهٔ در حال اجرا به سطل زباله رفت"
        );
    }

    /// v0.9.71: the install dialog's second bloom — the sections, the file
    /// picker option, the tidy-up checkbox and the scheduled-check
    /// dropdown's five rungs, all present and honest in both languages.
    #[test]
    fn install_dialog_second_bloom_copy_exists_in_both_languages() {
        let en = texts(Language::En);
        let fa = texts(Language::Fa);
        for texts in [en, fa] {
            assert!(!texts.install_subtitle.is_empty());
            assert!(!texts.install_section_location.is_empty());
            assert!(!texts.install_section_integration.is_empty());
            assert!(!texts.install_section_updates.is_empty());
            assert!(!texts.install_choose_folder.is_empty());
            assert!(!texts.install_option_trash_source.is_empty());
            assert!(!texts.update_interval_label.is_empty());
            assert!(!texts.update_interval_caption.is_empty());
            assert!(!texts.update_interval_never.is_empty());
            assert!(!texts.update_interval_every_day.is_empty());
            assert!(!texts.update_interval_every_days.is_empty());
            // The template really carries its placeholder.
            assert!(texts.update_interval_every_days.contains("{days}"));
        }
        // The five rungs read as five distinct choices.
        for texts in [en, fa] {
            let rungs: Vec<String> = [0, 1, 3, 5, 7]
                .into_iter()
                .map(|days| texts.update_interval_option(days))
                .collect();
            let mut unique = rungs.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), rungs.len(), "the five rungs must differ");
        }
        assert_eq!(en.update_interval_option(0), "Never");
        assert_eq!(en.update_interval_option(1), "Every day");
        assert_eq!(en.update_interval_option(3), "Every 3 days");
        assert_eq!(fa.update_interval_option(0), "هیچ‌وقت");
        assert_eq!(fa.update_interval_option(1), "هر روز");
        // Persian digits localise: «هر ۳ روز».
        assert_eq!(fa.update_interval_option(3), "هر ۳ روز");
        assert_eq!(fa.update_interval_option(7), "هر ۷ روز");
    }

    #[test]
    fn update_center_copy_exists_in_both_languages() {
        let en = texts(Language::En);
        let fa = texts(Language::Fa);
        for texts in [en, fa] {
            assert!(!texts.about_button_installed.is_empty());
            assert!(!texts.about_button_update.is_empty());
            assert!(!texts.update_check_title.is_empty());
            assert!(!texts.update_check_looking.is_empty());
            assert!(!texts.update_available_headline.is_empty());
            assert!(!texts.update_check_uptodate.is_empty());
            assert!(!texts.update_check_no_releases.is_empty());
            assert!(!texts.update_check_failed.is_empty());
            assert!(!texts.update_remote_notes_heading.is_empty());
            assert!(!texts.update_download_busy.is_empty());
            assert!(!texts.update_install_busy.is_empty());
            assert!(!texts.update_check_source.is_empty());
            assert!(!texts.update_notes().is_empty());
        }
        // The two button faces are distinct in both languages (three states
        // the user can tell apart at a glance).
        assert_ne!(en.open_install, en.about_button_installed);
        assert_ne!(en.about_button_installed, en.about_button_update);
        assert_ne!(fa.open_install, fa.about_button_installed);
        assert_ne!(fa.about_button_installed, fa.about_button_update);
        // The three compose helpers carry the versions they were given.
        assert!(en.update_available_version("0.9.71").contains("0.9.71"));
        assert!(fa.update_available_version("0.9.71").contains('۷'));
        assert!(
            en.update_remote_offer("0.9.70", "0.9.71")
                .contains("0.9.71")
        );
        assert!(
            fa.update_remote_offer("0.9.70", "0.9.71")
                .contains("۰.۹.۷۱")
        );
        // The progress line localises digits and honours the unknown total.
        assert_eq!(
            en.update_progress_note(2 * 1_048_576, Some(4 * 1_048_576)),
            "2.0 of 4.0 MB"
        );
        assert!(fa.update_progress_note(1_048_576, None).contains("۱"));
    }

    #[test]
    fn the_local_offer_cuts_its_notes_from_the_bundled_changelog() {
        // v0.9.74: the popup's patch list is the REAL changelog — every
        // version between the old install and this build, from the file
        // embedded at compile time. The first line names THIS version in
        // localised digits; an empty range falls back to the static list.
        let current = env!("CARGO_PKG_VERSION");
        let en = texts(Language::En);
        let fa = texts(Language::Fa);
        let en_notes = en.update_notes_between("0.0.1", current);
        assert!(!en_notes.is_empty());
        assert!(en_notes[0].starts_with(&format!("{current} — ")));
        assert!(en_notes.iter().all(|line| line.chars().count() <= 221));
        // Persian: the version digits localise on every line they touch.
        let fa_notes = fa.update_notes_between("0.0.1", current);
        assert_eq!(fa_notes.len(), en_notes.len());
        assert!(
            fa_notes[0].contains('۰') || fa_notes[0].contains('۱') || fa_notes[0].contains('۹')
        );
        assert!(!fa_notes.iter().any(|line| line.contains("0.9.")));
        // A range with nothing in range keeps the honest static fallback.
        assert_eq!(
            en.update_notes_between("9.9.9", "9.9.10"),
            en.update_notes()
        );
        // The done note names the trashed running copy only when it happened.
        let without = en.update_done_note(
            "0.9.70",
            "0.9.71",
            "/home/x/Applications/a.AppImage",
            true,
            false,
            false,
        );
        assert!(!without.contains("running copy"));
        let with = en.update_done_note(
            "0.9.70",
            "0.9.71",
            "/home/x/Applications/a.AppImage",
            true,
            false,
            true,
        );
        assert!(with.contains("the running copy was moved to the trash too"));
        let fa_with = fa.update_done_note(
            "0.9.70",
            "0.9.71",
            "/home/x/Applications/a.AppImage",
            false,
            false,
            true,
        );
        assert!(fa_with.contains("نسخهٔ در حال اجرا هم به سطل زباله رفت"));
    }

    #[test]
    fn prefix_search_copy_exists_in_both_languages() {
        let en = texts(Language::En);
        let fa = texts(Language::Fa);
        for texts in [en, fa] {
            assert!(!texts.prefix_island.is_empty());
            assert!(!texts.prefix_placeholder.is_empty());
            assert!(!texts.prefix_save.is_empty());
            assert!(!texts.prefix_saved.is_empty());
            assert!(!texts.prefix_remove.is_empty());
            assert!(!texts.prefix_results_title.is_empty());
            assert!(!texts.prefix_no_matches.is_empty());
            assert!(!texts.prefix_matching.is_empty());
        }
    }

    #[test]
    fn glossary_has_the_same_entries_in_both_languages() {
        assert_eq!(EN.glossary.len(), FA.glossary.len());
        assert_eq!(EN.glossary.len(), 24);
        for (en, fa) in EN.glossary.iter().zip(FA.glossary.iter()) {
            assert_eq!(en.0, fa.0, "glossary terms must stay aligned");
        }
    }
}
