//! Non-interactive command-line interface (Blueprint §22.16).
//!
//! `--once`, `--diag`, `--write-config`, `--speedtest`, `--list-themes` are
//! plain-text, pipe-safe commands implemented once against the shared Core
//! use cases. The launcher routes them; they never require raw mode, an
//! alternate screen or a GUI runtime, and they return predictable exit codes.

use crate::{
    model::Settings,
    persistence::AppPaths,
    services::{
        diagnostics::collect_diagnostics, scanner::scan_providers, speedtest::run_speed_test,
    },
    theme::catalog::themes,
};
use anyhow::{Context, Result, bail};

/// Which non-interactive command the launcher should run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NonInteractive {
    Once { cycles: u64 },
    Diag,
    WriteConfig,
    SpeedTest { scope: String },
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
    /// v0.7.0 (Blueprint 4.1.0 §21.9): open the first-run
    /// Requirements/Diagnostics screen instead of the product UI.
    pub requirements: bool,
    /// Settings overrides requested on the command line (`--theme`,
    /// `--appearance`, `--privacy`); applied through the normal save path
    /// before the frontend starts, exactly like the pre-split CLI did.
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
            Self::Gui => "sakura-netscope-gui",
            Self::Tui => "sakura-netscope-tui",
        }
    }

    /// v0.9.96: does this frontend's own binary ride THIS build? A
    /// single-frontend AppImage (`build.sh --gui` / `--tui`) packages no
    /// sibling, so every cross-frontend affordance — the Setup page's
    /// Default-interface choice, the About switch, the F1 chord — asks
    /// this ONE question instead of re-deriving the variant (the report:
    /// «بهتره هم توی ستاپ gui هم tui کاری کنه که تشیص بده که کامپایل
    /// کامله یا فقط یه بخش مثلا tui یا gui عه»).
    pub fn rides_this_build(self) -> bool {
        match BUILD_VARIANT {
            BuildVariant::Both => true,
            BuildVariant::GuiOnly => self == Self::Gui,
            BuildVariant::TuiOnly => self == Self::Tui,
        }
    }
}

/// v0.9.96: which frontends THIS AppImage carries — the compile-time
/// identity every crate shares (`SAKURA_VARIANT` rides the cargo
/// invocation from build.sh; an unset value keeps the historical full
/// build). The setup pages, the settings validator and the launcher all
/// read this ONE const so a single-frontend build can never offer a
/// frontend it cannot start.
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
    let mut speedtest_scope = "global".to_string();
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
            // v0.7.0: the first-run Requirements/Diagnostics screen (§21.9).
            "--requirements" => parsed.requirements = true,
            "--list-themes" => parsed.command = Some(NonInteractive::ListThemes),
            "--diag" => parsed.command = Some(NonInteractive::Diag),
            "--write-config" => parsed.command = Some(NonInteractive::WriteConfig),
            "--once" => parsed.command = Some(NonInteractive::Once { cycles: 1 }),
            "--speedtest" => {
                parsed.command = Some(NonInteractive::SpeedTest {
                    scope: speedtest_scope.clone(),
                });
                if let Some(scope) = args
                    .get(index + 1)
                    .filter(|value| !value.starts_with('-'))
                    .map(|value| value.to_ascii_lowercase())
                {
                    if matches!(scope.as_str(), "global" | "inside" | "local") {
                        speedtest_scope = scope;
                        if let Some(NonInteractive::SpeedTest { scope }) = parsed.command.as_mut() {
                            *scope = speedtest_scope.clone();
                        }
                        index += 1;
                    }
                }
            }
            "--cycles" => {
                let value = args.get(index + 1).context("--cycles needs a number")?;
                let cycles: u64 = value.parse().context("parsing --cycles value")?;
                parsed.command = Some(NonInteractive::Once { cycles });
                index += 1;
            }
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
            "--privacy" => {
                parsed
                    .settings
                    .get_or_insert_with(|| {
                        paths
                            .load_settings()
                            .unwrap_or_else(|_| Settings::default_for_system())
                    })
                    .privacy_mode = true;
            }
            // TUI render flags are passed through to the terminal frontend.
            "--ascii" | "--color" | "--no-color" => {
                parsed.tui_passthrough.push(args[index].clone());
            }
            // v0.9.68: the LIBRARY ERRORS handoff — the launcher feeds the
            // TUI's recovery screen the exact sonames the GUI binary could
            // not resolve (neither bundled nor system); the TUI opens its
            // Library errors page instead of the dashboard. Internal to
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
            println!("Sakura NetScope {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        NonInteractive::ListThemes => {
            for theme in themes() {
                println!("{:<20} {}", theme.slug, theme.name);
            }
            Ok(0)
        }
        NonInteractive::Diag => {
            print_diagnostics();
            Ok(0)
        }
        NonInteractive::WriteConfig => {
            let paths = AppPaths::discover();
            paths
                .write_provider_template()
                .context("writing providers.conf")?;
            paths
                .write_speedtest_template()
                .context("writing speedtest.conf")?;
            let current = paths.load_settings()?;
            paths.save_settings(&current)?;
            println!("Configuration created at {}", paths.config_dir.display());
            println!("Providers: {}", paths.providers_file.display());
            println!("Speed test: {}", paths.speedtest_file.display());
            Ok(0)
        }
        NonInteractive::Once { cycles } => {
            let paths = AppPaths::discover();
            run_once(&paths, *cycles)?;
            Ok(0)
        }
        NonInteractive::SpeedTest { scope } => {
            let paths = AppPaths::discover();
            run_speedtest_cli(&paths, scope)?;
            Ok(0)
        }
        NonInteractive::Help => {
            print_help();
            Ok(0)
        }
    }
}

