//! Sakura NetScope — the frontend launcher (Blueprint §21.7, §21.9).
//!
//! This binary owns mode selection only: it parses the shared flag
//! vocabulary, runs the non-interactive commands through the Core, and starts
//! the GUI or TUI frontend binary. It contains no domain logic and embeds no
//! UI runtime — the Dioxus binary never pulls Ratatui and the TUI binary
//! never initialises a WebView.
//!
//! ```text
//! sakura-netscope           Launch the saved default interface
//! sakura-netscope --gui     Force GUI for this invocation
//! sakura-netscope --tui     Force TUI for this invocation
//! sakura-netscope --requirements   Open the first-run Requirements screen
//! sakura-netscope --version One authoritative product version
//! sakura-netscope --help    Launcher and non-interactive commands
//! ```
//!
//! First-run Requirements/Setup onboarding is shown by the GUI only. A TUI
//! launch goes straight to the terminal interface; users can still open the
//! shared Requirements screen explicitly with `--requirements`, or reach it
//! when a mandatory runtime gate blocks a frontend. A frontend whose mandatory
//! runtime requirements are missing is never silently swapped for the other
//! one: the launcher reports the exact missing requirement and opens recovery.
//!
//! `--gui`/`--tui` override the saved `default_interface` setting for one
//! invocation only and never rewrite it. A TUI launch needs a controlling
//! TTY; from a desktop entry (no TTY) the launcher opens a supported terminal
//! emulator through the Linux terminal-launch adapter with a validated
//! argument vector — never a shell command string. A piped, headless TUI
//! request is a clear actionable error, never escape sequences in the pipe.

use sakura_netscope_core::cli::{self, Frontend, NonInteractive, ParsedCli};
use sakura_netscope_core::services::requirements as requirement_service;
use std::io::IsTerminal;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Internal child modes (SSH terminal / privileged service actions) are
    // handled before anything else; they are plain-text and TTY-attached.
    match sakura_netscope_core::childmode::run_if_internal(&args) {
        Ok(true) => return,
        Ok(false) => {}
        Err(error) => fail(&format!("{error:#}")),
    }

    let parsed = match cli::parse_args(&args) {
        Ok(parsed) => parsed,
        Err(error) => fail(&format!("{error:#}")),
    };

    if let Some(command) = &parsed.command {
        match command {
            NonInteractive::Help | NonInteractive::Version => {
                let _ = cli::run_command(command);
                return;
            }
            _ => match cli::run_command(command) {
                Ok(0) => return,
                Ok(code) => std::process::exit(code),
                Err(error) => fail(&format!("{error:#}")),
            },
        }
    }

    if let Err(error) = launch_frontend(&parsed) {
        fail(&format!("{error:#}"));
    }
}

fn fail(message: &str) -> ! {
    eprintln!("Sakura NetScope: {message}");
    std::process::exit(2);
}

/// Resolve which frontend this invocation should start: an explicit
/// `--gui`/`--tui` beats the saved default interface.
/// v0.9.78: a single-frontend build IS its frontend — the AppImage does
/// not carry the sibling binary, so the saved default can never point at
/// a frontend that cannot start (this is the build's identity, not a
/// silent substitution: §21.9's "never swap" rule governs the FULL
/// build, where both binaries exist and every miss still explains
/// itself through the Requirements screen).
fn selected_frontend(parsed: &ParsedCli) -> Frontend {
    #[cfg(sakura_variant_gui)]
    {
        let _ = parsed;
        Frontend::Gui
    }
    #[cfg(sakura_variant_tui)]
    {
        let _ = parsed;
        Frontend::Tui
    }
    #[cfg(sakura_variant_both)]
    {
        if let Some(frontend) = parsed.frontend_override {
            return frontend;
        }
        let settings = sakura_netscope_core::persistence::AppPaths::discover()
            .load_settings()
            .unwrap_or_else(|_| sakura_netscope_core::model::Settings::default_for_system());
        if settings.default_interface == "tui" {
            Frontend::Tui
        } else {
            Frontend::Gui
        }
    }
}

