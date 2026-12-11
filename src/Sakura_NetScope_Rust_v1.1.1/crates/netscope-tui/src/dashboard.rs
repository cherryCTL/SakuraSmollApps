//! The dashboard composition — an exact Rust port of the reference's
//! `build_main`, `build_panel`, `provider_rows`, `build_mirror_box` and
//! `compose_frame`.
//!
//! Layout thresholds follow the RA-007 reference values (Blueprint §22.5):
//! the `40 × 10` minimum, the compact single-box mode below 14 rows, the
//! 98-column side-by-side panels/mirrors layout, and the SITES separator
//! inside each provider list.
//!
//! v0.9.7: the side Hints Island is retired; the persistent shortcut footer
//! at the very bottom of the screen took its place. v0.9.8→v0.9.88: that
//! footer is exactly TWO rows on every screen — the dashboard's own
//! contextual controls row at the BOTTOM under the shared GLOBAL-SHORTCUTS
//! island that OPENS the frame at the top (`1 dashboard · 2 mirrors · … ·
//! 8 about · CTRL + f find`, generated from the same page registry the GUI
//! sidebar digits use; v0.9.88: the find chord rides the END and the names
//! abbreviate at small widths), both in the same uniform muted gray.
//! v0.9.83: the panels STRETCH — the content page and the islands own the
//! whole screen, the shortcut area keeps its rows.
//!
//! v0.9.84: the TUI joins the GUI's TARGET CATALOG — the two REGION panels
//! (GLOBAL/INSIDE, providers.conf rows) became the GUI's FOUR preset
//! islands: International network · Local network · International sites ·
//! Local sites, each showing its selected PREFIX's items and each carrying
//! its own verdict. Wide terminals lay them out 2×2 (networks above, sites
//! below); narrow ones stack all four. `[` / `]` cycle the focused panel's
//! prefix (the terminal face of the GUI island's dropdown), and the
//! prefix's name rides the panel title beside the group name.

use crate::art::{build_forest, colorize_art, tree_big, tree_small};
use crate::glyphs::Glyphs;
use crate::line::{Ln, box_bottom, box_mid, box_row, box_top, clr_for, kv, make_bar, pct_text};
use crate::metrics::{
    CategorySummary, ProviderMetrics, group_summary, internet_state, provider_metrics,
};
use crate::theme::TuiTheme;
use ratatui::style::Style;
use sakura_netscope_core::i18n::Texts;
use sakura_netscope_core::model::{
    Provider, ProviderGroup, Region, ScanSnapshot, Settings, TargetCatalog, TargetGroup,
};
use sakura_netscope_core::services::environment::EnvironmentSnapshot;

/// The compact dashboard control set. v0.9.6: every page destination is
/// reached through the shared cross-frontend chords (`Ctrl+1…Ctrl+9`, the
/// off-sidebar `Ctrl+Shift+D/G/S` rows, `Ctrl+F`, `Ctrl+,`, `Ctrl+0`), so the
/// legacy bare-letter navigation aliases (`w`/`h`/`v`/`t`/`d`/`s`) are
/// retired with the Hints Island that documented them. What remains are the
/// renderer-local, non-mnemonic dashboard controls: selection, panel focus,
/// Enter details, the reference's Space pause, the `+`/`-` interval keys,
/// `p` privacy and the sanctioned `q`/`Q` quick-quit alias of `Ctrl+Q`
/// (Blueprint §9.3/§22.7).

/// Dashboard actions dispatched from the dashboard control set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DashboardAction {
    Quit,
    Focus,
    SelectUp,
    SelectDown,
    Details,
    Pause,
    IntervalUp,
    IntervalDown,
    Privacy,
    /// v0.9.84: cycle the FOCUSED panel's prefix backwards — the terminal
    /// face of the GUI island's prefix dropdown.
    PrevPrefix,
    /// v0.9.84: cycle the FOCUSED panel's prefix forwards.
    NextPrefix,
}

/// Resolve a pressed key into a dashboard control action.
pub fn dashboard_key_action(key: &crate::term::TuiKey) -> Option<DashboardAction> {
    match key {
        // The sanctioned terminal-only quick-quit alias of Ctrl+Q.
        crate::term::TuiKey::Char('q') | crate::term::TuiKey::Char('Q') => {
            Some(DashboardAction::Quit)
        }
        crate::term::TuiKey::Up => Some(DashboardAction::SelectUp),
        crate::term::TuiKey::Down => Some(DashboardAction::SelectDown),
        crate::term::TuiKey::Enter => Some(DashboardAction::Details),
        // Tab and the horizontal arrows keep the reference's panel focus.
        crate::term::TuiKey::Tab
        | crate::term::TuiKey::BackTab
        | crate::term::TuiKey::Left
        | crate::term::TuiKey::Right => Some(DashboardAction::Focus),
        crate::term::TuiKey::Space => Some(DashboardAction::Pause),
        crate::term::TuiKey::Char('+') | crate::term::TuiKey::Char('=') => {
            Some(DashboardAction::IntervalUp)
        }
        crate::term::TuiKey::Char('-') | crate::term::TuiKey::Char('_') => {
            Some(DashboardAction::IntervalDown)
        }
        // v0.9.84: the preset ring — `[` walks backwards through the
        // focused island's prefixes, `]` forwards.
        crate::term::TuiKey::Char('[') => Some(DashboardAction::PrevPrefix),
        crate::term::TuiKey::Char(']') => Some(DashboardAction::NextPrefix),
        // The reference's privacy grove toggle — the only remaining route to
        // the privacy view from the dashboard.
        crate::term::TuiKey::Char('p') | crate::term::TuiKey::Char('P') => {
            Some(DashboardAction::Privacy)
        }
        _ => None,
    }
}

/// v0.9.84: the four preset panels in focus/selection order — the GUI's
/// dashboard island order (networks first, then sites).
pub const PANEL_ORDER: [TargetGroup; 4] = [
    TargetGroup::GlobalNetwork,
    TargetGroup::LocalNetwork,
    TargetGroup::GlobalSites,
    TargetGroup::LocalSites,
];

/// v0.9.84: the panel index of one target group in [`PANEL_ORDER`].
pub fn panel_index(group: TargetGroup) -> usize {
    PANEL_ORDER
        .iter()
        .position(|panel| *panel == group)
        .unwrap_or(0)
}

/// v0.9.84: the localized island title for one target group — the same
/// captions the GUI's four dashboard islands wear.
fn group_title(group: TargetGroup, t: &Texts) -> &'static str {
    match group {
        TargetGroup::GlobalNetwork => t.international_network,
        TargetGroup::LocalNetwork => t.local_network,
        TargetGroup::GlobalSites => t.international_sites,
        TargetGroup::LocalSites => t.local_sites,
    }
}

/// v0.9.84: the selected prefix's display name for one group — the TUI
/// shows the stored (English) name; country presets carry their English
/// names from the seed, so this is the dropdown's own caption.
fn prefix_name(catalog: &TargetCatalog, group: TargetGroup) -> String {
    catalog
        .selected_prefix(group)
        .map(|prefix| prefix.name.clone())
        .unwrap_or_default()
}

/// Everything the dashboard needs to render.
pub struct Dashboard<'a> {
    pub settings: &'a Settings,
    pub providers: &'a [Provider],
    /// v0.9.84: the shared target catalog — the four panels' prefixes and
    /// the GUI's own `target_prefixes.json`.
    pub catalog: &'a TargetCatalog,
    pub snapshot: &'a ScanSnapshot,
    pub environment: &'a EnvironmentSnapshot,
    pub theme: &'a TuiTheme,
    pub glyphs: &'a Glyphs,
    pub privacy: bool,
    pub paused: bool,
    /// v0.9.84: the focused panel (0..3) — an index into [`PANEL_ORDER`].
    pub focus: usize,
    /// v0.9.84: one selection per panel.
    pub sel: [usize; 4],
    pub scroll: [usize; 4],
    pub cols: usize,
    pub rows: usize,
    /// Refresh interval for the title (seconds).
    pub interval: u64,
    /// v0.9.13: the shared UI texts — the dashboard localizes through the
    /// same catalogue the GUI reads.
    pub texts: &'a Texts,
}

/// v0.9.13: the display form of one internal metric code (the codes stay
/// English so `clr_for` and the metrics projections never drift apart).
pub(crate) fn state_word(code: &str, t: &Texts) -> String {
    match code {
        "UP" => t.status_up.into(),
        "DEGRADED" => t.status_degraded.into(),
        "DOWN" => t.status_down.into(),
        "INACTIVE" => t.tui_inactive.into(),
        "PENDING" => t.tui_pending.into(),
        "WARMING UP" => t.tui_warming.into(),
        // The shared catalogue words are sentence-case for the GUI; the
        // terminal has always shown these verdicts uppercase (and Persian
        // has no case, so to_uppercase is a no-op there).
        "CONNECTED" => t.connected.to_uppercase(),
        "LOCAL ONLY" => t.tui_local_only.into(),
        "DISCONNECTED" => t.offline.to_uppercase(),
        "UNKNOWN" | "N/A" => t.tui_unknown.into(),
        "EXCELLENT" => t.tui_excellent.into(),
        "GOOD" => t.tui_good.into(),
        "DECENT" => t.tui_decent.into(),
        "USABLE" => t.tui_usable.into(),
        "POOR" => t.tui_poor.into(),
        "AWFUL" => t.tui_awful.into(),
        other => other.to_string(),
    }
}

