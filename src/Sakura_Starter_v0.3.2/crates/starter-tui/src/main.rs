//! Sakura Starter — the terminal frontend binary (Blueprint §22).
//!
//! Started directly (equivalent to `sakura-starter --tui`) or through the
//! launcher. Never initialises Dioxus, a WebView or any GUI-only service.
//! Non-interactive commands live in the launcher; this binary handles the
//! interactive terminal interface only.

use sakura_starter_core::cli::{NonInteractive, parse_args};
use sakura_starter_tui::app::RunOptions;
use sakura_starter_tui::theme::ColorCap;
use std::io::IsTerminal;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let parsed = match parse_args(&args) {
        Ok(parsed) => parsed,
        Err(error) => fail(&format!("{error:#}")),
    };

    // Non-interactive commands are owned by the launcher; a stray one here is
    // answered with guidance instead of an interactive session.
    if let Some(command) = &parsed.command {
        match command {
            NonInteractive::Help | NonInteractive::Version => {
                let _ = sakura_starter_core::cli::run_command(command);
                return;
            }
            _ => fail(
                "non-interactive commands (--list-themes) are handled by the sakura-starter launcher; run them there.",
            ),
        }
    }

    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        fail(
            "Sakura Starter TUI needs an interactive terminal. Run sakura-starter --tui inside a terminal, or use --gui / the launcher's non-interactive commands.",
        );
    }

    let mut options = RunOptions::default();
    for flag in &parsed.tui_passthrough {
        match flag.as_str() {
            "--no-color" => options.color_override = Some(ColorCap::Mono),
            "--color" => options.color_override = Some(ColorCap::TrueColor),
            "--ascii" => options.ascii = true,
            _ => {}
        }
    }
    // v0.7.0 (Blueprint 4.1.0 §21.9): the first-run Requirements bootstrap
    // screen, dispatched by the launcher (or requested directly).
    if parsed.requirements {
        options.requirements = true;
    }
    // v0.9.68: the launcher's library-error handoff — the sonames the GUI
    // binary could not resolve, arriving through the passthrough.
    if let Some(missing) = sakura_starter_tui::liberrors::parse_lib_errors_flag(
        &parsed.tui_passthrough,
    ) {
        options.lib_errors = Some(missing);
    }
    if let Some(mut settings) = parsed.settings.clone() {
        settings.validate();
        let _ = sakura_starter_core::persistence::AppPaths::discover().save_settings(&settings);
    }

    if let Err(error) = sakura_starter_tui::app::run(options) {
        fail(&format!("{error:#}"));
    }
}

fn fail(message: &str) -> ! {
    eprintln!("Sakura Starter: {message}");
    std::process::exit(2);
}