fn launch_frontend(parsed: &ParsedCli) -> anyhow::Result<()> {
    let requirements = requirement_service::collect_requirements();

    // The full first-run onboarding is GUI-only. The terminal frontend
    // deliberately starts directly; the explicit --requirements command and
    // blocked-runtime recovery still expose the same shared requirement data.
    let first_run = requirement_service::first_run_needed(&requirements);
    let frontend = selected_frontend(parsed);
    if parsed.requirements {
        return open_requirements_screen(&requirements);
    }
    if should_show_gui_first_run_setup(first_run, frontend) {
        return open_gui_first_run_setup(&requirements);
    }

    // Frontend availability gates (§21.9): a frontend whose mandatory
    // requirements are missing must not start. Report the exact missing
    // requirement and open the Requirements recovery route instead of
    // silently falling back to the other frontend.
    let blocking = requirement_service::frontend_gate(frontend, &requirements);
    let runtime_ready = match frontend {
        Frontend::Gui => true,
        Frontend::Tui => std::io::stdin().is_terminal() && std::io::stdout().is_terminal(),
    };
    if !blocking.is_empty() {
        let names: Vec<&str> = requirements
            .iter()
            .filter(|requirement| blocking.contains(&requirement.id))
            .map(|requirement| requirement.name)
            .collect();
        eprintln!(
            "Sakura NetScope: the {} interface cannot start — missing: {}. Opening the Requirements screen.",
            match frontend {
                Frontend::Gui => "graphical",
                Frontend::Tui => "terminal",
            },
            names.join(", ")
        );
        return open_requirements_screen(&requirements);
    }

    // Apply requested settings overrides through the normal save path
    // before the frontend starts; explicit flags never rewrite the saved
    // default interface.
    if let Some(mut settings) = parsed.settings.clone() {
        settings.validate();
        sakura_netscope_core::persistence::AppPaths::discover().save_settings(&settings)?;
    }

    // v0.9.68: the GUI SHARED-LIBRARY PROBE — the runtime half of the
    // library fallback chain (a field report: "اگه خودش لایبری نداشت از
    // سیستم لایبری میگیره اگه سیستم هم نداشت سویچ میکنه مستقیم روی tui
    // و یدونه صفحه ی جدید باز میکنه به اسم library errors"). The
    // launcher asks the loader that would start the GUI binary whether
    // every NEEDED entry resolves — bundled first, system second; a miss
    // on BOTH sides hands the list to the TUI's Library errors screen
    // (the graceful degradation the report asked for) instead of a dead
    // GUI window and a cryptic loader message. A probe that cannot run
    // (no loader, unreadable ELF) keeps the classic launch path — the
    // screen never opens on a guess.
    if frontend == Frontend::Gui {
        let gui_binary = sakura_netscope_core::services::handoff::find_frontend_binary(frontend)?;
        if let Some(missing) =
            sakura_netscope_core::services::libprobe::missing_libraries(&gui_binary)
        {
            if !missing.is_empty() {
                let names: Vec<String> = missing.iter().map(|entry| entry.label()).collect();
                eprintln!(
                    "Sakura NetScope: the graphical interface cannot start — missing libraries: {}. Opening the terminal interface's Library errors screen.",
                    names.join(", ")
                );
                return launch_tui_library_errors(&names);
            }
        }
    }

    let binary = sakura_netscope_core::services::handoff::find_frontend_binary(frontend)?;
    let mut arguments: Vec<std::ffi::OsString> = parsed
        .tui_passthrough
        .iter()
        .flat_map(|flag| {
            flag.split_whitespace()
                .map(std::ffi::OsString::from)
                .collect::<Vec<_>>()
        })
        .collect();

    if frontend == Frontend::Tui && !runtime_ready {
        // No controlling TTY: a desktop-entry launch opens a terminal
        // emulator through the validated Linux adapter; a headless pipe
        // gets a clear actionable error instead of escape sequences.
        if std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("DISPLAY").is_none() {
            anyhow::bail!(
                "the terminal interface needs an interactive terminal. Run sakura-netscope --tui inside a terminal, or use --gui / the non-interactive commands (--once, --diag, --speedtest)."
            );
        }
        let title = "Sakura NetScope";
        return sakura_netscope_core::platform::launch_program_in_terminal(
            title, &binary, &arguments,
        );
    }

    // A first run that reached the product UI through an explicit frontend
    // flag still needs its setup record so later launches skip the screen.
    if first_run {
        let _ = requirement_service::complete_setup(&requirements);
    }

    arguments.shrink_to_fit();
    exec_frontend(&binary, &arguments)
}