impl<'a> Dashboard<'a> {
    /// The full dashboard frame. `None` rows are the "too small" message.
    pub fn compose(&self) -> Vec<Ln> {
        compose_frame(self)
    }

    /// v0.9.84: one panel's item list — the group's providers straight from
    /// the catalog-built provider list. Mirrors never join a panel; they
    /// render in their own boxes below, exactly like the reference's
    /// LIST0/LIST1 versus LIST2/LIST3.
    fn group_list(&self, group: TargetGroup) -> Vec<&Provider> {
        self.providers
            .iter()
            .filter(|provider| {
                provider.region == group.region() && provider.group == group.provider_group()
            })
            .collect()
    }

    fn summary(&self, group: TargetGroup) -> CategorySummary {
        group_summary(group, self.providers, self.snapshot, self.settings)
    }

    /// True when the environment snapshot has real data yet.
    fn env_valid(&self) -> bool {
        self.environment.sampled_at.is_some()
    }
}

// ── The main box ────────────────────────────────────────────────────────────

/// `location` + egress display, v0.9.88: the egress rows show ONLY the
/// city the address sits in — «فقط بیا اون بخش tehran iran یا شهری که هست
/// رو نشون بده» — the full address text (a long IPv6 is 39 characters)
/// made the row unreadably long. The address itself stays the FALLBACK
/// when no location is known, so a failed lookup still leaves the row
/// with a value (the v0.9.86 anti-flip rule keeps what it can).
/// Privacy mode hides the whole value like the GUI's env tiles.
fn ip_display(dashboard: &Dashboard, ip: &str, location: &str, t: &Texts) -> String {
    if dashboard.privacy {
        return t.value_hidden_privacy.to_string();
    }
    let location_known = !location.is_empty()
        && location != "-"
        && !location.eq_ignore_ascii_case("unknown location");
    if location_known {
        return location.to_string();
    }
    let ip_known = !ip.is_empty() && ip != "-" && ip != "--";
    if ip_known {
        return ip.to_string();
    }
    t.tui_unknown.into()
}

/// The panel title for the main box: blossom · state · interval · update.
/// v0.9.89: the title names the ISLAND the GUI gives this block —
/// «اسمشو توی gui نگاه کن ببین جزیره اش چه اسمیه همونو بزار» — the
/// dashboard's environment block is the GUI's `Network environment`
/// island, so the word the user reads is the same in both frontends
/// (the product name keeps its place on the About page's brand line).
fn main_title(dashboard: &Dashboard, theme: &TuiTheme, g: &Glyphs) -> Ln {
    let t = dashboard.texts;
    let state = if dashboard.paused {
        Ln::styled(t.tui_paused, Style::new().fg(theme.yellow))
    } else {
        Ln::styled(t.tui_active, Style::new().fg(theme.green))
    };
    let updated = dashboard
        .snapshot
        .completed_at
        .map(|at| t.tui_updated.replace("{}", &t.num(at.format("%H:%M:%S"))))
        .unwrap_or_else(|| t.tui_not_updated_yet.into());
    let mut title = Ln::new();
    title.push(format!("{} {}", g.blossom, t.network_environment), Style::new());
    title.push(format!(" {} ", g.dot), Style::new().fg(theme.gray));
    title.push_ln(&state);
    title.push(format!(" {} ", g.dot), Style::new().fg(theme.gray));
    title.push(
        t.tui_every_sec.replace("{}", &t.num(dashboard.interval)),
        Style::new(),
    );
    title.push(format!(" {} ", g.dot), Style::new().fg(theme.gray));
    title.push(updated, Style::new().fg(theme.cyan));
    let width = dashboard.cols;
    if title.width() + 5 > width {
        // Compact title without the "UPDATED" word.
        let mut compact = Ln::new();
        compact.push(format!("{} {}", g.blossom, t.network_environment), Style::new());
        compact.push(format!(" {} ", g.dot), Style::new().fg(theme.gray));
        compact.push_ln(&state);
        compact.push(format!(" {} ", g.dot), Style::new().fg(theme.gray));
        compact.push(
            t.tui_every_sec.replace("{}", &t.num(dashboard.interval)),
            Style::new(),
        );
        compact.push(format!(" {} ", g.dot), Style::new().fg(theme.gray));
        compact.push(
            dashboard
                .snapshot
                .completed_at
                .map(|at| t.num(at.format("%H:%M:%S")))
                .unwrap_or_else(|| t.tui_not_updated_yet.into()),
            Style::new().fg(theme.cyan),
        );
        return compact;
    }
    title
}

/// The CONNECTION column (left) — environment rows, ported row by row.
fn connection_rows(dashboard: &Dashboard) -> Vec<Ln> {
    let theme = dashboard.theme;
    let g = dashboard.glyphs;
    let env = dashboard.environment;
    let mut rows: Vec<Ln> = Vec::new();

    let t = dashboard.texts;
    // Internet verdict.
    let (label, state) =
        internet_state(dashboard.providers, dashboard.snapshot, dashboard.settings);
    let label = state_word(label, t);
    rows.push(kv(state, &t.tui_internet, &label, theme, g));

    if dashboard.env_valid() {
        let network_known = !env.network_type.is_empty() && env.network_type != "UNKNOWN";
        let network_value = if network_known {
            t.map_value(env.network_type.as_str())
        } else {
            t.tui_unknown.to_string()
        };
        rows.push(kv(
            if network_known { "ok" } else { "unk" },
            &t.tui_network,
            &network_value,
            theme,
            g,
        ));
        let is_wifi = env.network_type.eq_ignore_ascii_case("Wi-Fi")
            || env.network_type.eq_ignore_ascii_case("wifi");
        if is_wifi && !env.ssid.is_empty() && env.ssid != "N/A" {
            rows.push(kv("ok", &t.tui_ssid, &env.ssid, theme, g));
        } else {
            rows.push(kv("unk", &t.tui_ssid, t.value_na, theme, g));
        }
        if env.interface.is_empty() {
            rows.push(kv("unk", &t.interface, t.tui_unknown, theme, g));
        } else {
            rows.push(kv("info", &t.interface, &env.interface, theme, g));
        }
        if env.local_ip.is_empty() {
            rows.push(kv("unk", &t.tile_local_ip, t.tui_unknown, theme, g));
        } else {
            rows.push(kv("info", &t.tile_local_ip, &env.local_ip, theme, g));
        }
        if env.gateway.is_empty() {
            rows.push(kv("bad", &t.tile_gateway, t.tui_no_route, theme, g));
        } else if let Some(rtt) = env.gateway_rtt_ms {
            rows.push(kv(
                "ok",
                &t.tile_gateway,
                &t.tui_gateway_reply
                    .replacen("{}", &env.gateway, 1)
                    .replacen("{}", &t.num(rtt), 1),
                theme,
                g,
            ));
        } else {
            rows.push(kv(
                "warn",
                &t.tile_gateway,
                &t.tui_gateway_no_reply.replace("{}", &env.gateway),
                theme,
                g,
            ));
        }
    } else {
        for label in [
            t.tui_network,
            t.tui_ssid,
            t.interface,
            t.tile_local_ip,
            t.tile_gateway,
        ] {
            rows.push(kv("unk", label, t.tui_measuring, theme, g));
        }
    }

    rows.push(kv(
        "info",
        &t.tile_public_ip,
        &ip_display(dashboard, &env.public_ip, &env.public_location, t),
        theme,
        g,
    ));
    rows.push(kv(
        "info",
        &t.tile_direct_ip,
        &ip_display(dashboard, &env.direct_ip, &env.direct_location, t),
        theme,
        g,
    ));
    if dashboard.settings.proxy_url.trim().is_empty() {
        rows.push(kv(
            "unk",
            &t.tile_proxy_ip,
            t.value_not_configured,
            theme,
            g,
        ));
    } else if env.proxy_ip.is_empty() {
        rows.push(kv("warn", &t.tile_proxy_ip, t.tui_invalid_proxy, theme, g));
    } else {
        rows.push(kv(
            "info",
            &t.tile_proxy_ip,
            &ip_display(dashboard, &env.proxy_ip, &env.proxy_location, t),
            theme,
            g,
        ));
    }
    rows
}

