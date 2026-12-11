//! Deterministic renderer tests with Ratatui's `TestBackend` — the
//! Starter's own battery. The frame contract under test is the family's
//! Hamburger Navigation shape:
//!
//! * EVERY frame opens with the tabs island (three rows, titled `tabs`,
//!   carrying the `CTRL + 1 {show} ~ 2 settings ~ 3 about ~ f find` map
//!   generated from the shared page registry, the ACTIVE page braced);
//! * EVERY frame closes with the page's own foot island (three rows,
//!   titled `tab shortcuts`) — the content sits SANDWICHED between the
//!   two and nothing renders under the foot;
//! * the shared shell pages (Home, Settings, Shortcuts, About, Find), the
//!   three product-lifecycle pages (Setup, Install, Uninstall) and the
//!   update center's every phase all keep that shape at every common
//!   size, in both appearances, and under the monochrome + ASCII caps.

use ratatui::{Terminal, backend::TestBackend};
use sakura_starter_core::i18n::EN;
use sakura_starter_core::model::Settings;
use sakura_starter_core::services::release_check::RemoteRelease;
use sakura_starter_core::services::updater::UpdatePlan;
use sakura_starter_tui::app::{AppState, CoreMsg};
use sakura_starter_tui::line::{paint_canvas_background, paint_default_foreground};
use sakura_starter_tui::screens::Screen;
use sakura_starter_tui::screens::update::UpdatePopupPhase;
use sakura_starter_tui::theme::ColorCap;
use std::path::PathBuf;

/// The shared test state: the default profile on a wide terminal, exactly
/// the construction path the running app takes (no Core tasks attached).
fn test_state() -> AppState {
    let (mut state, _rx) =
        AppState::for_renderer_tests(Settings::default(), ColorCap::TrueColor, false);
    state.set_size(118, 40);
    state
}

/// Paint one frame onto a `TestBackend` buffer and read it back as plain
/// text (every terminal cell, one line per row) — the assertion surface
/// the whole battery shares.
fn paint(
    state: &AppState,
    cols: u16,
    rows: u16,
    lines: &[sakura_starter_tui::line::Ln],
) -> String {
    let mut terminal = Terminal::new(TestBackend::new(cols, rows)).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            for (index, line) in lines.iter().enumerate().take(area.height as usize) {
                frame.render_widget(
                    line.render(),
                    ratatui::layout::Rect {
                        x: 0,
                        y: index as u16,
                        width: area.width,
                        height: 1,
                    },
                );
            }
            // The canvas fallback pass, exactly like the live painter's.
            if let Some(canvas_bg) = state.theme.canvas_bg {
                paint_canvas_background(frame.buffer_mut(), area, canvas_bg);
                paint_default_foreground(frame.buffer_mut(), area, state.theme.text);
            }
        })
        .unwrap();
    let mut out = String::new();
    for y in 0..rows {
        for x in 0..cols {
            out.push_str(
                terminal
                    .backend()
                    .buffer()
                    .cell((x, y))
                    .map(|c| c.symbol())
                    .unwrap_or(" "),
            );
        }
        out.push('\n');
    }
    out
}

/// The current screen as a painted plain-text frame.
fn render_to_string(state: &AppState) -> String {
    let lines = state.render_screen();
    paint(state, state.cols as u16, state.rows as u16, &lines)
}

/// The current screen as a raw painted buffer (for cell-level colour
/// assertions).
fn paint_frame(state: &AppState) -> ratatui::buffer::Buffer {
    let cols = state.cols as u16;
    let rows = state.rows as u16;
    let lines = state.render_screen();
    let mut terminal = Terminal::new(TestBackend::new(cols, rows)).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            for (index, line) in lines.iter().enumerate().take(rows as usize) {
                frame.render_widget(
                    line.render(),
                    ratatui::layout::Rect {
                        x: 0,
                        y: index as u16,
                        width: cols,
                        height: 1,
                    },
                );
            }
            if let Some(canvas_bg) = state.theme.canvas_bg {
                paint_canvas_background(frame.buffer_mut(), area, canvas_bg);
                paint_default_foreground(frame.buffer_mut(), area, state.theme.text);
            }
        })
        .unwrap();
    terminal.backend().buffer().clone()
}

/// A deterministic local update plan — an OLDER copy installed than this
/// running build, the exact shape the startup discovery finds.
fn local_update_plan() -> UpdatePlan {
    UpdatePlan {
        old_version: "0.0.9".into(),
        new_version: env!("CARGO_PKG_VERSION").into(),
        install_dir: PathBuf::from("/home/tester/Applications"),
        new_file_name: "SakuraStarter-0.1.0-x86_64.AppImage".into(),
        older_copies: vec![PathBuf::from(
            "/home/tester/Applications/SakuraStarter-0.0.9-x86_64.AppImage",
        )],
    }
}

/// A deterministic parked release — the remote check's found answer, with
/// its bilingual notes (`en:` lines survive the language filter).
fn remote_release() -> RemoteRelease {
    RemoteRelease {
        version: "0.2.0".into(),
        notes: vec![
            "en: the update center renders as its own centered page".into(),
            "en: the patch list windows and walks with the arrows".into(),
        ],
        asset_name: "SakuraStarter-0.2.0-x86_64.AppImage".into(),
        asset_url: "https://github.example.com/sakura/sakura-starter/releases/download/v0.2.0/SakuraStarter-0.2.0-x86_64.AppImage".into(),
        asset_size: Some(41_943_040),
    }
}