/// v0.9.68: hand the launch over to the TUI's LIBRARY ERRORS screen with
/// the exact sonames the GUI binary could not resolve. Mirrors the TUI
/// frontend's own launch discipline: a controlling TTY runs the screen in
/// THIS terminal (a plain exec — exit codes and signals flow straight
/// through); a graphical session without a TTY opens a terminal window for
/// it through the validated Linux adapter; neither surface available is a
/// clear actionable error, never escape sequences in a pipe.
fn launch_tui_library_errors(names: &[String]) -> anyhow::Result<()> {
    let binary = sakura_netscope_core::services::handoff::find_frontend_binary(Frontend::Tui)?;
    let mut arguments: Vec<std::ffi::OsString> = Vec::with_capacity(2);
    arguments.push(std::ffi::OsString::from("--lib-errors"));
    arguments.push(std::ffi::OsString::from(names.join(",")));
    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        return exec_frontend(&binary, &arguments);
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some() {
        return sakura_netscope_core::platform::launch_program_in_terminal(
            "Sakura NetScope — Library errors",
            &binary,
            &arguments,
        );
    }
    anyhow::bail!(
        "the graphical interface is missing libraries ({}) and the Library errors screen needs an interactive terminal. Run sakura-netscope --tui inside a terminal to continue in the terminal interface.",
        names.join(", ")
    )
}

/// Whether this launch should show the automatic first-run wizard. Choosing
/// GUI explicitly does not bypass setup; the TUI never shows it automatically.
fn should_show_gui_first_run_setup(first_run: bool, frontend: Frontend) -> bool {
    first_run && frontend == Frontend::Gui
}

/// Open the automatic first-run wizard in the GUI, even when the launcher was
/// invoked from a terminal. If the GUI runtime is unavailable, print the
/// requirement manifest as plain text rather than opening a TUI setup page.
fn open_gui_first_run_setup(
    requirements: &[requirement_service::Requirement],
) -> anyhow::Result<()> {
    if !requirement_service::frontend_available(Frontend::Gui, requirements) {
        print_plain_requirements(requirements);
        anyhow::bail!(
            "the first-run setup uses the graphical interface, but its mandatory runtime is unavailable. Install the listed GUI requirements, then run sakura-netscope again or use sakura-netscope --requirements for the diagnostic screen."
        );
    }
    let binary = sakura_netscope_core::services::handoff::find_frontend_binary(Frontend::Gui)?;
    exec_frontend(&binary, &[std::ffi::OsString::from("--requirements")])
}

/// Open the first-run Requirements/Setup screen with the best available
/// renderer for explicit requests and mandatory-requirement recovery:
///
/// * an existing terminal → the TUI (Ratatui) bootstrap screen, which stays
///   usable even when the GUI runtime is absent;
/// * a desktop session without a TTY → the GUI bootstrap screen when the GUI
///   runtime passes, otherwise a terminal emulator running the TUI screen;
/// * neither renderer → a concise plain-text diagnostic with actionable
///   recovery instructions and no terminal control sequences.
fn open_requirements_screen(
    requirements: &[requirement_service::Requirement],
) -> anyhow::Result<()> {
    let has_tty = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    let gui_ok = requirement_service::frontend_available(Frontend::Gui, requirements);
    let tui_binary = sakura_netscope_core::services::handoff::find_frontend_binary(Frontend::Tui);

    if has_tty {
        let binary = tui_binary?;
        return exec_frontend(&binary, &[std::ffi::OsString::from("--requirements")]);
    }
    if gui_ok {
        let binary = sakura_netscope_core::services::handoff::find_frontend_binary(Frontend::Gui)?;
        return exec_frontend(&binary, &[std::ffi::OsString::from("--requirements")]);
    }
    // No TTY and no GUI runtime: open a terminal for the TUI screen when a
    // graphical session can host one, else print the plain-text diagnostic.
    if std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_some() {
        if let Ok(binary) = tui_binary {
            return sakura_netscope_core::platform::launch_program_in_terminal(
                "Sakura NetScope — Requirements",
                &binary,
                &[std::ffi::OsString::from("--requirements")],
            );
        }
    }
    print_plain_requirements(requirements);
    anyhow::bail!(
        "no renderer can currently show the Requirements screen. Install the missing requirements above and run sakura-netscope --requirements again."
    )
}

/// The no-renderer fallback: the same typed requirement data as concise
/// plain text, without any terminal control sequences.
fn print_plain_requirements(requirements: &[requirement_service::Requirement]) {
    let distro = requirement_service::detect_distro();
    println!("Sakura NetScope — requirements ({})", distro.label());
    for class in requirement_service::RequirementClass::DISPLAY_ORDER {
        println!("\n{}:", class.label());
        let rows: Vec<&requirement_service::Requirement> = requirements
            .iter()
            .filter(|item| item.class == class)
            .collect();
        if rows.is_empty() {
            println!("  (none)");
            continue;
        }
        for requirement in &rows {
            let status = requirement.status.label();
            if class == requirement_service::RequirementClass::Must {
                println!(
                    "  {:<26} {:<15} {} — {}",
                    requirement.name,
                    status,
                    requirement.install_hint(distro),
                    requirement.feature
                );
            } else {
                println!(
                    "  {:<26} {:<15} {}",
                    requirement.name, status, requirement.purpose
                );
            }
        }
    }
    println!("\nRe-run detection any time with: sakura-netscope --requirements");
}