/// The ROUTING & SETTINGS column (right) — proxy/tunnel/DNS rows.
fn routing_rows(dashboard: &Dashboard) -> Vec<Ln> {
    let theme = dashboard.theme;
    let g = dashboard.glyphs;
    let t = dashboard.texts;
    let env = dashboard.environment;
    let settings = dashboard.settings;
    let mut rows: Vec<Ln> = Vec::new();

    let rate = |mbps: Option<f64>| -> String {
        mbps.map(|value| format!("{:.2} MB/s ({value:.2} Mbps)", value / 8.0))
            .unwrap_or_else(|| t.value_na.into())
    };
    if let (Some(download), Some(upload)) = (env.download_mbps, env.upload_mbps) {
        rows.push(kv("ok", t.download, &rate(Some(download)), theme, g));
        rows.push(kv("ok", t.upload, &rate(Some(upload)), theme, g));
    } else if dashboard.env_valid() {
        rows.push(kv("unk", t.download, t.tui_sampling, theme, g));
        rows.push(kv("unk", t.upload, t.tui_sampling, theme, g));
    } else {
        rows.push(kv("unk", t.download, t.value_na, theme, g));
        rows.push(kv("unk", t.upload, t.value_na, theme, g));
    }

    // v0.9.86: the chosen (default) prefix's own NAME — the GUI proxy
    // column's first row (the report's «اسم پراکسی» ask, now ported to the
    // terminal too).
    if dashboard.privacy {
        rows.push(kv(
            "info",
            t.tile_proxy_name,
            t.value_hidden_privacy,
            theme,
            g,
        ));
    } else if env.proxy_name.is_empty() {
        rows.push(kv(
            "unk",
            t.tile_proxy_name,
            t.value_not_configured,
            theme,
            g,
        ));
    } else {
        rows.push(kv("info", t.tile_proxy_name, &env.proxy_name, theme, g));
    }

    // Desktop system proxy, independent from NetScope's own probe proxy.
    let system_display = if env.proxy.is_empty() {
        t.unknown_state.to_string()
    } else {
        t.map_value(env.proxy.as_str())
    };
    let system_active = !env.proxy.is_empty()
        && !env.proxy.to_ascii_lowercase().contains("none")
        && !env.proxy.to_ascii_lowercase().contains("not detected");
    if system_active {
        rows.push(kv("ok", t.tile_system_proxy, &system_display, theme, g));
    } else {
        rows.push(kv("unk", t.tile_system_proxy, &system_display, theme, g));
    }
    let system_endpoint = if dashboard.privacy {
        t.value_hidden_privacy.to_string()
    } else if env.system_proxy_endpoint.is_empty() {
        t.value_na.into()
    } else {
        env.system_proxy_endpoint.clone()
    };
    rows.push(kv(
        "info",
        t.tui_system_endpoint,
        &system_endpoint,
        theme,
        g,
    ));

    // v0.9.86: GUI parity for the NetScope proxy pair — the row carries
    // the ENDPOINT (the redacted URL) under the same label the GUI's env
    // tile uses, and the STATE (reachable/unreachable/not configured)
    // rides its own `Proxy status` row (the old terminal-only label
    // pairing retired with the update).
    let netscope_endpoint = if dashboard.privacy {
        t.value_hidden_privacy.to_string()
    } else {
        t.map_value(env.netscope_proxy.as_str())
    };
    rows.push(kv(
        "info",
        t.tile_netscope_proxy,
        &netscope_endpoint,
        theme,
        g,
    ));
    match env.netscope_proxy_state.as_str() {
        "Reachable" => rows.push(kv("ok", t.tile_proxy_status, t.value_reachable, theme, g)),
        "Unreachable" => rows.push(kv(
            "bad",
            t.tile_proxy_status,
            t.value_unreachable,
            theme,
            g,
        )),
        _ => rows.push(kv(
            "unk",
            t.tile_proxy_status,
            t.value_not_configured,
            theme,
            g,
        )),
    }
    if settings.use_proxy_for_tests {
        rows.push(kv("ok", t.use_proxy_tests, t.tui_opt_on, theme, g));
    } else {
        rows.push(kv("info", t.use_proxy_tests, t.tui_opt_off, theme, g));
    }

    if env.vpn_interface.is_empty() {
        rows.push(kv("unk", t.tui_vpn_tunnel, t.tui_none_detected, theme, g));
        rows.push(kv("unk", t.tui_tunnel_if, t.value_na, theme, g));
    } else {
        let routing = env.vpn_state.contains("routing");
        let state = if routing { "ok" } else { "warn" };
        let label = if routing {
            t.tui_active_with.replace("{}", &env.vpn_interface)
        } else {
            t.tui_up_not_default.replace("{}", &env.vpn_interface)
        };
        rows.push(kv(state, t.tui_vpn_tunnel, &label, theme, g));
        let tunnel_if = if dashboard.privacy {
            t.value_hidden_privacy.to_string()
        } else {
            env.vpn_interface.clone()
        };
        rows.push(kv("info", t.tui_tunnel_if, &tunnel_if, theme, g));
    }

    let dns = &env.dns;
    // v0.9.86: the DNS value is the resolved nameserver address — the old
    // "working…/fail…" prefix match was dead code (read_dns never returns
    // those words); the row simply carries the address.
    rows.push(kv("info", t.tile_dns, dns, theme, g));
    rows
}

/// The main box (privacy grove or the two-column environment summary).
/// `main_row_cap` (v0.9.90) bounds the box's BODY rows — the four preset
/// panels below the box own their own minimum height and the environment
/// box gives ground first on short terminals, so the whole dashboard —
/// box, panels and both shortcut islands — always closes inside the
/// terminal (`usize::MAX` keeps the box its natural height).
fn build_main(
    dashboard: &Dashboard,
    main_w: usize,
    main_min_rows: usize,
    main_row_cap: usize,
) -> Vec<Ln> {
    let theme = dashboard.theme;
    let g = dashboard.glyphs;

    if dashboard.privacy {
        let inner = main_w.saturating_sub(4);
        // Privacy grove height: the reference's eight rows.
        let forest_height = 8;
        let forest = build_forest(inner, forest_height, theme);
        let mut title = Ln::new();
        title.push(
            format!(
                "{} {} {} {}",
                g.blossom, dashboard.texts.product_name, g.dot, dashboard.texts.tui_privacy_mode
            ),
            Style::new(),
        );
        let mut out = vec![box_top(main_w, &title, theme, g, theme.pink)];
        for row in forest {
            out.push(box_row(main_w, &row, theme, g, theme.pink));
        }
        out.push(box_bottom(main_w, g, theme.pink));
        return out;
    }

    let inner = main_w.saturating_sub(4);
    let title = main_title(dashboard, theme, g);
    let mut out = vec![box_top(main_w, &title, theme, g, theme.pink)];

    let left = connection_rows(dashboard);
    let right = routing_rows(dashboard);
    let hdr_l = Ln::styled(dashboard.texts.tui_connection, theme.bold(theme.pink));
    let hdr_r = Ln::styled(dashboard.texts.tui_routing, theme.bold(theme.pink));

    if main_w >= 76 {
        // Two columns, with the product tree between them on wide terminals.
        let (tree, tree_w): (&[&str], usize) = if main_w >= 116 {
            (tree_big(), 26)
        } else if main_w >= 96 {
            (tree_small(), 11)
        } else {
            (&[], 0)
        };
        let gap = 3usize;
        let (lw, rw) = if tree_w > 0 {
            let remaining = inner.saturating_sub(tree_w + 2 * gap);
            (remaining / 2, remaining - remaining / 2)
        } else {
            let remaining = inner.saturating_sub(gap);
            (remaining / 2, remaining - remaining / 2)
        };
        let mut rows = left.len().max(right.len());
        let tree_start = if main_w >= 116 { -1isize } else { 0 };
        if tree_w > 0 && (tree.len() as isize + tree_start) > rows as isize {
            rows = (tree.len() as isize + tree_start).max(0) as usize;
        }
        rows = rows.max(main_min_rows).min(main_row_cap);
        for index in 0..rows {
            let mut content = Ln::new();
            if index == 0 {
                let mut l = hdr_l.clone();
                l.pad_to(lw, None);
                content.push_ln(&l);
                let mut r = hdr_r.clone();
                r.pad_to(rw, None);
                content.push_ln(&r);
            } else {
                let l = left.get(index - 1).cloned().unwrap_or_default();
                let mut l = l.clone();
                l.pad_to(lw, None);
                content.push_ln(&l);
                let r = right.get(index - 1).cloned().unwrap_or_default();
                let mut r = r.clone();
                r.pad_to(rw, None);
                content.push_ln(&r);
            }
            // v0.9.83: the tree closes the row after the columns (the
            // English frame's one and only layout since the RTL pipeline
            // retired).
            content.gap(gap, None);
            if tree_w > 0 {
                let tree_row = tree.get(index);
                if let Some(row) = tree_row {
                    let art = colorize_art(row, theme);
                    content.push_ln(&art);
                    let used = 1 + lw + gap + rw + gap + art.width();
                    content.gap(inner.saturating_sub(used.saturating_sub(1)), None);
                } else {
                    content.gap(tree_w, None);
                }
            }
            out.push(box_row(main_w, &content, theme, g, theme.pink));
        }
    } else {
        // The stacked single-column layout — the same row cap applies
        // (the CONNECTION column leads, the ROUTING column takes what
        // remains of the cap).
        let body_cap = main_row_cap.saturating_sub(1);
        out.push(box_row(main_w, &hdr_l, theme, g, theme.pink));
        for row in left.iter().take(body_cap) {
            out.push(box_row(main_w, row, theme, g, theme.pink));
        }
        let routing_cap = main_row_cap.saturating_sub(out.len() - 1);
        if routing_cap > 0 {
            out.push(box_row(main_w, &hdr_r, theme, g, theme.pink));
            for row in right.iter().take(routing_cap.saturating_sub(1)) {
                out.push(box_row(main_w, row, theme, g, theme.pink));
            }
        }
    }
    out.push(box_bottom(main_w, g, theme.pink));
    out
}