// ── 1. Every screen renders without panicking ──────────────────────────────

#[test]
fn every_screen_renders_without_panicking_at_80x24() {
    // The family floor: every shared shell page, every product-lifecycle
    // page and the update center's every phase paints a non-empty frame
    // that stays inside the terminal at the classic 80x24 size — no
    // panic, no overflow, whatever state the page carries.
    for screen in [
        Screen::Home,
        Screen::Settings,
        Screen::Shortcuts,
        Screen::About,
        Screen::Find,
        Screen::Setup,
        Screen::Install,
        Screen::Uninstall,
    ] {
        let mut state = test_state();
        state.screen = screen;
        // The Shortcuts reference is the About page's own sub-tab.
        if screen == Screen::Shortcuts {
            state.about.selected = 1;
        }
        state.set_size(80, 24);
        let lines = state.render_screen();
        assert!(!lines.is_empty(), "empty frame for {screen:?}");
        assert!(
            lines.len() <= 24,
            "{screen:?}: the frame stays inside the terminal"
        );
        for line in &lines {
            assert!(
                line.width() <= 80,
                "{screen:?}: row overflows: {}",
                line.plain()
            );
        }
    }
}

#[test]
fn the_update_center_renders_every_phase_at_80x24() {
    // The update center is its OWN DEDICATED PAGE — every phase the event
    // loop can park on (the check spinner, the found release, the local
    // offer, the busy run, the download with and without a known total,
    // the install move, the done note, the failure note) paints the
    // centered card under the tabs island without panicking, and the
    // frame stays bounded whatever the phase carries.
    let phases: Vec<UpdatePopupPhase> = vec![
        UpdatePopupPhase::Checking,
        UpdatePopupPhase::Available,
        UpdatePopupPhase::Offer,
        UpdatePopupPhase::Busy,
        UpdatePopupPhase::Downloading {
            received: 0,
            total: Some(100),
        },
        UpdatePopupPhase::Downloading {
            received: 21_432_192,
            total: Some(41_943_040),
        },
        UpdatePopupPhase::Downloading {
            received: 512,
            total: None,
        },
        UpdatePopupPhase::Installing,
        UpdatePopupPhase::Done("Version 0.1.0 replaced 0.0.9.".into()),
        UpdatePopupPhase::Failed("The update check failed. offline.".into()),
    ];
    for phase in phases {
        let mut state = test_state();
        state.update.local_plan = Some(local_update_plan());
        state.update.release = Some(remote_release());
        state.update.remote_plan = Some(local_update_plan());
        state.update.phase = phase.clone();
        state.set_size(80, 24);
        let lines = state.render_screen();
        assert!(!lines.is_empty(), "empty frame for {phase:?}");
        assert!(
            lines.len() <= 24,
            "{phase:?}: the frame stays inside the terminal"
        );
        for line in &lines {
            assert!(
                line.width() <= 80,
                "{phase:?}: row overflows: {}",
                line.plain()
            );
        }
        // The tabs island still OPENS the update page's frame (the map
        // row is reserved above the card at every phase).
        let rendered = render_to_string(&state);
        assert!(
            rendered.lines().next().unwrap().contains("tabs"),
            "{phase:?}: the tabs island opens the update page"
        );
    }
}

// ── 2. The sandwich contract ───────────────────────────────────────────────

#[test]
fn every_screen_sandwiches_its_content_between_the_two_shortcut_islands() {
    // The sandwich rule (the family frame contract): the tabs island
    // OPENS the frame — its titled top edge is the terminal's very first
    // row — and the page's own `tab shortcuts` island CLOSES it on the
    // last three rows, with the content between them and nothing hiding
    // under the foot island, at every common size.
    let sizes = [(118, 40), (100, 30), (80, 24), (60, 20), (44, 14)];
    for (cols, rows) in sizes {
        for screen in [
            Screen::Home,
            Screen::Settings,
            Screen::Shortcuts,
            Screen::About,
            Screen::Find,
            Screen::Setup,
            Screen::Install,
            Screen::Uninstall,
        ] {
            let mut state = test_state();
            state.screen = screen;
            if screen == Screen::Shortcuts {
                state.about.selected = 1;
            }
            state.set_size(cols, rows);
            let lines = state.render_screen();
            assert!(
                lines.len() <= rows,
                "{screen:?} at {cols}x{rows}: the frame stays inside the terminal"
            );
            for line in &lines {
                assert!(
                    line.width() <= cols,
                    "{screen:?} at {cols}x{rows}: row overflows: {}",
                    line.plain()
                );
            }
            // The tabs island opens the frame: its titled top edge is the
            // FIRST row, the map's content row follows, the island closes
            // on the third.
            let rendered = render_to_string(&state);
            let lines: Vec<&str> = rendered.lines().collect();
            assert!(
                lines[0].contains("tabs"),
                "{screen:?} at {cols}x{rows}: the tabs island opens the frame"
            );
            assert!(
                lines[1].contains("CTRL +"),
                "{screen:?} at {cols}x{rows}: the map's content row rides the island"
            );
            assert!(
                lines[2].trim_start().starts_with('╰'),
                "{screen:?} at {cols}x{rows}: the tabs island closes on its third row: {:?}",
                lines[2]
            );
            // The foot island closes the frame: its top edge sits three
            // rows from the bottom, titled `tab shortcuts`.
            let foot_top = lines
                .len()
                .checked_sub(3)
                .and_then(|index| lines.get(index).copied())
                .unwrap_or("");
            assert!(
                foot_top.contains("tab shortcuts"),
                "{screen:?} at {cols}x{rows}: the tab shortcuts island closes the frame: {foot_top:?}"
            );
            // Nothing renders UNDER the foot island: the row above its
            // top edge is never another island's OPENING edge (an island
            // that opens there would run underneath the foot).
            let above = lines
                .len()
                .checked_sub(4)
                .and_then(|index| lines.get(index).copied())
                .unwrap_or("");
            let has_box = lines.iter().any(|line| line.contains('╭'));
            if has_box {
                assert!(
                    above.trim_start().starts_with('╰') || !above.trim_start().starts_with('╭'),
                    "{screen:?} at {cols}x{rows}: a content island hides under the foot island: {above:?}"
                );
            }
        }
    }
}

