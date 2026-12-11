use chrono::Local;
use sakura_netscope_core::{
    model::{
        ConnectionState, ProbeResult, ProbeStatus, ProviderGroup, Region, ScanSnapshot, Settings,
        provider::{default_providers, parse_custom_providers},
    },
    theme::{Appearance, catalog::themes, resolve_theme},
};
use std::collections::HashMap;

#[test]
fn canonical_catalogue_contains_twenty_four_unique_themes() {
    let catalogue = themes();
    assert_eq!(catalogue.len(), 24);
    let mut slugs = catalogue.iter().map(|theme| theme.slug).collect::<Vec<_>>();
    slugs.sort_unstable();
    slugs.dedup();
    assert_eq!(slugs.len(), catalogue.len());
}
#[test]
fn all_theme_roles_resolve_in_both_appearances() {
    for theme in themes() {
        for appearance in [Appearance::Dark, Appearance::Light] {
            let tokens = resolve_theme(theme.slug, appearance);
            assert!(!tokens.primary.is_empty());
            assert!(!tokens.secondary.is_empty());
            assert!(!tokens.label.is_empty());
            assert!(!tokens.ok.is_empty());
            assert!(!tokens.warn.is_empty());
            assert!(!tokens.error.is_empty());
            assert!(!tokens.muted.is_empty());
            assert!(!tokens.trunk.is_empty());
            assert!(!tokens.button_text.is_empty());
        }
    }
}
#[test]
fn source_provider_catalogue_has_expected_region_group_counts() {
    let providers = default_providers();
    let count = |region, group| {
        providers
            .iter()
            .filter(|item| item.region == region && item.group == group)
            .count()
    };
    assert_eq!(count(Region::Global, ProviderGroup::Providers), 10);
    assert_eq!(count(Region::Global, ProviderGroup::Sites), 10);
    assert_eq!(count(Region::Inside, ProviderGroup::Providers), 10);
    assert_eq!(count(Region::Inside, ProviderGroup::Sites), 10);
    assert_eq!(count(Region::Global, ProviderGroup::Mirrors), 6);
    // v0.3.5: Arvan Cloud added so the local mirror island balances the global one.
    assert_eq!(count(Region::Inside, ProviderGroup::Mirrors), 6);
}
#[test]
fn custom_provider_config_is_scoped_to_its_declared_group() {
    let custom =
        parse_custom_providers("[global]\nCustom route|example.net|https|Owner endpoint\n");
    assert_eq!(custom.len(), 1);
    assert_eq!(custom[0].region, Region::Global);
    assert_eq!(custom[0].group, ProviderGroup::Providers);
    assert_eq!(custom[0].host, "example.net");
}
#[test]
fn settings_validation_keeps_values_inside_resource_limits() {
    let mut settings = Settings::default();
    settings.interval_secs = 0;
    settings.max_parallel_probes = 99;
    settings.ip_refresh_interval_secs = 1;
    settings.appearance = "sepia".into();
    settings.validate();
    assert_eq!(settings.interval_secs, 2);
    assert_eq!(settings.max_parallel_probes, 12);
    assert_eq!(settings.ip_refresh_interval_secs, 10);
    assert_eq!(settings.appearance, "dark");
}
#[test]
fn mirror_only_results_do_not_create_a_global_connection_verdict() {
    let providers = default_providers();
    let mirror = providers
        .iter()
        .find(|item| item.group == ProviderGroup::Mirrors && item.region == Region::Global)
        .unwrap();
    let mut snapshot = ScanSnapshot::default();
    snapshot.results = HashMap::from([(
        mirror.id.clone(),
        ProbeResult {
            provider_id: mirror.id.clone(),
            status: ProbeStatus::Up,
            latency_ms: Some(5),
            checks: Vec::new(),
            completed_at: Local::now(),
        },
    )]);
    assert_eq!(snapshot.overall_state(&providers), ConnectionState::Unknown);
}
#[test]
fn disabled_scan_groups_are_removed_from_live_snapshot_and_history() {
    let providers = default_providers();
    let provider = providers
        .iter()
        .find(|item| item.region == Region::Global && item.group == ProviderGroup::Providers)
        .unwrap();
    let mut snapshot = ScanSnapshot::default();
    snapshot.results.insert(
        provider.id.clone(),
        ProbeResult {
            provider_id: provider.id.clone(),
            status: ProbeStatus::Up,
            latency_ms: Some(8),
            checks: Vec::new(),
            completed_at: Local::now(),
        },
    );
    snapshot
        .history
        .entry(provider.id.clone())
        .or_default()
        .push_back(ProbeStatus::Up);
    let mut settings = Settings::default();
    settings.scan_global_providers = false;
    snapshot.retain_enabled(&providers, &settings);
    assert!(!snapshot.results.contains_key(&provider.id));
    assert!(!snapshot.history.contains_key(&provider.id));
}
#[test]
fn mirror_success_does_not_override_a_sampled_disconnected_internet() {
    let providers = default_providers();
    let global = providers
        .iter()
        .find(|item| item.region == Region::Global && item.group == ProviderGroup::Providers)
        .unwrap();
    let mirror = providers
        .iter()
        .find(|item| item.region == Region::Global && item.group == ProviderGroup::Mirrors)
        .unwrap();
    let mut snapshot = ScanSnapshot::default();
    for provider in [global, mirror] {
        snapshot.results.insert(
            provider.id.clone(),
            ProbeResult {
                provider_id: provider.id.clone(),
                status: if provider.group == ProviderGroup::Mirrors {
                    ProbeStatus::Up
                } else {
                    ProbeStatus::Down
                },
                latency_ms: None,
                checks: Vec::new(),
                completed_at: Local::now(),
            },
        );
    }
    assert_eq!(
        snapshot.overall_state(&providers),
        ConnectionState::Disconnected
    );
}
#[test]
fn canonical_app_version_matches_cargo_manifest() {
    let manifest: toml::Value = toml::from_str(include_str!("../../../Cargo.toml")).unwrap();
    let manifest_version = manifest["workspace"]["package"]["version"]
        .as_str()
        .unwrap();
    assert_eq!(manifest_version, env!("CARGO_PKG_VERSION"));
}
#[test]
fn light_theme_keeps_canvas_and_major_islands_seamless_but_allows_elevation() {
    for theme in themes() {
        let tokens = resolve_theme(theme.slug, Appearance::Light);
        assert_eq!(tokens.canvas, tokens.island, "{}", theme.slug);
        assert_ne!(
            tokens.canvas, tokens.input,
            "input needs a distinct surface: {}",
            theme.slug
        );
        assert_ne!(
            tokens.canvas, tokens.selected,
            "selection needs a distinct surface: {}",
            theme.slug
        );
    }
}
#[test]
fn dark_theme_uses_palette_tinted_surfaces_and_neutral_window_chrome() {
    for theme in themes() {
        let tokens = resolve_theme(theme.slug, Appearance::Dark);
        assert_ne!(
            tokens.canvas, "#1A1820",
            "canvas must be palette tinted: {}",
            theme.slug
        );
        assert_ne!(
            tokens.island, tokens.canvas,
            "Dark islands should have restrained elevation: {}",
            theme.slug
        );
        assert_eq!(
            tokens.window_chrome_background,
            resolve_theme("hanakage", Appearance::Dark).window_chrome_background
        );
    }
}
#[cfg(target_os = "linux")]
#[test]
fn linux_uses_sakura_controls_by_default_on_wayland_and_x11() {
    assert!(sakura_netscope_core::platform::custom_window_controls_supported());
    let settings = Settings::default();
    assert!(settings.custom_window_controls);
    // v0.9.51: the default family is the sakura ✿ look, renamed to
    // "normal" (the three-family re-cut: normal / classic / traffic).
    assert_eq!(settings.window_control_style, "normal");
}
#[test]
fn window_chrome_tokens_are_neutral_across_themes_and_appearances() {
    for appearance in [Appearance::Dark, Appearance::Light] {
        let base = resolve_theme("violet-purple", appearance);
        for theme in themes() {
            let tokens = resolve_theme(theme.slug, appearance);
            assert_eq!(
                tokens.window_chrome_background,
                base.window_chrome_background
            );
            assert_eq!(tokens.window_chrome_text, base.window_chrome_text);
            assert_eq!(tokens.window_chrome_border, base.window_chrome_border);
        }
    }
}
#[test]
fn the_builtin_chrome_is_always_on_and_cannot_be_disabled_anymore() {
    // v0.9.34: the always-built-in chrome policy — the user toggle retired
    // with its Settings rows, so validation keeps the built-in controls on
    // wherever the platform can host them (the stored preference, whatever
    // it says, cannot turn them off anymore).
    let mut user_preference = Settings::default();
    assert!(user_preference.custom_window_controls);
    user_preference.custom_window_controls = false;
    user_preference.validate();
    if sakura_netscope_core::platform::custom_window_controls_supported() {
        assert!(user_preference.custom_window_controls);
        assert!(!user_preference.use_native_title_bars);
    } else {
        assert!(!user_preference.custom_window_controls);
        assert!(user_preference.use_native_title_bars);
    }
}
#[cfg(target_os = "macos")]
#[test]
fn macos_keeps_native_frame_until_native_resize_adapter_exists() {
    assert!(!sakura_netscope_core::platform::custom_window_controls_supported());
    assert!(
        Settings::default().custom_window_controls,
        "preference remains enabled by default for future adapter support"
    );
}