/// One provider as one or two boxed lines, exactly like `provider_rows`.
fn provider_rows(
    provider: &Provider,
    metrics: &ProviderMetrics,
    inner: usize,
    name_width: usize,
    compact: bool,
    selected: bool,
    focused: bool,
    dashboard: &Dashboard,
) -> Vec<Ln> {
    let theme = dashboard.theme;
    let g = dashboard.glyphs;
    let is_mirror = provider.group == ProviderGroup::Mirrors;

    let t = dashboard.texts;
    let state_color = clr_for(metrics.state, theme);
    let state_text = if metrics.state == "INACTIVE" {
        "----------".to_string()
    } else {
        format!("{:<10}", state_word(metrics.state, t))
    };

    // Metric label/value: mirrors measure a web round-trip; the proxy route
    // relabels ICMP RTT.
    let metric_label = if is_mirror {
        "WEB"
    } else if dashboard.settings.use_proxy_for_tests {
        "PRX"
    } else {
        "RTT"
    };
    let metric_value = metrics.last_rtt;

    // The big, solid selection bar.
    let mark: Ln = if selected {
        if focused {
            Ln::styled(g.mark, Style::new().fg(theme.rose))
        } else {
            Ln::styled(g.mark, Style::new().fg(theme.gray))
        }
    } else {
        Ln::styled(" ", Style::new())
    };

    let name_field: Ln = if selected {
        let style = theme.selection_style(focused);
        Ln::styled(format!("{}{:<name_width$}", g.mark, provider.name), style)
    } else {
        let mut field = Ln::new();
        field.push_ln(&mark);
        field.push(format!("{:<name_width$}", provider.name), Style::new());
        field
    };

    let pct = pct_text(metrics.pct);
    let bar_pct = if metrics.state == "INACTIVE" {
        -1
    } else {
        metrics.pct
    };
    let bar_color = if metrics.state == "INACTIVE" {
        theme.gray
    } else {
        state_color
    };

    let mut rows: Vec<Ln> = Vec::new();
    if is_mirror {
        // Mirror rows use the same one-line layout in both modes; the web
        // timing field is fixed at seven columns so the bar never moves.
        let rtt = match metric_value {
            Some(value) if value > 99_999 => " 99999+".to_string(),
            Some(value) => format!("{value:>5}ms"),
            None => "     --".to_string(),
        };
        let bar_w = inner
            .saturating_sub(1 + name_width + 1 + 10 + 1 + 7 + 1 + 1 + 4)
            .saturating_sub(2);
        let bar = make_bar(bar_w, bar_pct, bar_color, theme, g);
        let mut row = Ln::new();
        row.push_ln(&name_field);
        row.push(" ", Style::new());
        if metrics.state == "INACTIVE" {
            row.push(&state_text, Style::new());
        } else {
            row.push(&state_text, Style::new().fg(state_color));
        }
        row.push(" ", Style::new());
        row.push(&rtt, Style::new().fg(theme.cyan));
        row.push(" ", Style::new());
        row.push_ln(&bar);
        row.push(" ", Style::new());
        row.push(&pct, Style::new().fg(bar_color));
        rows.push(row);
        return rows;
    }

    if !compact {
        let mut rtt = match metric_value {
            Some(value) => format!("{metric_label}: {:>4}ms", value),
            None => format!("{metric_label}:   --  "),
        };
        let need = 1 + name_width + 2 + 10 + 2 + 13;
        let mut via = String::new();
        if metrics.state != "INACTIVE" && inner >= need + 7 {
            via = format!("  [{}]", metrics.via);
        }
        if inner < need && metrics.state != "INACTIVE" {
            rtt = match metric_value {
                Some(value) => format!("{:>4}ms", value),
                None => "   -- ".to_string(),
            };
        }
        let mut row = Ln::new();
        row.push_ln(&name_field);
        row.push("  ", Style::new());
        if metrics.state == "INACTIVE" {
            row.push(&state_text, Style::new());
            row.push("  ", Style::new());
            row.push(&rtt, Style::new().fg(theme.cyan));
            row.push(&via, Style::new().fg(theme.gray));
        } else {
            row.push(&state_text, Style::new().fg(state_color));
            row.push("  ", Style::new());
            row.push(&rtt, Style::new().fg(theme.cyan));
            row.push(&via, Style::new().fg(theme.gray));
        }
        rows.push(row);
        // Second line: the bar.
        let bar_w = inner.saturating_sub(2 + 1 + 4 + 2);
        let bar = make_bar(bar_w, bar_pct, bar_color, theme, g);
        let mut row = Ln::new();
        row.push("  ", Style::new());
        row.push_ln(&bar);
        row.push(" ", Style::new());
        row.push(&pct, Style::new().fg(bar_color));
        rows.push(row);
    } else {
        let metric_width = if is_mirror { 7 } else { 6 };
        let rtt = match metric_value {
            Some(value) => {
                if is_mirror {
                    format!("{value:>5}ms")
                } else {
                    format!("{:>4}ms", value)
                }
            }
            None => {
                if is_mirror {
                    "     --".to_string()
                } else {
                    "   -- ".to_string()
                }
            }
        };
        let bar_w = inner
            .saturating_sub(1 + name_width + 1 + 10 + 1 + metric_width + 1 + 1 + 4)
            .saturating_sub(2);
        let bar = make_bar(bar_w, bar_pct, bar_color, theme, g);
        let mut row = Ln::new();
        row.push_ln(&name_field);
        row.push(" ", Style::new());
        if metrics.state == "INACTIVE" {
            row.push(&state_text, Style::new());
        } else {
            row.push(&state_text, Style::new().fg(state_color));
        }
        row.push(" ", Style::new());
        row.push(&rtt, Style::new().fg(theme.cyan));
        row.push(" ", Style::new());
        row.push_ln(&bar);
        row.push(" ", Style::new());
        row.push(&pct, Style::new().fg(bar_color));
        rows.push(row);
    }
    rows
}