#[test]
fn a_resize_never_corrupts_the_frame() {
    // The terminal changes size under the app all the time — every
    // re-render after a resize keeps the sandwich contract (the tabs
    // island still opens the frame, the foot island still closes it, no
    // row overflows), and shrinking then growing again restores a clean
    // frame (no stale rows, no double chrome).
    let mut state = test_state();
    for (cols, rows) in [(118, 40), (80, 24), (44, 14), (100, 30), (60, 20), (118, 40)] {
        state.set_size(cols, rows);
        let lines = state.render_screen();
        assert!(
            lines.len() <= rows,
            "{cols}x{rows}: the frame stays inside the terminal"
        );
        for line in &lines {
            assert!(
                line.width() <= cols,
                "{cols}x{rows}: row overflows: {}",
                line.plain()
            );
        }
        let rendered = render_to_string(&state);
        let rows_of: Vec<&str> = rendered.lines().collect();
        assert!(
            rows_of[0].contains("tabs"),
            "{cols}x{rows}: the tabs island still opens the frame"
        );
        assert!(
            rows_of[rows_of.len() - 3].contains("tab shortcuts"),
            "{cols}x{rows}: the foot island still closes the frame"
        );
    }
}

// ── 3. The Hamburger Navigation row ────────────────────────────────────────

#[test]
fn the_tabs_island_row_matches_its_plain_twin_at_every_width() {
    // The map's content row has ONE layout implementation: the styled
    // island and the plain `nav_map_line` twin can never drift, so the
    // rendered row (read inside the island chrome) IS the twin's answer
    // at every width and for every active page.
    for cols in [118usize, 80, 56, 46, 44] {
        for screen in [Screen::Home, Screen::Settings, Screen::About, Screen::Find] {
            let mut state = test_state();
            state.screen = screen;
            state.set_size(cols, 30);
            let rendered = render_to_string(&state);
            let content_row = rendered.lines().nth(1).expect("the map's content row");
            // Read the row inside the island's `│ … │` chrome and strip
            // the centering gap and tail pad.
            let inner = content_row
                .strip_prefix('│')
                .and_then(|rest| rest.strip_suffix('│'))
                .unwrap_or(content_row)
                .trim();
            assert_eq!(
                inner,
                sakura_starter_tui::screens::nav_map_line(cols, &EN, screen),
                "{screen:?} at {cols} cols: the island row must equal its plain twin"
            );
        }
    }
}

#[test]
fn the_navigation_row_names_the_registry_destinations_with_the_active_page_braced() {
    // v0.9.89: the chord family LEADS the row once (`CTRL +`), the page
    // destinations ride the shared sidebar registry's own order and the
    // find chord closes the END — and the ACTIVE page's name wears the
    // braces. At 118 columns every Starter destination fits in full
    // words, so no ellipsis lands.
    let mut state = test_state();
    state.screen = Screen::Home;
    state.set_size(118, 40);
    let rendered = render_to_string(&state);
    let map_row = rendered.lines().nth(1).unwrap();
    assert!(
        map_row.contains("CTRL + 1 {show} ~ 2 settings ~ 3 about ~ f find"),
        "the Home-active map: {map_row}"
    );

    // The braces follow the ACTIVE page — Settings wears them on its own
    // screen and Home drops them.
    state.screen = Screen::Settings;
    let rendered = render_to_string(&state);
    let map_row = rendered.lines().nth(1).unwrap();
    assert!(
        map_row.contains("CTRL + 1 show ~ 2 {settings} ~ 3 about ~ f find"),
        "the Settings-active map: {map_row}"
    );

    // The About page (and its Shortcuts sub-tab) braces the third
    // destination.
    state.screen = Screen::About;
    let rendered = render_to_string(&state);
    let map_row = rendered.lines().nth(1).unwrap();
    assert!(
        map_row.contains("3 {about}"),
        "the About-active map: {map_row}"
    );

    // The Find screen highlights the find WORD itself — the lead of its
    // own trailing chord.
    state.screen = Screen::Find;
    let rendered = render_to_string(&state);
    let map_row = rendered.lines().nth(1).unwrap();
    assert!(
        map_row.contains("f {find}"),
        "the Find-active map braces the find word: {map_row}"
    );
}