fn run_once(paths: &AppPaths, cycles: u64) -> Result<()> {
    let count = cycles.clamp(1, 20);
    let mut config = paths.load_settings()?;
    config.validate();
    let providers = paths.load_providers()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("creating async runtime for one-shot scan")?;
    let mut by_id = std::collections::HashMap::new();
    for _ in 0..count {
        let results = runtime.block_on(scan_providers(&providers, &config));
        for result in results {
            by_id.insert(result.provider_id.clone(), result);
        }
    }
    println!("Sakura NetScope · one scan\n");
    println!(
        "{:<12} {:<22} {:<30} {:<10} {}",
        "REGION", "GROUP", "TARGET", "STATUS", "LATENCY"
    );
    for provider in providers
        .iter()
        .filter(|provider| provider.enabled(&config))
    {
        let Some(result) = by_id.get(&provider.id) else {
            continue;
        };
        let latency = result
            .latency_ms
            .map(|value| format!("{value} ms"))
            .unwrap_or_else(|| "—".into());
        println!(
            "{:<12} {:<22} {:<30} {:<10} {}",
            provider.region.label(),
            provider.group.label(),
            provider.name,
            result.status.label(),
            latency
        );
    }
    Ok(())
}

fn run_speedtest_cli(paths: &AppPaths, scope: &str) -> Result<()> {
    // "inside" is the legacy keyword; "local" is the current user-facing one.
    let normalised = if scope.eq_ignore_ascii_case("inside") {
        "local"
    } else {
        scope
    };
    if !matches!(normalised, "global" | "local") {
        bail!("--speedtest scope must be global or local");
    }
    let config = paths.load_settings()?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("creating async runtime for speed test")?;
    let speed_paths = paths.speedtest_paths();
    let result = runtime.block_on(run_speed_test(
        &config,
        normalised,
        true,
        &speed_paths,
        None,
        None,
    ))?;
    println!("{} speed test", result.scope);
    println!(
        "Latency: {}",
        result
            .latency_ms
            .map(|value| format!("{value} ms"))
            .unwrap_or_else(|| "N/A".into())
    );
    println!(
        "Download: {}",
        result
            .download_mbps
            .map(|value| format!("{value:.2} Mbps"))
            .unwrap_or_else(|| "Failed".into())
    );
    println!(
        "Upload: {}",
        result
            .upload_mbps
            .map(|value| format!("{value:.2} Mbps"))
            .unwrap_or_else(|| "Failed".into())
    );
    println!("{}", result.message);
    println!("Endpoint health: {}", speed_paths.health_file.display());
    println!("Attempt log: {}", speed_paths.attempt_log.display());
    Ok(())
}

fn print_diagnostics() {
    println!("Sakura NetScope diagnostics\n");
    let tools = collect_diagnostics();
    for group in [
        crate::services::diagnostics::ToolGroup::Must,
        crate::services::diagnostics::ToolGroup::Better,
        crate::services::diagnostics::ToolGroup::Optional,
    ] {
        println!("{}:", group.label());
        for tool in tools.iter().filter(|tool| tool.group == group) {
            println!(
                "  {:<14} {:<10} {} ({})",
                tool.name,
                if tool.installed {
                    "AVAILABLE"
                } else {
                    "MISSING"
                },
                tool.purpose,
                tool.package
            );
        }
        println!();
    }
    println!(
        "Native HTTPS and DNS probe engines are built in; the monitor starts without external tools."
    );
}