/// v0.9.84: one PRESET panel — the terminal face of the GUI's dashboard
/// island for one target group: the group title with the selected prefix's
/// name and the verdict, the summary block, the bar, then the prefix's own
/// item rows (one homogeneous list — the retired region panels needed a
/// SITES separator because they mixed two groups; a preset panel never
/// does). Compact mode bounds the visible rows (one line per item); full
/// mode shows every row in two lines.
#[allow(clippy::too_many_arguments)]
fn build_panel(
    dashboard: &Dashboard,
    group: TargetGroup,
    w: usize,
    height: usize,
    compact: bool,
) -> Vec<Ln> {
    let theme = dashboard.theme;
    let g = dashboard.glyphs;
    let t = dashboard.texts;
    let inner = w.saturating_sub(4);
    let index = panel_index(group);
    let focused = dashboard.focus == index;
    let border = theme.pink;

    let list: Vec<&Provider> = dashboard.group_list(group);
    let n = list.len();
    let name_width = list
        .iter()
        .map(|p| p.name.chars().count())
        .max()
        .unwrap_or(4)
        .clamp(4, 20);
    let summary = dashboard.summary(group);

    let mut panel: Vec<Ln> = Vec::with_capacity(height);

    // v0.9.84: the title carries the GROUP name, the selected PREFIX's name
    // (the dropdown's own caption — the terminal shows what the GUI's
    // selector holds) and the group verdict, in the frame.
    // v0.9.86: a GLOBAL pause freezes every island's verdict at PAUSED —
    // the GUI's frozen monitor flips its pill to "paused" the moment the
    // dashboard pause lands, even when a scan is mid-flight.
    let state_color = if dashboard.paused {
        theme.yellow
    } else {
        clr_for(summary.status, theme)
    };
    let state_word_shown = if dashboard.paused {
        t.tui_paused.to_string()
    } else {
        state_word(summary.status, t)
    };
    let mut title = Ln::new();
    title.push(group_title(group, t), theme.bold(theme.pink));
    let prefix = prefix_name(dashboard.catalog, group);
    if !prefix.is_empty() {
        title.push(format!(" {} ", g.dot), theme.bold(theme.pink));
        title.push(&prefix, theme.bold(theme.pink));
    }
    title.push(format!(" {} ", g.dot), theme.bold(theme.pink));
    title.push(
        state_word_shown,
        Style::new()
            .fg(state_color)
            .add_modifier(ratatui::style::Modifier::BOLD),
    );
    panel.push(box_top(w, &title, theme, g, border));

    // Summary: six metrics in a tidy 3×2 grid separated by thin dividers.
    // v0.9.84: the wide labels already carry their own colons
    // ("Reachable:" / "Packet loss:" — the median comment below called this
    // out years ago; the loss label doubled it) and the three columns size
    // by their NATURAL content — the fixed equal thirds clipped the third
    // column's percent sign whenever the row landed one column short
    // ("Reachability: 84" instead of "84%") on the 2×2 grid's half-width
    // panels. The last column keeps whatever remains and clips last.
    let third = (inner.saturating_sub(6) / 3).max(1);
    let (r_label, p_label, m_label, l_label): (String, String, String, String) = if third < 16 {
        (
            format!("{}:", t.tui_reach),
            format!("{} %:", t.tui_reach),
            format!("{}:", t.tui_mean),
            format!("{}:", t.d_loss),
        )
    } else {
        (
            t.tui_reachable.into(),
            t.tui_reachability.into(),
            t.tui_mean_ping.into(),
            t.tui_packet_loss.into(),
        )
    };
    let mut quality = Ln::new();
    quality.push(format!("{}:", t.tui_quality), Style::new().fg(theme.cyan));
    quality.push(" ", Style::new());
    quality.push(
        state_word(summary.quality, t),
        Style::new().fg(clr_for(summary.quality, theme)),
    );
    let mut reach = Ln::new();
    reach.push(r_label, Style::new().fg(theme.cyan));
    reach.push(" ", Style::new());
    if summary.eligible > 0 {
        reach.push(
            format!("{}/{}", t.num(summary.reachable), t.num(summary.eligible)),
            Style::new(),
        );
    } else {
        reach.push("-/-", Style::new());
    }
    let mut reach_pct = Ln::new();
    if summary.eligible > 0 {
        reach_pct.push(p_label, Style::new().fg(theme.cyan));
        reach_pct.push(" ", Style::new());
        reach_pct.push(t.percent(summary.pct as f64), Style::new());
    } else {
        reach_pct.push(p_label, Style::new().fg(theme.gray));
        reach_pct.push(" ", Style::new());
        reach_pct.push(t.value_na, Style::new());
    }
    let mut mean = Ln::new();
    mean.push(m_label, Style::new().fg(theme.cyan));
    mean.push(" ", Style::new());
    mean.push(
        summary
            .mean
            .map(|m| t.ms(m))
            .unwrap_or_else(|| t.value_na.into()),
        Style::new(),
    );
    let mut median = Ln::new();
    // The catalogue's median label already carries its own colon
    // ("Median:" / "میانه:") — appending another produced "میانه::".
    median.push(t.tui_median, Style::new().fg(theme.cyan));
    median.push(" ", Style::new());
    median.push(
        summary
            .median
            .map(|m| t.ms(m))
            .unwrap_or_else(|| t.value_na.into()),
        Style::new(),
    );
    let mut loss = Ln::new();
    loss.push(l_label, Style::new().fg(theme.cyan));
    loss.push(" ", Style::new());
    loss.push(
        summary
            .loss
            .map(|l| t.percent(l as f64))
            .unwrap_or_else(|| t.value_na.into()),
        Style::new(),
    );
    let divider = Ln::styled(format!(" {} ", g.v), Style::new().fg(theme.gray));
    let budget = inner.saturating_sub(6);
    let natural = |row: &Ln| row.width().min(budget);
    for (a, b, c) in [(quality, reach, reach_pct), (mean, median, loss)] {
        let (wa, wb) = (natural(&a), natural(&b));
        let wc = budget.saturating_sub(wa + wb);
        let mut row = Ln::new();
        let mut a = a.clone();
        a.pad_to(wa, None);
        let mut b = b.clone();
        b.pad_to(wb, None);
        let mut c = c.clone();
        c.pad_to(wc, None);
        row.push_ln(&a);
        row.push_ln(&divider);
        row.push_ln(&b);
        row.push_ln(&divider);
        row.push_ln(&c);
        panel.push(box_row(w, &row, theme, g, border));
    }
    // Reachability bar row.
    let bw = inner.saturating_sub(7);
    let (bar, pct, color) = if summary.pct >= 0 {
        (
            make_bar(bw, summary.pct, state_color, theme, g),
            pct_text(summary.pct),
            state_color,
        )
    } else {
        (
            make_bar(bw, -1, theme.gray, theme, g),
            " N/A".into(),
            theme.gray,
        )
    };
    let mut bar_row = Ln::new();
    bar_row.push_ln(&bar);
    bar_row.push(" ", Style::new());
    bar_row.push(pct, Style::new().fg(color));
    panel.push(box_row(w, &bar_row, theme, g, border));

    // The prefix's items.
    let hrows = height.saturating_sub(6).max(2);

    let mut sel = dashboard.sel[index].min(n.saturating_sub(1));
    if n == 0 {
        sel = 0;
    }
    let mut off = dashboard.scroll[index];
    if off >= n {
        off = 0;
    }
    if sel < off {
        off = sel;
    }

    // Window computation (compact mode bounds the visible rows; full mode
    // shows every row, exactly like the reference's huge budget).
    let unit = if compact { 1 } else { 2 };
    let budget = if compact { hrows } else { usize::MAX };
    let calc_window = |offset: usize| -> usize {
        let mut used = 0usize;
        let mut visible = 0usize;
        for _ in offset..n {
            if used + unit > budget {
                break;
            }
            used += unit;
            visible += 1;
        }
        visible.max(1).min(n.max(1))
    };
    let mut window = calc_window(off);
    while sel >= off + window && off + 1 < n {
        off += 1;
        window = calc_window(off);
    }
    while off > 0 {
        let previous = off - 1;
        let w_prev = calc_window(previous);
        if previous + w_prev >= n {
            off = previous;
            window = w_prev;
        } else {
            break;
        }
    }
    let visible = calc_window(off);
    let _ = window;

    // Scroll indicator on the section divider.
    let mut rtxt: Option<Ln> = None;
    if visible < n {
        let mut text = format!("{}-{}/{}", off + 1, off + visible, n);
        if off > 0 {
            text = format!("{} {}", g.up, text);
        }
        if off + visible < n {
            text = format!("{text} {}", g.dn);
        }
        rtxt = Some(Ln::styled(text, Style::new().fg(theme.gray)));
    }

    // v0.9.84: the section row — the prefix's item count (the GUI manage
    // island's "~ 19" convention) with the group's own scan switch state.
    // A homogeneous preset panel has no PROVIDERS/SITES split to label any
    // more; the count says how many rows the prefix carries.
    let scan_on = group_scan_on(group, dashboard.settings);
    // v0.9.86: the scan switch wears the SAME frozen face — a paused
    // monitor says PAUSED on the section row too (the GUI's frozen pill),
    // never "active" while the pause holds.
    let scan_label = if dashboard.paused {
        t.tui_paused.to_string()
    } else if scan_on {
        t.tui_active.to_string()
    } else {
        t.tui_inactive.to_string()
    };
    let mut section = Ln::new();
    section.push(format!("~ {} ", t.num(n)), theme.bold(theme.pink));
    section.push(format!("{} {}", g.dot, scan_label), theme.bold(theme.pink));
    panel.push(box_mid(w, &section, rtxt.as_ref(), theme, g, border));

    let mut body: Vec<Ln> = Vec::new();
    if n == 0 {
        // An empty prefix (or no prefix at all) says so — the GUI's
        // "No items in this prefix yet" footnote.
        let note = if dashboard.catalog.prefixes(group).is_empty() {
            t.no_prefixes.to_string()
        } else {
            t.no_items.to_string()
        };
        let mut row = Ln::styled(format!("  {note}"), Style::new().fg(theme.gray));
        row.fit(inner, None);
        body.push(box_row(w, &row, theme, g, border));
    }
    for r in off..(off + visible).min(n) {
        let provider = list[r];
        let metrics = provider_metrics(provider, dashboard.snapshot, dashboard.settings);
        let selected = r == sel && focused;
        for row in provider_rows(
            provider, &metrics, inner, name_width, compact, selected, focused, dashboard,
        ) {
            body.push(box_row(w, &row, theme, g, border));
        }
    }
    panel.extend(body);
    // v0.9.84: a 1-row panel is the title row alone (very short stacked
    // layouts); 2+ rows keep the bottom border.
    if height <= 1 {
        panel.truncate(1);
        return panel;
    }
    while panel.len() < height.saturating_sub(1) {
        panel.push(box_row(w, &Ln::new(), theme, g, border));
    }
    panel.truncate(height.saturating_sub(1));
    panel.push(box_bottom(w, g, border));
    panel
}

/// v0.9.84: the scan switch of one target group — the same four flags the
/// GUI's island pills toggle, reached here through the settings the shared
/// scanner reads.
fn group_scan_on(group: TargetGroup, settings: &Settings) -> bool {
    match group {
        TargetGroup::GlobalNetwork => settings.scan_global_providers,
        TargetGroup::LocalNetwork => settings.scan_inside_providers,
        TargetGroup::GlobalSites => settings.scan_global_sites,
        TargetGroup::LocalSites => settings.scan_inside_sites,
    }
}