#[test]
fn the_navigation_row_abbreviates_before_dropping_entries() {
    // v0.9.88's ladder, on the Starter's own three-entry row: while the
    // full words fit (56 columns is enough — the row is never cut), they
    // stay; once they cannot, the names ABBREVIATE (`2 set`, `3 abt`) so
    // every destination stays visible; only below that do trailing
    // entries give way behind the ASCII-safe ellipsis, dropped whole —
    // and the find chord never leaves the row.
    let mut state = test_state();
    state.screen = Screen::Home;

    // 56 columns: the full row (47 cells) fits the island's inner width.
    state.set_size(56, 20);
    let rendered = render_to_string(&state);
    let map_row = rendered.lines().nth(1).unwrap();
    assert!(
        map_row.contains("2 settings"),
        "56 cols keeps the full word: {map_row}"
    );
    assert!(!map_row.contains("..."), "nothing is cut at 56 cols");

    // 46 columns: the full words no longer fit — the abbreviations take
    // over and ALL THREE destinations stay visible.
    state.set_size(46, 20);
    let rendered = render_to_string(&state);
    let map_row = rendered.lines().nth(1).unwrap();
    assert!(
        map_row.contains("CTRL + 1 {show} ~ 2 set ~ 3 abt ~ f find"),
        "46 cols abbreviates with every destination visible: {map_row}"
    );

    // 40 columns: even the abbreviated row cannot hold every entry — the
    // trailing destination drops WHOLE behind the ellipsis and the find
    // chord keeps its place at the end.
    state.set_size(40, 20);
    let rendered = render_to_string(&state);
    let map_row = rendered.lines().nth(1).unwrap();
    assert!(
        map_row.contains("1 {show}"),
        "the leading destination survives: {map_row}"
    );
    assert!(map_row.contains("..."), "the cut is honest: {map_row}");
    assert!(
        map_row.contains("f find"),
        "the find chord closes the row at every width: {map_row}"
    );
    assert!(
        !map_row.contains("set abt"),
        "an entry is dropped whole, never half-cut: {map_row}"
    );
}

#[test]
fn the_active_page_brace_follows_the_registry_chords() {
    // The Ctrl+digit chords walk the SAME registry the map renders from —
    // dispatching Ctrl+2 moves the braces onto settings, Ctrl+1 back onto
    // home, and the About chord (Ctrl+3) lands on the About page's own
    // About face (not the Shortcuts sub-tab).
    let (mut state, _rx) = test_state_with_receiver();
    state.set_size(118, 40);
    assert!(state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::CtrlDigit(2)));
    assert_eq!(state.screen, Screen::Settings);
    let rendered = render_to_string(&state);
    assert!(
        rendered.lines().nth(1).unwrap().contains("2 {settings}"),
        "the brace follows the chord: {}",
        rendered.lines().nth(1).unwrap()
    );

    assert!(state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::CtrlDigit(1)));
    assert_eq!(state.screen, Screen::Home);
    let rendered = render_to_string(&state);
    assert!(
        rendered.lines().nth(1).unwrap().contains("1 {show}"),
        "Ctrl+1 re-braces the first tab"
    );

    assert!(state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::CtrlDigit(3)));
    assert_eq!(state.screen, Screen::About);
    assert_eq!(state.about.selected, 0, "Ctrl+3 opens the About face");
    let rendered = render_to_string(&state);
    assert!(
        rendered.lines().nth(1).unwrap().contains("3 {about}"),
        "Ctrl+3 braces about"
    );
}

/// `test_state` with the CoreMsg receiver kept for the interaction tests.
fn test_state_with_receiver() -> (AppState, tokio::sync::mpsc::UnboundedReceiver<CoreMsg>) {
    AppState::for_renderer_tests(Settings::default(), ColorCap::TrueColor, false)
}

// ── 4. Light/Dark painting ─────────────────────────────────────────────────

#[test]
fn light_appearance_leaves_no_default_foreground_cells() {
    // v0.9.7 regression guard: a terminal configured for a dark session
    // reports its default foreground as a light colour; against the
    // painted light canvas every default-fg cell was invisible (the Find
    // query, the frame brand, plain rows). The paint pass must resolve
    // ALL of them to the theme's text colour.
    let mut light_settings = Settings::default();
    light_settings.appearance = "light".into();
    let (mut light, _) = AppState::for_renderer_tests(
        light_settings,
        ColorCap::TrueColor,
        false,
    );
    light.screen = Screen::Find;
    light.find.query = "theme".into();
    light.set_size(118, 40);
    let buffer = paint_frame(&light);
    let reset_fg = buffer
        .content
        .iter()
        .filter(|cell| cell.fg == ratatui::style::Color::Reset)
        .count();
    assert_eq!(
        reset_fg, 0,
        "light mode must repaint every default-fg cell with the resolved text colour"
    );
}