pub fn print_help() {
    println!("Sakura NetScope {}", env!("CARGO_PKG_VERSION"));
    println!("\nUsage: sakura-netscope [OPTIONS]\n");
    println!("  (no arguments)        Launch the saved default interface (GUI or TUI)");
    println!("  --gui                 Force the graphical interface for this run");
    println!("  --tui                 Force the terminal interface for this run");
    println!("  --requirements        Open the first-run Requirements/setup screen");
    println!("  --lib-errors <libs>   Internal: open the TUI Library errors page for the listed sonames");
    println!("  --once                Run one monitoring round and exit");
    println!("  --cycles N            With --once: run N rounds (default 1)");
    println!("  --diag                Print local tool diagnostics");
    println!(
        "  --write-config         Create the per-user configuration, provider and speed-test templates"
    );
    println!("  --speedtest [global|local]  Run one speed test and exit (default: global)");
    println!("  --list-themes          List the 24 Sakura themes");
    println!("  --theme SLUG           Set the theme before launch");
    println!("  --appearance MODE      Set dark or light appearance before launch");
    println!("  --privacy              Launch with privacy mode enabled");
    println!("  --version              Print the app version");
    println!("  --help                 Show this help");
    println!(
        "\nTerminal-interface render flags (with --tui): --ascii, --color, --no-color, --cols N, --rows N."
    );
    println!(
        "Desktop install integration is available from About where the current platform build supports it."
    );
    println!("User data lives under SakuraSuit/sakura_netscope and is never removed by updates.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_theme_is_rejected() {
        let args = vec!["--theme".into(), "not-a-theme".into()];
        assert!(parse_args(&args).is_err());
    }

    #[test]
    fn frontend_overrides_are_parsed() {
        let parsed = parse_args(&["--tui".to_string()]).unwrap();
        assert_eq!(parsed.frontend_override, Some(Frontend::Tui));
        let parsed = parse_args(&["--gui".to_string()]).unwrap();
        assert_eq!(parsed.frontend_override, Some(Frontend::Gui));
        assert!(parse_args(&[]).unwrap().frontend_override.is_none());
    }

    #[test]
    fn lib_errors_flag_parses_into_the_passthrough() {
        // v0.9.68: the launcher's library-error handoff rides the TUI
        // passthrough as one two-token flag.
        let parsed = parse_args(&[
            "--tui".to_string(),
            "--lib-errors".to_string(),
            "libxdo.so.4,libssl.so.4".to_string(),
        ])
        .unwrap();
        assert_eq!(parsed.frontend_override, Some(Frontend::Tui));
        assert!(parsed
            .tui_passthrough
            .contains(&"--lib-errors libxdo.so.4,libssl.so.4".to_string()));
        // The list is required — a bare flag is a usage error, never a
        // silent empty screen.
        assert!(parse_args(&["--lib-errors".to_string()]).is_err());
        assert!(parse_args(&["--lib-errors".to_string(), String::new()]).is_err());
    }

    #[test]
    fn requirements_flag_parses_and_combines_with_frontend_flags() {
        let parsed = parse_args(&["--requirements".to_string()]).unwrap();
        assert!(parsed.requirements);
        assert!(parsed.command.is_none());
        // The screen honours an explicit frontend for its renderer choice but
        // stays an interactive screen, never a non-interactive command.
        let parsed = parse_args(&["--tui".to_string(), "--requirements".to_string()]).unwrap();
        assert!(parsed.requirements);
        assert_eq!(parsed.frontend_override, Some(Frontend::Tui));
        assert!(!parse_args(&[]).unwrap().requirements);
    }

    #[test]
    fn tui_render_flags_are_passed_through() {
        let args = vec![
            "--tui".into(),
            "--ascii".into(),
            "--cols".into(),
            "120".into(),
        ];
        let parsed = parse_args(&args).unwrap();
        assert_eq!(
            parsed.tui_passthrough,
            vec!["--ascii".to_string(), "--cols 120".to_string()]
        );
    }

    #[test]
    fn once_and_speedtest_commands_parse() {
        let parsed = parse_args(&[
            "--once".to_string(),
            "--cycles".to_string(),
            "3".to_string(),
        ])
        .unwrap();
        assert_eq!(parsed.command, Some(NonInteractive::Once { cycles: 3 }));
        let parsed = parse_args(&["--speedtest".to_string(), "local".to_string()]).unwrap();
        assert_eq!(
            parsed.command,
            Some(NonInteractive::SpeedTest {
                scope: "local".into()
            })
        );
    }

    /// v0.9.96: the build's own frontend identity — whichever variant this
    /// test binary was compiled as, the frontends that ride it and ONLY
    /// they answer `rides_this_build` (a single-frontend build never
    /// claims the sibling it does not package).
    #[test]
    fn the_build_variant_names_exactly_the_frontends_that_ride_it() {
        match BUILD_VARIANT {
            BuildVariant::Both => {
                assert!(Frontend::Gui.rides_this_build());
                assert!(Frontend::Tui.rides_this_build());
            }
            BuildVariant::GuiOnly => {
                assert!(Frontend::Gui.rides_this_build());
                assert!(
                    !Frontend::Tui.rides_this_build(),
                    "a GUI-only AppImage packages no TUI binary"
                );
            }
            BuildVariant::TuiOnly => {
                assert!(
                    !Frontend::Gui.rides_this_build(),
                    "a TUI-only AppImage packages no GUI binary"
                );
                assert!(Frontend::Tui.rides_this_build());
            }
        }
    }
}