/// v0.9.85: the Linux-mirrors island for one region — MOVED to the
/// Mirrors page, exactly like the GUI (its dashboard renders only the four
/// preset islands). Renders through the shared provider-row system with
/// the GUI's own island captions (`Global mirrors` / `Local mirrors`);
/// a disabled scan group shows the GUI's own empty-state words instead of
/// a dead list. Called by the Mirrors screen with a `Dashboard` assembled
/// from the live app state.
pub(crate) fn mirror_island(
    dashboard: &Dashboard,
    region: Region,
    w: usize,
    row_cap: usize,
) -> Vec<Ln> {
    let theme = dashboard.theme;
    let g = dashboard.glyphs;
    let inner = w.saturating_sub(4);
    let scan_on = match region {
        Region::Global => dashboard.settings.scan_global_mirrors,
        Region::Inside => dashboard.settings.scan_inside_mirrors,
    };
    let list: Vec<&Provider> = dashboard
        .providers
        .iter()
        .filter(|p| {
            p.region == region
                && p.group == ProviderGroup::Mirrors
                // The GUI island only lists the enabled rows.
                && p.enabled(dashboard.settings)
        })
        .collect();
    let t = dashboard.texts;
    let mut title = Ln::new();
    title.push(
        match region {
            Region::Global => t.global_mirrors,
            Region::Inside => t.local_mirrors,
        },
        theme.bold(theme.pink),
    );
    title.push(
        format!(
            " {} {}",
            g.dot,
            if scan_on {
                dashboard.texts.tui_active
            } else {
                dashboard.texts.tui_inactive
            }
        ),
        theme.bold(theme.pink),
    );
    let mut out = vec![box_top(w, &title, theme, g, theme.pink)];
    if !scan_on {
        // The GUI's own EmptyState words: scanning disabled, with the
        // enable hint naming the exact group — bounded by the same row
        // cap as the list (v0.9.90).
        let body_cap = row_cap.saturating_sub(2);
        if body_cap > 0 {
            let mut row = Ln::styled(t.scanning_disabled.to_string(), Style::new().fg(theme.gray));
            row.fit(inner, None);
            out.push(box_row(w, &row, theme, g, theme.pink));
        }
        if body_cap > 1 {
            let hint = match region {
                Region::Global => t.enable_global_mirrors,
                Region::Inside => t.enable_local_mirrors,
            };
            let mut row = Ln::styled(hint.to_string(), Style::new().fg(theme.gray));
            row.fit(inner, None);
            out.push(box_row(w, &row, theme, g, theme.pink));
        }
    } else if list.is_empty() {
        let mut row = Ln::styled(t.mirrors_none_found.to_string(), Style::new().fg(theme.gray));
        row.fit(inner, None);
        if row_cap > 2 {
            out.push(box_row(w, &row, theme, g, theme.pink));
        }
    } else {
        let name_width = list
            .iter()
            .map(|p| p.name.chars().count())
            .max()
            .unwrap_or(4)
            .clamp(4, 20);
        // v0.9.90: the cap leaves the rows the Current-mirrors island and
        // the foot island own — a short terminal trims the mirror list,
        // never the page's own closing edges. A cap without room for a
        // mirror row keeps the island's own chrome (top + bottom).
        let body_cap = row_cap.saturating_sub(2);
        for provider in list {
            let metrics = provider_metrics(provider, dashboard.snapshot, dashboard.settings);
            for row in provider_rows(provider, &metrics, inner, name_width, true, false, false, dashboard) {
                if out.len() - 1 >= body_cap {
                    break;
                }
                out.push(box_row(w, &row, theme, g, theme.pink));
            }
        }
    }
    out.push(box_bottom(w, g, theme.pink));
    out
}

/// Side-by-side concatenation with one separating space, exactly like the
/// reference's `"${A[i]} ${B[i]}"` row join.
pub(crate) fn join_rows(a: &[Ln], b: &[Ln]) -> Vec<Ln> {
    let height = a.len().max(b.len());
    let mut out = Vec::with_capacity(height);
    for index in 0..height {
        let mut row = Ln::new();
        if let Some(left) = a.get(index) {
            row.push_ln(left);
        }
        row.push(" ", Style::new());
        if let Some(right) = b.get(index) {
            row.push_ln(right);
        }
        out.push(row);
    }
    out
}

/// v0.9.87→v0.9.89: the dashboard's own contextual controls lived as a
/// bare gray row since v0.9.87 — v0.9.89 retired the row into the shared
/// `foot_island` (every page's own keys get the same island chrome: a
/// title, one centered themed line).
fn shortcut_rows(dashboard: &Dashboard) -> Vec<Ln> {
    let mut rows = crate::screens::nav_shortcut_rows(
        dashboard.cols,
        dashboard.theme,
        dashboard.glyphs,
        dashboard.texts,
        crate::screens::Screen::Dashboard,
    );
    rows.extend(crate::screens::foot_island(
        dashboard.cols,
        dashboard.theme,
        dashboard.glyphs,
        dashboard.texts,
        dashboard.texts.tui_foot_dashboard,
    ));
    rows
}