#[test]
fn both_appearances_paint_one_background_by_default() {
    // v0.9.13: BOTH appearances ship the "custom" terminal background —
    // the light/dark toggle flips the palette, never the painting. The
    // painted colour is ONE surface everywhere (the canvas); switching
    // the per-appearance choice to "default" makes that appearance
    // transparent again (the terminal's own background shows through).
    for appearance in ["dark", "light"] {
        let mut settings = Settings::default();
        settings.appearance = appearance.into();
        let (mut state, _) = AppState::for_renderer_tests(settings, ColorCap::TrueColor, false);
        state.screen = Screen::Settings;
        state.set_size(118, 40);
        let buffer = paint_frame(&state);
        let painted: Vec<ratatui::style::Color> = buffer
            .content
            .iter()
            .map(|cell| cell.bg)
            .filter(|bg| *bg != ratatui::style::Color::Reset)
            .collect();
        assert!(
            !painted.is_empty(),
            "{appearance} paints its own background by default"
        );
        // ONE background colour: every painted cell carries the same value.
        assert!(
            painted.iter().all(|bg| *bg == painted[0]),
            "{appearance} must paint a single unified background, found {:?}",
            painted.iter().collect::<std::collections::HashSet<_>>()
        );
        // The transparent choice restores the terminal's own background.
        let mut transparent = state;
        if appearance == "light" {
            transparent.settings.tui_terminal_background_light = "default".into();
        } else {
            transparent.settings.tui_terminal_background_dark = "default".into();
        }
        transparent.refresh_theme();
        let buffer = paint_frame(&transparent);
        assert!(
            buffer
                .content
                .iter()
                .all(|cell| cell.bg == ratatui::style::Color::Reset),
            "{appearance} default keeps the terminal's background"
        );
    }
}

#[test]
fn light_appearance_paints_the_text_spans_on_the_island_surface() {
    // The paint pass colours the ACTUAL text spans (the island surface
    // rides every span through `box_row`), not only the trailing
    // padding — a Light frame must carry its island surface behind the
    // words themselves.
    let mut settings = Settings::default();
    settings.appearance = "light".into();
    let (mut state, _) = AppState::for_renderer_tests(settings, ColorCap::TrueColor, false);
    state.screen = Screen::Settings;
    state.set_size(118, 40);
    let lines = state.render_screen();
    let island = state.theme.island_bg.expect("Light has an Island surface");
    assert!(
        lines
            .iter()
            .flat_map(|line| line.spans.iter())
            .any(|span| span.text.contains("Theme") && span.style.bg == Some(island)),
        "Light mode must paint the actual text spans, not only trailing padding"
    );
}

// ── 5. Mono + ASCII ────────────────────────────────────────────────────────

#[test]
fn monochrome_and_ascii_modes_stay_within_their_constraints() {
    // The terminal floor: a monochrome terminal with the ASCII glyph set
    // renders ONLY ASCII symbols with Reset colours — no box-drawing
    // glyphs, no colour escapes, nothing a dumb terminal cannot show.
    let (mut mono, _) =
        AppState::for_renderer_tests(Settings::default(), ColorCap::Mono, true);
    mono.screen = Screen::Settings;
    mono.set_size(80, 24);
    let buffer = paint_frame(&mono);
    for cell in buffer.content.iter() {
        let symbol = cell.symbol();
        assert!(
            symbol.chars().all(|c| c.is_ascii()),
            "non-ASCII glyph in ASCII mode: {symbol:?}"
        );
        assert_eq!(cell.fg, ratatui::style::Color::Reset);
        assert_eq!(cell.bg, ratatui::style::Color::Reset);
    }
    // The frame keeps its sandwich shape in the fallback set too: the
    // ASCII island titles still open and close the frame.
    let rendered = render_to_string(&mono);
    let rows: Vec<&str> = rendered.lines().collect();
    assert!(rows[0].contains("tabs"), "the ASCII tabs island opens the frame");
    assert!(
        rows[rows.len() - 3].contains("tab shortcuts"),
        "the ASCII foot island closes the frame"
    );
}

// ── 6. The screens' own content ────────────────────────────────────────────

#[test]
fn the_showcase_page_carries_the_element_samples() {
    // The first tab's live element reference: the intro line rides the
    // nested ISLAND sample (the titled box), the six interactive sample
    // rows follow, and the page's own foot island closes the frame.
    let mut state = test_state();
    state.screen = Screen::Home;
    let rendered = render_to_string(&state);
    // The nested island sample: its title bar and the intro body.
    assert!(rendered.contains("Island & title bar"), "the island sample is titled");
    assert!(rendered.contains("One live sample"), "the intro rides the island body");
    // The six sample rows, in list order.
    assert!(rendered.contains("Button"));
    assert!(rendered.contains("Toggle"));
    assert!(rendered.contains("Slider"));
    assert!(rendered.contains("Input box"));
    assert!(rendered.contains("Dropdown"));
    assert!(rendered.contains("Progress"));
    // The page's own island carries its pairs, joined by the shared `~`
    // separator, BELOW the map.
    let foot = rendered
        .lines()
        .find(|line| line.contains("Enter try"))
        .expect("the showcase foot island's content row");
    assert!(foot.contains('~'), "the pairs ride the shared separator");
    assert!(
        rendered.find("CTRL + 1").unwrap() < rendered.find("Enter try").unwrap(),
        "the tabs map sits above the page's own island"
    );
}

