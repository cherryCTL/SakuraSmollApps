//! Renders the TUI screens as plain-text snapshots (no escape sequences)
//! and prints them to stdout. Used for visual review and regression diffs:
//!
//! ```text
//! cargo run -p sakura-starter-tui --example render_snapshot -- 118 40
//! ```
//!
//! The view list walks the Starter's own screens — the shared shell pages
//! (Showcase, Settings, Shortcuts, About, Find), the three product-lifecycle
//! pages (Setup, Install, Uninstall) and the update center's every phase
//! (Checking, Available, Offer, Busy, Downloading, Installing, Done,
//! Failed) — so one run reviews the whole terminal frontend.

use ratatui::{Terminal, backend::TestBackend};
use sakura_starter_core::model::Settings;
use sakura_starter_core::services::release_check::RemoteRelease;
use sakura_starter_core::services::updater::UpdatePlan;
use sakura_starter_tui::app::AppState;
use sakura_starter_tui::screens::Screen;
use sakura_starter_tui::screens::update::UpdatePopupPhase;
use sakura_starter_tui::theme::ColorCap;
use std::path::PathBuf;

/// A deterministic local update plan — an OLDER copy installed than this
/// running build, exactly the shape the startup discovery finds.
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

/// A deterministic parked release — the remote check's found answer.
fn remote_release() -> RemoteRelease {
    RemoteRelease {
        version: "0.2.0".into(),
        notes: vec![
            "en: the update center's every phase renders as its own page".into(),
            "en: the patch list windows and walks with the arrows".into(),
            "fa: فهرست تغییرات همین صفحه می‌ماند".into(),
        ],
        asset_name: "SakuraStarter-0.2.0-x86_64.AppImage".into(),
        asset_url: "https://github.example.com/sakura-starter/releases/download/v0.2.0/SakuraStarter-0.2.0-x86_64.AppImage".into(),
        asset_size: Some(41_943_040),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cols: u16 = args.first().and_then(|v| v.parse().ok()).unwrap_or(118);
    let rows: u16 = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(40);

    // The view list — every Starter screen plus the update center's every
    // phase. Each view names the state flags the real entry paths set.
    #[derive(Clone, Copy, PartialEq)]
    enum View {
        Showcase,
        Settings,
        Shortcuts,
        About,
        Find,
        Setup,
        Install,
        InstallPrompt,
        Uninstall,
        UpdateChecking,
        UpdateAvailable,
        UpdateOffer,
        UpdateBusy,
        UpdateDownloading,
        UpdateInstalling,
        UpdateDone,
        UpdateFailed,
    }
    for view in [
        View::Showcase,
        View::Settings,
        View::Shortcuts,
        View::About,
        View::Find,
        View::Setup,
        View::Install,
        View::InstallPrompt,
        View::Uninstall,
        View::UpdateChecking,
        View::UpdateAvailable,
        View::UpdateOffer,
        View::UpdateBusy,
        View::UpdateDownloading,
        View::UpdateInstalling,
        View::UpdateDone,
        View::UpdateFailed,
    ] {
        let (mut state, _rx) =
            AppState::for_renderer_tests(Settings::default(), ColorCap::TrueColor, false);
        state.set_size(cols as usize, rows as usize);

        // The screens whose entry side effects populate their state get the
        // same treatment here so the snapshot shows the real page.
        state.screen = match view {
            View::Showcase => Screen::Home,
            View::Settings => Screen::Settings,
            // The Shortcuts reference is the About page's own sub-tab.
            View::Shortcuts => {
                state.screen = Screen::About;
                state.about.selected = 1;
                Screen::Shortcuts
            }
            View::About => {
                state.about.installed = sakura_starter_core::services::updater::is_installed();
                Screen::About
            }
            View::Find => {
                state.find.query = "theme".into();
                state.find.selected = 0;
                state.find.top = 0;
                Screen::Find
            }
            // The Setup page collects its requirement manifest on entry.
            View::Setup => {
                state.setup.requirements =
                    sakura_starter_core::services::requirements::collect_requirements();
                Screen::Setup
            }
            View::Install | View::InstallPrompt => Screen::Install,
            // The Uninstall page discovers its cleanup items on entry.
            View::Uninstall => {
                state.uninstall.items =
                    sakura_starter_core::services::cleaner::discover_cleanup_items();
                if let Some(first) = state
                    .uninstall
                    .items
                    .iter()
                    .position(|item| item.exists)
                {
                    state.uninstall.selected_row = first;
                }
                Screen::Uninstall
            }
            // The update center — an open phase OWNS the whole screen.
            _ => Screen::Home,
        };
        let title = match view {
            View::Showcase => "Showcase",
            View::Settings => "Settings",
            View::Shortcuts => "Shortcuts",
            View::About => "About",
            View::Find => "Find",
            View::Setup => "Setup",
            View::Install => "Install",
            View::InstallPrompt => "Install · folder prompt",
            View::Uninstall => "Uninstall",
            View::UpdateChecking => "Update · Checking",
            View::UpdateAvailable => "Update · Available",
            View::UpdateOffer => "Update · Offer (local plan)",
            View::UpdateBusy => "Update · Busy (local run)",
            View::UpdateDownloading => "Update · Downloading",
            View::UpdateInstalling => "Update · Installing",
            View::UpdateDone => "Update · Done",
            View::UpdateFailed => "Update · Failed",
        };

        // The update center's phases, constructed directly on the state —
        // the same values the event loop's messages set.
        match view {
            View::UpdateChecking => {
                state.update.phase = UpdatePopupPhase::Checking;
                state.update.check_busy = true;
            }
            View::UpdateAvailable => {
                state.update.release = Some(remote_release());
                state.update.remote_plan = Some(local_update_plan());
                state.update.phase = UpdatePopupPhase::Available;
            }
            View::UpdateOffer | View::UpdateBusy => {
                state.update.local_plan = Some(local_update_plan());
                state.update.phase = if view == View::UpdateOffer {
                    UpdatePopupPhase::Offer
                } else {
                    UpdatePopupPhase::Busy
                };
            }
            View::UpdateDownloading => {
                state.update.release = Some(remote_release());
                state.update.remote_plan = Some(local_update_plan());
                state.update.phase = UpdatePopupPhase::Downloading {
                    received: 21_432_192,
                    total: Some(41_943_040),
                };
            }
            View::UpdateInstalling => {
                state.update.release = Some(remote_release());
                state.update.remote_plan = Some(local_update_plan());
                state.update.phase = UpdatePopupPhase::Installing;
            }
            View::UpdateDone => {
                state.update.phase = UpdatePopupPhase::Done(
                    sakura_starter_core::i18n::EN.update_done_note(
                        "0.0.9",
                        "0.1.0",
                        "/home/tester/Applications/SakuraStarter-0.1.0-x86_64.AppImage",
                        true,
                        true,
                        true,
                    ),
                );
            }
            View::UpdateFailed => {
                state.update.phase = UpdatePopupPhase::Failed(format!(
                    "{} the download could not be started",
                    sakura_starter_core::i18n::EN.update_check_failed
                ));
            }
            _ => {}
        }
        // The Install page's custom-folder prompt rides the page's last
        // line while open (the same state the `c` chord sets).
        if view == View::InstallPrompt {
            state.install.selected = sakura_starter_tui::screens::install::InstallRow::Folder;
            state.install.picker = true;
            state.install.prompt = Some("~/MyApps".into());
        }

        let lines = state.render_screen();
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
                if let Some(canvas_bg) = state.theme.canvas_bg {
                    sakura_starter_tui::line::paint_canvas_background(
                        frame.buffer_mut(),
                        area,
                        canvas_bg,
                    );
                    sakura_starter_tui::line::paint_default_foreground(
                        frame.buffer_mut(),
                        area,
                        state.theme.text,
                    );
                }
            })
            .unwrap();
        println!("══ {title} ({cols}x{rows}) ══");
        for y in 0..rows {
            let mut row = String::new();
            for x in 0..cols {
                row.push_str(
                    terminal
                        .backend()
                        .buffer()
                        .cell((x, y))
                        .map(|c| c.symbol())
                        .unwrap_or(" "),
                );
            }
            println!("{}", row.trim_end());
        }
        println!();
    }
}
