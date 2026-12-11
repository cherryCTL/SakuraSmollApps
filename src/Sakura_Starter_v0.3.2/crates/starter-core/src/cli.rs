//! Non-interactive command-line interface (Blueprint §22.16).
//!
//! `--list-themes` is a plain-text, pipe-safe command implemented once
//! against the shared Core catalogue. The launcher routes it; it never
//! requires raw mode, an alternate screen or a GUI runtime, and it returns
//! predictable exit codes. A product built on the Starter adds its own
//! non-interactive commands to the same vocabulary — never a second parser.

use crate::{model::Settings, persistence::AppPaths, theme::catalog::themes};
use anyhow::{Context, Result, bail};

/// Which non-interactive command the launcher should run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NonInteractive {
    ListThemes,
    Version,
    Help,
}

/// Output of parsing the launcher argument vector.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParsedCli {
    /// `--gui` / `--tui` explicit override for this invocation.
    pub frontend_override: Option<Frontend>,
    pub command: Option<NonInteractive>,
    /// Open the first-run Requirements/Diagnostics screen instead of the
    /// product UI (§21.9).
    pub requirements: bool,
    /// Settings overrides requested on the command line (`--theme`,
    /// `--appearance`); applied through the normal save path before the
    /// frontend starts.
    pub settings: Option<Settings>,
    /// TUI-only render flags to pass through to the TUI binary verbatim.
    pub tui_passthrough: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frontend {
    Gui,
    Tui,
}

impl Frontend {
    pub fn binary_name(self) -> &'static str {
        match self {
            Self::Gui => "sakura-starter-gui",
            Self::Tui => "sakura-starter-tui",
        }
    }

    /// Does this frontend's own binary ride THIS build? A single-frontend
    /// AppImage (`build.sh --gui` / `--tui`) packages no sibling, so every
    /// cross-frontend affordance — the Setup page's Default-interface
    /// choice, the About switch, the F1 chord — asks this ONE question
    /// instead of re-deriving the variant.
    pub fn rides_this_build(self) -> bool {
        match BUILD_VARIANT {
            BuildVariant::Both => true,
            BuildVariant::GuiOnly => self == Self::Gui,
            BuildVariant::TuiOnly => self == Self::Tui,
        }
    }
}

/// Which frontends THIS AppImage carries — the compile-time identity every
/// crate shares (`SAKURA_VARIANT` rides the cargo invocation from build.sh;
/// an unset value keeps the historical full build). The setup pages, the
/// settings validator and the launcher all read this ONE const so a
/// single-frontend build can never offer a frontend it cannot start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildVariant {
    /// The complete app: launcher + GUI + TUI in one AppImage.
    Both,
    /// `build.sh --gui` — no TUI binary rides along.
    GuiOnly,
    /// `build.sh --tui` — no GUI binary rides along.
    TuiOnly,
}

/// The build's own frontend identity, resolved at compile time.
pub const BUILD_VARIANT: BuildVariant = {
    #[cfg(sakura_variant_gui)]
    {
        BuildVariant::GuiOnly
    }
    #[cfg(sakura_variant_tui)]
    {
        BuildVariant::TuiOnly
    }
    #[cfg(sakura_variant_both)]
    {
        BuildVariant::Both
    }
};

/// Parse the launcher argument vector. Shared with the TUI binary so both
/// entry points accept the same flag vocabulary.
pub fn parse_args(args: &[String]) -> Result<ParsedCli> {
    let paths = AppPaths::discover();
    let mut parsed = ParsedCli::default();
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--help" | "-h" => {
                parsed.command = Some(NonInteractive::Help);
                return Ok(parsed);
            }
            "--version" | "-V" => {
                parsed.command = Some(NonInteractive::Version);
                return Ok(parsed);
            }
            "--gui" => parsed.frontend_override = Some(Frontend::Gui),
            "--tui" => parsed.frontend_override = Some(Frontend::Tui),
            // The first-run Requirements/Diagnostics screen (§21.9).
            "--requirements" => parsed.requirements = true,
            "--list-themes" => parsed.command = Some(NonInteractive::ListThemes),
            "--theme" => {
                let value = args
                    .get(index + 1)
                    .context("--theme requires a theme slug")?;
                if !themes().iter().any(|theme| theme.slug == value) {
                    bail!("unknown theme '{value}'. Use --list-themes to list available themes.");
                }
                parsed
                    .settings
                    .get_or_insert_with(|| {
                        paths
                            .load_settings()
                            .unwrap_or_else(|_| Settings::default_for_system())
                    })
                    .theme = value.clone();
                index += 1;
            }
            "--appearance" => {
                let value = args
                    .get(index + 1)
                    .context("--appearance requires dark or light")?;
                if !matches!(value.as_str(), "dark" | "light") {
                    bail!("appearance must be dark or light");
                }
                parsed
                    .settings
                    .get_or_insert_with(|| {
                        paths
                            .load_settings()
                            .unwrap_or_else(|_| Settings::default_for_system())
                    })
                    .appearance = value.clone();
                index += 1;
            }
            // TUI render flags are passed through to the terminal frontend.
            "--ascii" | "--color" | "--no-color" => {
                parsed.tui_passthrough.push(args[index].clone());
            }
            // The LIBRARY ERRORS handoff — the launcher feeds the TUI's
            // recovery screen the exact sonames the GUI binary could not
            // resolve (neither bundled nor system); the TUI opens its
            // Library errors page instead of the home screen. Internal to
            // the product's own launch flow, but parseable everywhere the
            // launcher itself runs.
            "--lib-errors" => {
                let value = args
                    .get(index + 1)
                    .context("--lib-errors needs a comma-separated library list")?;
                if value.is_empty() {
                    bail!("--lib-errors needs a comma-separated library list");
                }
                parsed
                    .tui_passthrough
                    .push(format!("--lib-errors {value}"));
                index += 1;
            }
            "--cols" | "--rows" => {
                if let Some(value) = args.get(index + 1) {
                    if !value.is_empty() && value.chars().all(|c| c.is_ascii_digit()) {
                        parsed
                            .tui_passthrough
                            .push(format!("{} {}", args[index], value));
                        index += 1;
                    } else {
                        bail!("{} needs a number", args[index]);
                    }
                } else {
                    bail!("{} needs a number", args[index]);
                }
            }
            value => bail!("unknown option '{value}'. Use --help for supported options."),
        }
        index += 1;
    }
    Ok(parsed)
}