#[test]
fn the_settings_page_lists_the_shared_personalization_family() {
    // The Starter's Settings page carries the shared PERSONALIZATION
    // family alone — the same rows the GUI Settings page's first tab
    // owns (theme, appearance, material, controls), plus the terminal's
    // own presentation rows (the terminal background and the glyph set)
    // and the numeric dials whose Enter opens the bottom-line editor.
    let mut state = test_state();
    state.screen = Screen::Settings;
    state.set_size(118, 40);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("[ Personalization ]"), "the single tab");
    assert!(rendered.contains("Theme"));
    assert!(rendered.contains("Mode"));
    assert!(rendered.contains("Material style"));
    assert!(rendered.contains("Terminal background"));
    assert!(
        rendered.contains("< custom >"),
        "the shipped terminal background paints (v0.9.13 ships custom)"
    );
    assert!(rendered.contains("ASCII mode"));
    assert!(rendered.contains("Font size"));
    // The bottom-line editor opens on the numeric dial's Enter — seeded
    // with the current value, closed by Esc without saving.
    let (mut state, _rx) = test_state_with_receiver();
    state.screen = Screen::Settings;
    state.set_size(118, 40);
    for _ in 0..13 {
        assert!(state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::Down));
    }
    assert!(
        state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::Enter),
        "Enter on the Font size row opens the editor"
    );
    assert!(state.settings_nav.edit.is_some(), "the editor is open");
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains("Font size (11-20):"),
        "the editor line states its accepted range: {rendered}"
    );
    assert!(
        rendered.contains(&state.settings.font_size.to_string()),
        "the editor seeds the current value"
    );
    assert!(
        state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::Esc),
        "Esc closes the editor"
    );
    assert!(state.settings_nav.edit.is_none());
}

#[test]
fn the_shortcuts_reference_lists_the_shared_registry() {
    // The Shortcuts reference is generated from the SAME registry the
    // chords dispatch through — identical bindings, identical
    // descriptions — plus the terminal's own quick-quit alias. The
    // Ctrl+digit rows name the Starter's three sidebar destinations.
    let mut state = test_state();
    state.screen = Screen::Shortcuts;
    state.about.selected = 1;
    state.set_size(118, 40);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("REGISTERED SHORTCUTS"));
    assert!(rendered.contains("Ctrl+F"));
    assert!(rendered.contains("Ctrl+Q"));
    assert!(rendered.contains("Ctrl+0"));
    assert!(rendered.contains("Ctrl+1"));
    assert!(rendered.contains("Ctrl+2"));
    assert!(rendered.contains("Ctrl+3"));
    assert!(rendered.contains("Ctrl+Shift+S"));
    assert!(rendered.contains("quick-quit alias"));
}

#[test]
fn the_about_page_lists_the_lifecycle_actions_in_order() {
    // The About action row mirrors the GUI page: Install, then Uninstall
    // — and the Switch button is a FULL-BUILD affordance, so a
    // single-frontend build's row ends at Uninstall. The identity block
    // leads with the brand line and the facts follow.
    let mut state = test_state();
    state.screen = Screen::About;
    state.set_size(118, 40);
    let rendered = render_to_string(&state);
    let install = rendered.find("Install").unwrap();
    let uninstall = rendered.find("Uninstall").unwrap();
    if sakura_starter_core::cli::BUILD_VARIANT == sakura_starter_core::cli::BuildVariant::Both {
        let switch = rendered.find("Switch to GUI").unwrap();
        assert!(install < uninstall && uninstall < switch);
    } else {
        assert!(install < uninstall);
        assert!(
            !rendered.contains("Switch to GUI"),
            "a single-frontend build offers no sibling to switch to"
        );
    }
    assert!(rendered.contains("Version"));
    assert!(rendered.contains("Platform"));
    assert!(rendered.contains("Distribution"));

    // v0.9.83's three-face rule: while a subject waits on the update
    // center the FIRST button wears its Update face.
    state.update.local_plan = Some(local_update_plan());
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains("[ Update ]"),
        "a waiting update lights the Update face: {rendered}"
    );
}

#[test]
fn the_find_page_renders_the_query_the_kinds_and_the_results() {
    // The rebuilt Find page (v0.9.92, GUI parity): the query island with
    // the live cursor and the kind toggles, the results island with the
    // live count, one row per result in the GUI's own shape (label left,
    // the kind chip on the right edge).
    let mut state = test_state();
    state.screen = Screen::Find;
    state.find.query = "theme".into();
    state.set_size(118, 40);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("theme"), "the typed query renders");
    assert!(rendered.contains("[PAGE]"), "the kind chip wears brackets while on");
    assert!(rendered.contains("Results ~ 2"), "the live count rides the island title");
    assert!(rendered.contains("Theme and surfaces"), "a settings hit renders");
    assert!(rendered.contains("PAGE ~ Settings"), "the kind chip rides the right edge");
    // An empty needle shows every entry — the count follows the index
    // honestly (every page, section and settings row the shared index
    // carries).
    state.find.query.clear();
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains(&format!("Results ~ {}", state.search_entries().len())),
        "the count follows the needle: {rendered}"
    );
}

#[test]
fn the_setup_page_renders_the_gate_pair_and_the_shared_choices() {
    // v0.9.95: the Setup page is the NOT-INSTALLED boot gate — the
    // requirement columns (one head per class, every row the name and
    // its installed state), the SHARED choices only (the Theme ring and
    // — in the full build — the Default interface), and the gate's own
    // Install / Live pair with LIVE armed (§22.10: the heavy primary is
    // never implicitly active).
    let mut state = test_state();
    state.screen = Screen::Setup;
    state.set_size(118, 40);
    state.setup.requirements =
        sakura_starter_core::services::requirements::collect_requirements();
    state.setup.focus = sakura_starter_tui::screens::setup::SetupFocus::Actions;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("MUST BE INSTALLED"), "the first class column");
    assert!(rendered.contains("Theme <"), "the shared Theme choice");
    if sakura_starter_core::cli::BUILD_VARIANT == sakura_starter_core::cli::BuildVariant::Both {
        assert!(
            rendered.contains("Default interface <"),
            "the shared interface choice rides the full build"
        );
    } else {
        assert!(
            !rendered.contains("Default interface"),
            "a single-frontend build offers no interface choice"
        );
    }
    assert!(rendered.contains("Install"), "the gate's Install arm");
    assert!(
        rendered.contains("[ Live ]"),
        "Live is armed on entry (the safe default)"
    );
    assert!(
        !rendered.contains("Material style"),
        "the GUI-only material choice never rides the terminal setup"
    );
    assert!(
        !rendered.contains("Language"),
        "the GUI-only language choice never rides the terminal setup"
    );
}