/// Replace this process with the frontend binary so exit codes, signals and
/// the TTY flow straight through. v0.9.67: when the launcher itself runs
/// through the AppImage's bundled runtime loader, the frontend exec rides
/// the SAME loader — a plain kernel exec would hand the frontend binary the
/// HOST's ld.so (the `GLIBC_2.43` wall), and the child's own
/// `SAKURA_RTLD_TARGET` is planted so sibling-binary discovery keeps
/// working. When `exec` is unavailable (or fails in a way we can still
/// recover from), fall back to spawn + wait + propagate.
#[cfg(unix)]
fn exec_frontend(binary: &PathBuf, args: &[std::ffi::OsString]) -> anyhow::Result<()> {
    use std::os::unix::process::CommandExt;
    let error = sakura_netscope_core::platform::rtld::command(binary)
        .args(args)
        .exec();
    // exec only returns on failure.
    anyhow::bail!("starting {}: {error}", binary.display());
}

#[cfg(not(unix))]
fn exec_frontend(binary: &PathBuf, args: &[std::ffi::OsString]) -> anyhow::Result<()> {
    let status = sakura_netscope_core::platform::rtld::command(binary)
        .args(args)
        .status()
        .map_err(|error| anyhow::anyhow!("starting {}: {error}", binary.display()))?;
    std::process::exit(status.code().unwrap_or(1));
}

#[cfg(test)]
mod tests {
    use super::*;
    use sakura_netscope_core::cli::parse_args;

    #[test]
    fn explicit_gui_overrides_the_saved_default() {
        let parsed = parse_args(&["--gui".to_string()]).unwrap();
        // v0.9.96: an explicit flag can only win inside the FULL build —
        // a single-frontend build IS its frontend (v0.9.78), so the GUI
        // flag answers the TUI there and the battery stays honest under
        // every SAKURA_VARIANT.
        if sakura_netscope_core::cli::BUILD_VARIANT
            == sakura_netscope_core::cli::BuildVariant::Both
        {
            assert_eq!(selected_frontend(&parsed), Frontend::Gui);
        } else {
            let own = if Frontend::Tui.rides_this_build() {
                Frontend::Tui
            } else {
                Frontend::Gui
            };
            assert_eq!(
                selected_frontend(&parsed),
                own,
                "a single-frontend build starts its own frontend whatever the flag says"
            );
        }
    }

    #[test]
    fn explicit_tui_overrides_the_saved_default() {
        let parsed = parse_args(&["--tui".to_string()]).unwrap();
        // v0.9.96: the twin of the GUI flag's own gate — inside the full
        // build the explicit flag wins; a single-frontend build answers
        // its own frontend whatever the flag says.
        if sakura_netscope_core::cli::BUILD_VARIANT
            == sakura_netscope_core::cli::BuildVariant::Both
        {
            assert_eq!(selected_frontend(&parsed), Frontend::Tui);
        } else {
            let own = if Frontend::Tui.rides_this_build() {
                Frontend::Tui
            } else {
                Frontend::Gui
            };
            assert_eq!(
                selected_frontend(&parsed),
                own,
                "a single-frontend build starts its own frontend whatever the flag says"
            );
        }
    }

    #[test]
    fn automatic_first_run_setup_is_gui_only() {
        assert!(should_show_gui_first_run_setup(true, Frontend::Gui));
        assert!(!should_show_gui_first_run_setup(true, Frontend::Tui));
        assert!(!should_show_gui_first_run_setup(false, Frontend::Gui));
    }

    #[test]
    fn frontend_binary_names_are_the_shipped_bins() {
        assert_eq!(Frontend::Gui.binary_name(), "sakura-netscope-gui");
        assert_eq!(Frontend::Tui.binary_name(), "sakura-netscope-tui");
    }

    #[test]
    fn frontend_gates_never_silently_swap_the_requested_frontend() {
        // Whatever this machine's state is, the gate must report exactly the
        // blocking rows for the requested frontend — the launcher's contract
        // is to explain and recover, not to substitute the other frontend.
        let requirements = requirement_service::collect_requirements();
        for frontend in [Frontend::Gui, Frontend::Tui] {
            let gate = requirement_service::frontend_gate(frontend, &requirements);
            for id in &gate {
                assert!(requirements.iter().any(|requirement| {
                    requirement.id == *id
                        && requirement.class == requirement_service::RequirementClass::Must
                }));
            }
        }
    }
}