/// The full dashboard frame — the `compose_frame` port.
fn compose_frame(dashboard: &Dashboard) -> Vec<Ln> {
    let cols = dashboard.cols;
    let rows = dashboard.rows;
    let g = dashboard.glyphs;
    let theme = dashboard.theme;

    if cols < 40 || rows < 10 {
        return vec![Ln::styled(
            dashboard
                .texts
                .tui_too_small
                .replacen("{}", "40", 1)
                .replacen("{}", "10", 1)
                .replacen("{}", &dashboard.texts.num(cols), 1)
                .replacen("{}", &dashboard.texts.num(rows), 1),
            Style::new().fg(theme.red),
        )];
    }

    // Compact mode: the main box above the two shortcut islands (the
    // tabs map at the very top, the dashboard's own island last).
    if rows < 14 {
        let footer = shortcut_rows(dashboard);
        let (nav_block, foot_block) = footer.split_at(crate::screens::NAV_ISLAND_ROWS);
        let compact_height = rows.saturating_sub(footer.len()).max(1);
        let mut out = nav_block.to_vec();
        // v0.9.90: the box keeps its OWN closing edge — the body caps to
        // the rows between the two shortcut islands (top edge + body +
        // bottom edge = exactly the budget), so the compact box can never
        // run into the foot island.
        let body_cap = compact_height.saturating_sub(2);
        let mut main = build_main(dashboard, cols, 0, body_cap);
        // Stretch INSIDE the box — blank Island rows pad the body to the
        // full budget while the closing edge stays LAST.
        while main.len() < compact_height {
            let closing = main.pop().unwrap_or_else(|| box_bottom(cols, g, theme.pink));
            main.push(box_row(cols, &Ln::new(), theme, g, theme.pink));
            main.push(closing);
        }
        out.extend(main);
        out.extend(foot_block.iter().cloned());
        return out;
    }

    // v0.9.7: no side Hints Island — the main box owns the full width and
    // the compact shortcut area (the tabs island at the top, the
    // dashboard's own island at the bottom) closes the screen.
    let footer = shortcut_rows(dashboard);
    let (nav_block, foot_block) = footer.split_at(crate::screens::NAV_ISLAND_ROWS);
    let mut out = nav_block.to_vec();

    // v0.9.84: the four preset panels' row counts (one homogeneous list
    // per panel — the SITES separator rows are gone with the mixed region
    // panels).
    let counts: [usize; 4] = PANEL_ORDER.map(|group| dashboard.group_list(group).len());

    // v0.9.90: the SANDWICH budget — the main box and the four preset
    // panels share the rows between the two shortcut islands, and every
    // one of them keeps its own closing edge: the panels hold a 2-row
    // floor each (top + bottom, a title-only panel on the tightest
    // screens) and the environment box gives ground FIRST when the
    // terminal is short. Nothing may slide under the foot island
    // («محتوا باید بین این دو تا شورتکات ساندویچ بشه»).
    let content = rows.saturating_sub(footer.len());
    let natural_main = build_main(dashboard, cols, 0, usize::MAX);
    let panels_min = if cols >= 98 { 2 * 2 } else { 4 * 2 };
    let main_cap = if natural_main.len() + panels_min <= content {
        usize::MAX
    } else {
        content
            .saturating_sub(panels_min)
            .saturating_sub(2)
            .max(2)
    };
    let main = build_main(dashboard, cols, 0, main_cap);
    out.extend(main);

    // v0.9.85: the Linux-mirror boxes LEFT the dashboard — they live on
    // the Mirrors page now, exactly like the GUI's own dashboard (the four
    // preset islands own the whole content area here). The freed rows go
    // to the four panels. v0.9.87: the map row already sits at the top of
    // `out`; v0.9.89: the budget owes the dashboard's own shortcut
    // ISLAND its three bottom rows.
    let avail = rows
        .saturating_sub(out.len())
        .saturating_sub(foot_block.len());

    if cols >= 98 {
        // v0.9.84: the 2×2 preset grid — the two NETWORK panels side by
        // side above, the two SITES panels side by side below (the GUI's
        // island order: International network · Local network ·
        // International sites · Local sites). Each row of the grid
        // stretches to half the available height; compact (one-line item
        // rows) kicks in per panel when its full two-line rows cannot fit.
        let wl = (cols - 1) / 2;
        let wr = cols - 1 - wl;
        // v0.9.90: the two grid rows split the budget exactly — a 2-row
        // floor for each (top + bottom: a title-only grid row on very
        // short screens, never a cut edge). When both sites groups carry
        // no items at all the networks take everything.
        let top_height = if counts[2] + counts[3] == 0 {
            avail.max(1)
        } else {
            (avail / 2).max(2).min(avail.saturating_sub(2).max(2))
        };
        let bottom_height = avail.saturating_sub(top_height).max(2);
        for (groups, height) in [
            ([PANEL_ORDER[0], PANEL_ORDER[1]], top_height),
            ([PANEL_ORDER[2], PANEL_ORDER[3]], bottom_height),
        ] {
            let (left, right) = (groups[0], groups[1]);
            let compact_left =
                6 + 2 * counts[panel_index(left)] > height.max(6 + counts[panel_index(left)]);
            let compact_right =
                6 + 2 * counts[panel_index(right)] > height.max(6 + counts[panel_index(right)]);
            let panel_left = build_panel(dashboard, left, wl, height, compact_left);
            let panel_right = build_panel(dashboard, right, wr, height, compact_right);
            out.extend(join_rows(&panel_left, &panel_right));
        }
    } else {
        // v0.9.90: a stacked budget that cannot floor TWO rows per panel
        // (top + bottom — «جزیره‌ها نباید disable شن») borrows the 2×2
        // grid instead: the same four panels in HALF the rows, every one
        // of them still a closed island. Below even that (or a terminal
        // too narrow for half-width panels), the stacked ladder keeps
        // what it always did.
        if avail >= 8 || avail < 4 || cols < 44 {
            // v0.9.84: the stacked preset panels — all four groups full
            // width, each filling its quarter of the remaining rows (blank
            // Island rows pad the interior), compact only when the full
            // rows cannot fit. v0.9.90: a 2-row floor per panel (top +
            // bottom) — a very short screen keeps every panel's closing
            // edge, the last panel eats whatever remains, and the footer
            // never moves.
            let share = avail / 4;
            let mut budget = avail;
            for (index, group) in PANEL_ORDER.iter().enumerate() {
                let panels_after = 3 - index;
                let height = if index == 3 {
                    budget.max(1)
                } else {
                    share
                        .max(2)
                        .min(budget.saturating_sub(panels_after * 2))
                        .max(1)
                };
                let compact = 6 + 2 * counts[index] > height.max(6 + counts[index]);
                out.extend(build_panel(dashboard, *group, cols, height, compact));
                budget = budget.saturating_sub(height);
            }
        } else {
            // The 2×2 tight grid (see the branch above — v0.9.90).
            let wl = (cols - 1) / 2;
            let wr = cols - 1 - wl;
            let top_height = (avail / 2).max(2).min(avail.saturating_sub(2).max(2));
            let bottom_height = avail.saturating_sub(top_height).max(2);
            for (groups, height) in [
                ([PANEL_ORDER[0], PANEL_ORDER[1]], top_height),
                ([PANEL_ORDER[2], PANEL_ORDER[3]], bottom_height),
            ] {
                let (left, right) = (groups[0], groups[1]);
                let compact_left =
                    6 + 2 * counts[panel_index(left)] > height.max(6 + counts[panel_index(left)]);
                let compact_right =
                    6 + 2 * counts[panel_index(right)] > height.max(6 + counts[panel_index(right)]);
                let panel_left = build_panel(dashboard, left, wl, height, compact_left);
                let panel_right = build_panel(dashboard, right, wr, height, compact_right);
                out.extend(join_rows(&panel_left, &panel_right));
            }
        }
    }

    // The dashboard's own shortcut ISLAND closes the screen at the
    // bottom (the tabs map already opened it at the top — three rows
    // each now). v0.9.90: the clamp comes FIRST — the content above can
    // never slide under the island («ساندویچ»); the slack blank-fills
    // above the island so the frame fills exactly the terminal height.
    let foot_rows = foot_block.len();
    out.truncate(rows.saturating_sub(foot_rows));
    while out.len() < rows.saturating_sub(foot_rows) {
        out.push(Ln::new());
    }
    out.extend(foot_block.iter().cloned());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glyphs::Glyphs;
    use crate::theme::{ColorCap, TuiTheme};
    use sakura_netscope_core::model::{
        Settings,
        provider::{Provider, ProviderGroup},
    };
    use sakura_netscope_core::theme::Appearance;

    fn test_dashboard(cols: usize, rows: usize) -> Dashboard<'static> {
        let settings: &'static Settings = Box::leak(Box::new(Settings::default()));
        // v0.9.84: the test panel data rides the SAME catalog pipeline the
        // app boot uses — default_catalog(base).providers(base).
        let base: Vec<Provider> = sakura_netscope_core::model::provider::default_providers();
        let catalog: &'static TargetCatalog = Box::leak(Box::new(
            sakura_netscope_core::model::targets::default_catalog(&base),
        ));
        let providers: &'static Vec<Provider> = Box::leak(Box::new(catalog.providers(&base)));
        let snapshot: &'static ScanSnapshot = Box::leak(Box::new(ScanSnapshot::default()));
        let environment: &'static EnvironmentSnapshot =
            Box::leak(Box::new(EnvironmentSnapshot::default()));
        let theme: &'static TuiTheme = Box::leak(Box::new(TuiTheme::resolve(
            "violet-purple",
            Appearance::Dark,
            ColorCap::TrueColor,
        )));
        let glyphs: &'static Glyphs = Box::leak(Box::new(Glyphs::unicode()));
        let texts: &'static Texts = Box::leak(Box::new(sakura_netscope_core::i18n::EN));
        Dashboard {
            texts,
            settings,
            providers,
            catalog,
            snapshot,
            environment,
            theme,
            glyphs,
            privacy: false,
            paused: false,
            focus: 0,
            sel: [0, 0, 0, 0],
            scroll: [0, 0, 0, 0],
            cols,
            rows,
            interval: settings.interval_secs,
        }
    }

    #[test]
    fn too_small_terminals_get_the_reference_message() {
        let dashboard = test_dashboard(38, 9);
        let frame = dashboard.compose();
        assert_eq!(frame.len(), 1);
        assert!(frame[0].plain().contains("Terminal too small"));
    }

    #[test]
    fn compact_mode_below_14_rows_shows_the_main_box_and_footer() {
        let dashboard = test_dashboard(100, 12);
        let frame = dashboard.compose();
        // v0.9.89: the tabs island opens the frame (its own three rows),
        // the main box follows, the dashboard's own shortcut island closes
        // it — bounded by the terminal height.
        assert!(frame.len() <= 12, "frame overflows: {}", frame.len());
        assert!(frame[0].plain().contains("tabs"));
        assert!(frame[3].plain().contains('╭'));
        let tail = frame.len().saturating_sub(crate::screens::FOOT_ISLAND_ROWS);
        let joined = frame[tail..]
            .iter()
            .map(Ln::plain)
            .collect::<Vec<_>>()
            .join("\n");
        // The foot island is titled `tab shortcuts` (v0.9.90 — the page
        // name retired) and carries its pairs on ONE line, joined with
        // the shared `~` separator.
        assert!(joined.contains("tab shortcuts"));
        assert!(joined.contains("Tab panels"));
        assert!(joined.contains("~ Enter details ~"));
    }

    #[test]
    fn wide_terminal_shows_the_shortcut_footer_below_the_main_box() {
        let dashboard = test_dashboard(130, 50);
        let frame = dashboard.compose();
        // No Hints Island anymore — the compact CTRL map replaced it.
        let plain: Vec<String> = frame.iter().map(Ln::plain).collect();
        assert!(!plain.iter().any(|row| row.contains("Hints")));
        let joined = plain.join("\n");
        // v0.9.10: the map leads with the global find chord (`CTRL + f find`)
        // — no brand, no `modifier = …` declaration, one row at this width.
        // v0.9.87: the map OPENS the frame at the top (the dashboard's
        // entry braced as the ACTIVE page) and the contextual row closes it.
        // v0.9.89: the chord family LEADS the row once (`CTRL + 1 … ~ f
        // find`) and the main box's title names the GUI's own island
        // (`Network environment`, not the brand).
        assert!(joined.contains("CTRL + 1"));
        assert!(joined.contains("f find"));
        assert!(joined.contains("1 {dashboard}"));
        assert!(joined.contains("6 ssh"));
        assert!(joined.contains("7 settings"));
        assert!(joined.contains("8 about"));
        assert!(joined.contains("Tab panels"));
        assert!(joined.contains("Network environment"));
        assert!(!joined.contains("Sakura NetScope"));
        assert!(!joined.contains("modifier = CTRL"));
        for row in &frame {
            assert!(row.width() <= 130, "row overflows: {}", row.plain());
        }
    }

    #[test]
    fn narrow_terminal_abbreviates_before_dropping_entries() {
        let dashboard = test_dashboard(44, 60);
        let frame = dashboard.compose();
        for row in &frame {
            assert!(row.width() <= 44, "row overflows: {}", row.plain());
        }
        // v0.9.88: the island OPENS the frame (top edge, content row,
        // bottom edge); at 44 columns the names ABBREVIATE (`1 dash`)
        // before entries give way behind the ellipsis, so MORE
        // destinations stay visible — «1 dashboard میشه 1 dash». v0.9.89:
        // the row LEADS with `CTRL + ` — every key after it is a combo.
        assert!(frame.len() <= 60);
        assert!(frame[0].plain().contains("tabs"));
        assert!(frame[1].plain().contains("CTRL + 1 {dash}"));
        assert!(frame[1].plain().contains("mirr"));
        assert!(frame[1].plain().contains("..."));
    }

    #[test]
    fn standard_80x24_terminal_keeps_the_footer_on_the_last_rows() {
        // v0.9.7 regression guard: the panel height floors must never push
        // the shortcut rows off-screen at the common terminal size.
        // v0.9.83: the panels stretch to fill the whole screen — the frame
        // is exactly the terminal height. v0.9.87: the map opens the frame
        // at the top; v0.9.89: the dashboard's own shortcut ISLAND owns the
        // last three rows (its title, its ONE content row, its bottom
        // edge).
        let dashboard = test_dashboard(80, 24);
        let frame = dashboard.compose();
        assert_eq!(frame.len(), 24, "frame must fill exactly the terminal");
        // v0.9.88→v0.9.89: the tabs island opens the frame and the content
        // row abbreviates at this width (`1 {dash}` — the active page
        // braced), with the chord family leading and the find closing.
        assert!(frame[0].plain().contains("tabs"));
        assert!(frame[1].plain().contains("1 {dash}"));
        assert!(frame[1].plain().contains("f find"));
        let foot = frame.len() - crate::screens::FOOT_ISLAND_ROWS;
        // v0.9.90: the foot island is titled `tab shortcuts` — the same
        // title on every page — and its size is the tabs island's own
        // (the full width), the pairs centered inside.
        assert!(frame[foot].plain().contains("tab shortcuts"));
        assert!(frame[foot + 1].plain().contains("Tab panels"));
        for row in &frame {
            assert!(row.width() <= 80, "row overflows: {}", row.plain());
        }
    }

    #[test]
    fn egress_rows_show_only_the_location() {
        // v0.9.88: the report's «فقط بیا اون بخش tehran iran یا شهری که
        // هست رو نشون بده» — the egress rows show ONLY the location (a
        // long IPv6 made the row unreadably long); the bare address stays
        // the fallback while the lookup knows nothing.
        let dashboard = test_dashboard(100, 30);
        let t = &sakura_netscope_core::i18n::EN;
        assert_eq!(
            ip_display(&dashboard, "2a02:4540::1", "Tehran, Iran", t),
            "Tehran, Iran"
        );
        assert_eq!(
            ip_display(&dashboard, "1.1.1.1", "unknown location", t),
            "1.1.1.1"
        );
        // No address at all: the location alone still says where we are.
        assert_eq!(
            ip_display(&dashboard, "", "Tehran, Iran", t),
            "Tehran, Iran"
        );
        assert_eq!(ip_display(&dashboard, "", "", t), "UNKNOWN");
        assert_eq!(ip_display(&dashboard, "--", "-", t), "UNKNOWN");
        // Privacy mode hides the whole value, like the GUI's env tiles.
        let mut private = test_dashboard(100, 30);
        private.privacy = true;
        assert_eq!(
            ip_display(&private, "2a02:4540::1", "Tehran, Iran", t),
            t.value_hidden_privacy
        );
    }

    #[test]
    fn a_paused_dashboard_freezes_every_island_at_paused() {
        // v0.9.86: the GUI's frozen monitor — a global pause flips every
        // island's verdict to PAUSED the moment Space lands (even mid-
        // scan) and the section row follows.
        let mut dashboard = test_dashboard(100, 40);
        dashboard.paused = true;
        let frame = dashboard.compose();
        let joined = frame
            .iter()
            .map(Ln::plain)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            joined.matches("PAUSED").count() >= 4,
            "every island freezes: {joined}"
        );
        // A running dashboard never shows the paused word.
        let running = test_dashboard(100, 40).compose();
        let running_joined = running
            .iter()
            .map(Ln::plain)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!running_joined.contains("PAUSED"));
    }

    #[test]
    fn mid_terminal_stacks_panels_and_keeps_the_frame() {
        let dashboard = test_dashboard(90, 50);
        let frame = dashboard.compose();
        assert!(frame.len() <= 50);
        for row in &frame {
            assert!(row.width() <= 90, "row overflows: {}", row.plain());
        }
        let joined = frame.iter().map(Ln::plain).collect::<String>();
        // v0.9.84: the four preset panels replace the GLOBAL/INSIDE region
        // panels — the GUI's own island captions.
        assert!(joined.contains("International network"));
        assert!(joined.contains("Local network"));
        assert!(joined.contains("International sites"));
        assert!(joined.contains("Local sites"));
    }

    #[test]
    fn privacy_mode_replaces_the_dashboard_with_the_grove() {
        let mut dashboard = test_dashboard(100, 40);
        dashboard.privacy = true;
        let frame = dashboard.compose();
        let joined = frame.iter().map(Ln::plain).collect::<String>();
        assert!(joined.contains("Privacy Mode"));
        assert!(joined.contains('@') || joined.contains('.'));
    }

    #[test]
    fn key_table_dispatches_every_remaining_control() {
        use crate::term::TuiKey;
        assert_eq!(
            dashboard_key_action(&TuiKey::Char('q')),
            Some(DashboardAction::Quit)
        );
        assert_eq!(
            dashboard_key_action(&TuiKey::Char('Q')),
            Some(DashboardAction::Quit)
        );
        assert_eq!(
            dashboard_key_action(&TuiKey::Tab),
            Some(DashboardAction::Focus)
        );
        assert_eq!(
            dashboard_key_action(&TuiKey::Enter),
            Some(DashboardAction::Details)
        );
        assert_eq!(
            dashboard_key_action(&TuiKey::Space),
            Some(DashboardAction::Pause)
        );
        assert_eq!(
            dashboard_key_action(&TuiKey::Char('p')),
            Some(DashboardAction::Privacy)
        );
        assert_eq!(
            dashboard_key_action(&TuiKey::Char('+')),
            Some(DashboardAction::IntervalUp)
        );
        assert_eq!(
            dashboard_key_action(&TuiKey::Char('-')),
            Some(DashboardAction::IntervalDown)
        );
        // v0.9.6: the bare-letter navigation aliases left with the Hints
        // Island — the registry chords (Ctrl+1…Ctrl+9, Ctrl+Shift+D/G/S) own
        // page destinations now, exactly like the GUI.
        assert_eq!(dashboard_key_action(&TuiKey::Char('w')), None);
        assert_eq!(dashboard_key_action(&TuiKey::Char('s')), None);
        assert_eq!(dashboard_key_action(&TuiKey::Char('h')), None);
        assert_eq!(dashboard_key_action(&TuiKey::Char('z')), None);
        // v0.9.84: the preset ring keys.
        assert_eq!(
            dashboard_key_action(&TuiKey::Char('[')),
            Some(DashboardAction::PrevPrefix)
        );
        assert_eq!(
            dashboard_key_action(&TuiKey::Char(']')),
            Some(DashboardAction::NextPrefix)
        );
    }

    #[test]
    fn provider_panel_renders_the_group_title_prefix_and_rows() {
        let mut dashboard = test_dashboard(130, 60);
        dashboard.focus = 0;
        // v0.9.84: one PRESET panel — the group title, the selected
        // prefix's name and its own homogeneous item rows (the retired
        // region panel's PROVIDERS/SITES separator is gone).
        let panel = build_panel(&dashboard, TargetGroup::GlobalNetwork, 60, 40, false);
        let joined = panel.iter().map(Ln::plain).collect::<String>();
        assert!(joined.contains("International network"));
        assert!(joined.contains("International"));
        assert!(joined.contains("Quality"));
        assert!(joined.contains("Google DNS"));
        assert!(!joined.contains("PROVIDERS"));
        assert!(!joined.contains("SITES"));
        for row in &panel {
            assert!(row.width() <= 60, "panel row overflows: {}", row.plain());
        }
        let _ = ProviderGroup::Mirrors;
    }

    #[test]
    fn local_panel_titles_carry_the_selected_country_preset() {
        let dashboard = test_dashboard(130, 60);
        let panel = build_panel(&dashboard, TargetGroup::LocalSites, 60, 40, false);
        let joined = panel.iter().map(Ln::plain).collect::<String>();
        // The shipped default selection for both local groups is Iran.
        assert!(joined.contains("Local sites"));
        assert!(joined.contains("Iran"));
    }

    #[test]
    fn panel_titles_carry_the_prefix_ring_order() {
        // The focused panel index maps onto the GUI's island order: networks
        // first, sites below, local variants second.
        assert_eq!(panel_index(TargetGroup::GlobalNetwork), 0);
        assert_eq!(panel_index(TargetGroup::LocalNetwork), 1);
        assert_eq!(panel_index(TargetGroup::GlobalSites), 2);
        assert_eq!(panel_index(TargetGroup::LocalSites), 3);
    }
}