#[test]
fn the_install_page_carries_the_dialogs_checkbox_family() {
    // The dedicated Install page is the GUI install dialog's terminal
    // twin: the WHERE/INTEGRATION/KEEP UPDATED sections, the checkbox
    // family the shared backend consumes, the folder ring on its row and
    // the Cancel / Confirm pair (CANCEL armed — §22.10).
    let mut state = test_state();
    state.screen = Screen::Install;
    state.set_size(118, 40);
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Where the app lands"));
    assert!(rendered.contains("[x] Copy the application into your home folder"));
    assert!(rendered.contains("< ~/Applications >"));
    assert!(rendered.contains("Add to launcher"));
    assert!(rendered.contains("Add to PATH"));
    assert!(rendered.contains("Move the running copy to the trash"));
    assert!(rendered.contains("Look for updates"));
    assert!(rendered.contains("Cancel"));
    assert!(rendered.contains("Confirm"));
}

#[test]
fn the_uninstall_page_lists_the_items_and_the_backup_switch() {
    // The dedicated Uninstall page is the GUI page's terminal twin: the
    // per-item checkbox list with the size and the first path, the
    // backup switch and the Cancel / Confirm pair. The items are seeded
    // directly (the page's own discovery walk belongs to the
    // interaction battery, which sandboxes HOME).
    let mut state = test_state();
    state.screen = Screen::Uninstall;
    state.set_size(118, 40);
    state.uninstall.items = vec![
        sakura_starter_core::services::cleaner::CleanupItem {
            id: "config".to_string(),
            paths: vec![PathBuf::from("/home/tester/.config/SakuraSuit/sakura_starter")],
            exists: true,
            size_bytes: 842,
        },
        sakura_starter_core::services::cleaner::CleanupItem {
            id: "cache".to_string(),
            paths: vec![PathBuf::from("/home/tester/.cache/SakuraSuit/sakura_starter")],
            exists: true,
            size_bytes: 0,
        },
    ];
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Removable items"));
    assert!(rendered.contains("[ ]"), "the per-item checkboxes render");
    assert!(rendered.contains("842 B"), "the size rides the row");
    assert!(rendered.contains("/home/tester/.config/SakuraSuit/sakura_starter"));
    assert!(rendered.contains("Backup"));
    assert!(rendered.contains("(b)"), "the backup quick chord is advertised");
    assert!(rendered.contains("Cancel"));
    assert!(rendered.contains("Confirm"));
}

// ── 7. The update center's content ─────────────────────────────────────────

#[test]
fn the_update_page_offers_the_local_plan_with_the_bundled_patch_list() {
    // v0.9.86: the startup local offer — the page asks its one question
    // with the patch list cut from the changelog BUNDLED INTO the binary
    // (the GUI's own dialog) and the destination line above the ✓/✗ row.
    // v0.9.87: the update is its OWN DEDICATED PAGE — the home screen
    // behind it no longer renders.
    let mut state = test_state();
    state.update.local_plan = Some(local_update_plan());
    state.update.phase = UpdatePopupPhase::Offer;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Update the installed version"));
    assert!(rendered.contains("0.0.9"), "the question names the old version");
    assert!(rendered.contains("What's new"));
    assert!(
        rendered.contains("— "),
        "a changelog version headline rides the patch list"
    );
    assert!(rendered.contains("/home/tester/Applications"));
    assert!(rendered.contains("[ Enter ✓ Update ]"));
    assert!(rendered.contains("[ Esc ✗ No ]"));
    assert!(
        rendered.lines().next().unwrap().contains("tabs"),
        "the tabs island opens the update page"
    );
    assert!(
        !rendered.contains("Interfaces"),
        "the home screen no longer renders behind the update page"
    );
}