/// Run one non-interactive command. Returns the process exit code.
pub fn run_command(command: &NonInteractive) -> Result<i32> {
    match command {
        NonInteractive::Version => {
            println!("Sakura Starter {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        NonInteractive::ListThemes => {
            for theme in themes() {
                println!("{:<20} {}", theme.slug, theme.name);
            }
            Ok(0)
        }
        NonInteractive::Help => {
            print_help();
            Ok(0)
        }
    }
}

pub fn print_help() {
    println!("Sakura Starter {}", env!("CARGO_PKG_VERSION"));
    println!();
    println!("Usage: sakura-starter [options]");
    println!();
    println!("Options:");
    println!("  (no option)     Launch the saved default interface");
    println!("  --gui           Force the graphical interface for this run");
    println!("  --tui           Force the terminal interface for this run");
    println!("  --requirements  Open the first-run Requirements screen");
    println!("  --theme SLUG    Set the theme and launch");
    println!("  --appearance M  Set dark/light and launch");
    println!("  --list-themes   List the theme catalogue");
    println!("  --version       Print the version and exit");
    println!("  --help          This help");
    println!();
    println!("TUI render flags (passed through to the terminal interface):");
    println!("  --ascii         Force the ASCII glyph set");
    println!("  --color         Force colour output");
    println!("  --no-color      Force monochrome output");
    println!("  --cols N        Assume N columns (testing)");
    println!("  --rows N        Assume N rows (testing)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_theme_is_rejected() {
        let error = parse_args(&["--theme".into(), "no-such-theme".into()]).unwrap_err();
        assert!(error.to_string().contains("no-such-theme"));
    }

    #[test]
    fn frontend_overrides_are_parsed() {
        let parsed = parse_args(&["--gui".into()]).unwrap();
        assert_eq!(parsed.frontend_override, Some(Frontend::Gui));
        let parsed = parse_args(&["--tui".into()]).unwrap();
        assert_eq!(parsed.frontend_override, Some(Frontend::Tui));
    }

    #[test]
    fn lib_errors_flag_parses_into_the_passthrough() {
        let parsed = parse_args(&[
            "--lib-errors".into(),
            "libwebkit2gtk-4.1.so.0,libgtk-3.so.0".into(),
        ])
        .unwrap();
        assert_eq!(parsed.tui_passthrough.len(), 1);
        assert!(parsed.tui_passthrough[0].contains("libwebkit2gtk"));
    }

    #[test]
    fn requirements_flag_parses_and_combines_with_frontend_flags() {
        let parsed = parse_args(&["--tui".into(), "--requirements".into()]).unwrap();
        assert_eq!(parsed.frontend_override, Some(Frontend::Tui));
        assert!(parsed.requirements);
    }

    #[test]
    fn tui_render_flags_are_passed_through() {
        let parsed = parse_args(&["--ascii".into(), "--no-color".into()]).unwrap();
        assert_eq!(parsed.tui_passthrough, vec!["--ascii", "--no-color"]);
        let parsed = parse_args(&["--cols".into(), "100".into()]).unwrap();
        assert_eq!(parsed.tui_passthrough, vec!["--cols 100"]);
    }

    #[test]
    fn list_themes_parses() {
        let parsed = parse_args(&["--list-themes".into()]).unwrap();
        assert_eq!(parsed.command, Some(NonInteractive::ListThemes));
    }

    #[test]
    fn the_build_variant_names_exactly_the_frontends_that_ride_it() {
        assert_eq!(Frontend::Gui.binary_name(), "sakura-starter-gui");
        assert_eq!(Frontend::Tui.binary_name(), "sakura-starter-tui");
        match BUILD_VARIANT {
            BuildVariant::Both => {
                assert!(Frontend::Gui.rides_this_build());
                assert!(Frontend::Tui.rides_this_build());
            }
            BuildVariant::GuiOnly => {
                assert!(Frontend::Gui.rides_this_build());
                assert!(!Frontend::Tui.rides_this_build());
            }
            BuildVariant::TuiOnly => {
                assert!(!Frontend::Gui.rides_this_build());
                assert!(Frontend::Tui.rides_this_build());
            }
        }
    }
}