#[test]
fn the_update_page_carries_each_phase_own_content() {
    // Every phase's OWN face: the check spinner with its source line, the
    // found release's headline + version + asset, the busy run keeping
    // the whole offer visible under its spinner, the download's bar and
    // byte note, the install move, and the outcome notes with their
    // Close action.
    let mut state = test_state();

    state.update.phase = UpdatePopupPhase::Checking;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Check for updates"), "the checking title");
    assert!(rendered.contains("Looking for an update"));
    assert!(rendered.contains("[ Esc ✗ No ]"), "the check can be dismissed");

    state.update.release = Some(remote_release());
    state.update.remote_plan = Some(local_update_plan());
    state.update.phase = UpdatePopupPhase::Available;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("[ An update is available ]"));
    assert!(rendered.contains("0.2.0"));
    assert!(rendered.contains("40.0 MB"), "the asset size rides the card");
    assert!(rendered.contains("the update center renders as its own centered page"));

    state.update.local_plan = Some(local_update_plan());
    state.update.phase = UpdatePopupPhase::Busy;
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains("0.0.9"),
        "the busy run keeps the offer's question visible"
    );
    assert!(rendered.contains("What's new"));
    assert!(rendered.contains("Updating"));

    state.update.phase = UpdatePopupPhase::Downloading {
        received: 21_432_192,
        total: Some(41_943_040),
    };
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Downloading the update"));
    assert!(rendered.contains("51%"), "the bar's percentage rides the row");
    assert!(rendered.contains("20.4 of 40.0 MB"));

    state.update.phase = UpdatePopupPhase::Downloading {
        received: 512,
        total: None,
    };
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains("Downloading the update"),
        "an unknown total still explains itself"
    );

    state.update.phase = UpdatePopupPhase::Installing;
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Installing the update"));

    state.update.phase = UpdatePopupPhase::Done("Version 0.1.0 replaced 0.0.9.".into());
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Version 0.1.0 replaced 0.0.9."));
    assert!(rendered.contains("[ Enter ✗ Close ]"));

    state.update.phase =
        UpdatePopupPhase::Failed("The update check failed. offline.".into());
    let rendered = render_to_string(&state);
    assert!(rendered.contains("The update check failed. offline."));
    assert!(rendered.contains("[ Enter ✗ Close ]"));
}

#[test]
fn the_update_page_keys_accept_and_decline_the_local_offer() {
    // Enter accepts the waiting local plan by POSTING the message (the
    // work never runs on the key path); Esc declines for this session
    // (the subject stays, so the About button keeps its Update face);
    // the busy phases keep the ✓/✗ keys inert (the GUI's disabled
    // buttons).
    let (mut state, mut rx) = test_state_with_receiver();
    state.set_size(118, 40);
    state.update.local_plan = Some(local_update_plan());
    state.update.phase = UpdatePopupPhase::Offer;
    assert!(state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::Enter));
    assert!(
        matches!(
            rx.try_recv(),
            Ok(CoreMsg::RunUpdateLocalInstall(_))
        ),
        "Enter accepts the waiting plan by message"
    );

    state.update.phase = UpdatePopupPhase::Offer;
    assert!(state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::Esc));
    assert!(
        !state.update.phase.open(),
        "Esc hides the page for this session"
    );
    assert!(
        state.update.waits(),
        "the declined subject stays for the About Update face"
    );

    // The busy phases keep the keys inert — no way out mid-download.
    state.update.phase = UpdatePopupPhase::Downloading {
        received: 10,
        total: Some(100),
    };
    assert!(state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::Esc));
    assert!(state.update.phase.open(), "no way out mid-download");
    let rendered = render_to_string(&state);
    assert!(rendered.contains("Downloading the update"));
}

#[test]
fn the_update_page_is_modal_while_open() {
    // While a phase is open, plain keys route to the update page — the
    // screen behind never reacts (the GUI's modal shield): the About
    // page's own `u` chord never posts its check while the update owns
    // the stage.
    let (mut state, mut rx) = test_state_with_receiver();
    state.screen = Screen::About;
    state.set_size(118, 40);
    state.update.local_plan = Some(local_update_plan());
    state.update.phase = UpdatePopupPhase::Offer;
    let selected_before = state.about.focus_row;
    assert!(state.dispatch_key_for_tests(sakura_starter_tui::term::TuiKey::Char('u')));
    assert_eq!(
        state.about.focus_row, selected_before,
        "the update page owns the keyboard while it is open"
    );
    assert!(
        matches!(rx.try_recv(), Err(tokio::sync::mpsc::error::TryRecvError::Empty)),
        "the About check never fires behind the modal update page"
    );
    assert!(state.update.phase.open(), "the phase survives the stray key");
}

// ── 8. The error toast ─────────────────────────────────────────────────────

#[test]
fn the_error_toast_lands_on_the_frame_tail_and_keeps_the_map_visible() {
    // The transient status line is ERROR-ONLY and lands on the frame's
    // LAST line for three seconds — the tabs map at the TOP stays fully
    // visible under every error (the v0.9.89 flip kept that promise).
    //
    // NOTE (a known family wart, reported not pinned): the toast
    // replaces the frame's last line, which since v0.9.89 is the foot
    // island's CLOSING EDGE — the intended "contextual row" replacement
    // predates the foot island's three-row chrome, so a live error eats
    // the foot's bottom border for its three seconds. The battery pins
    // only the contract both sides agree on: the message renders, the
    // map stays intact, the frame stays bounded.
    let mut state = test_state();
    state.status_message("boom: the save failed");
    let lines = state.render_screen();
    assert!(
        lines.len() <= state.rows,
        "the toast never grows the frame past the terminal"
    );
    for line in &lines {
        assert!(
            line.width() <= state.cols,
            "the toast never widens a row: {}",
            line.plain()
        );
    }
    let rendered = render_to_string(&state);
    assert!(
        rendered.contains("boom: the save failed"),
        "the error text renders on the frame"
    );
    let rows: Vec<&str> = rendered.lines().collect();
    assert!(
        rows[0].contains("tabs"),
        "the tabs island stays intact above every error"
    );
    assert!(
        rows[1].contains("CTRL +"),
        "the map's row stays visible under every error"
    );
}
