//! The frontend interface switch service (Blueprint 4.2.0 §21.10).
//!
//! v0.9.7: the switch is a RESTART, not an in-place handoff. F1, the About
//! `Switch to …` action and the Settings `Default interface` row all run the
//! same one routine:
//!
//! 1. gate the destination frontend's mandatory requirements (a blocked
//!    switch explains itself and changes nothing);
//! 2. flip the saved `default_interface` to the destination and persist it
//!    through the shared settings service;
//! 3. spawn the restart vehicle detached — in its own process group with
//!    null stdio, so it survives the caller's exit and opens the new
//!    default frontend fresh on its home screen;
//! 4. the caller exits its own frontend.
//!
//! v0.9.9: the restart VEHICLE depends on the destination. A GUI
//! destination restarts DIRECTLY into the GUI binary — going through the
//! launcher let its first-run logic hijack the switch (after every version
//! upgrade the persisted setup record no longer matched, so F1 opened the
//! Requirements wizard instead of the app, and closing the wizard left the
//! record stale — every later switch landed in the wizard again, which read
//! as "the switch is stuck"). The requirements gate has already validated
//! the destination, so the product UI is what should open. A TUI
//! destination still restarts through the launcher: without a controlling
//! TTY the launcher is the component that opens a terminal emulator window
//! for the terminal interface, and the TUI launch path never shows the
//! first-run wizard anyway.
//!
//! v0.9.10: the AppImage route. A process launched from the combined
//! AppImage runs from a TEMPORARY `/tmp/.mount_*` FUSE mount whose lifetime
//! ends with the process tree the AppImage runtime started — the runtime
//! unmounts when that tree exits (Blueprint §14: "never depend on … a
//! temporary AppImage mount after exit"). The v0.9.9 vehicle spawned the
//! sibling frontend BINARY from inside that mount and exited immediately
//! after, so the restarted frontend lost its mount midway through loading:
//! the switch "crashed in the middle" and the GUI never opened. When the
//! `APPIMAGE` environment names the still-existing .AppImage file, the
//! switch now re-executes THE APPIMAGE ITSELF with `--gui`/`--tui`: a fresh
//! runtime instance mounts a fresh payload whose lifetime belongs to the
//! restarted process tree, and the caller's exit can no longer pull the
//! rug. Because that route rides the launcher, the first-run record is
//! refreshed first (the switch already gated the destination's mandatory
//! requirements — the exact facts the wizard records), so the wizard can
//! never hijack the restart either.
//!
//! No inter-process acknowledgement, no shared record files, no wait loops:
//! the persisted default IS the transaction. A failure before the spawn
//! leaves the previous default untouched; a spawn failure rolls the setting
//! back before reporting. Both frontends therefore close and reopen exactly
//! like an ordinary launch of the other interface.

use crate::cli::Frontend;
use crate::services::requirements;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The shared action id both About buttons and the F1 chord invoke.
pub const ACTION_SWITCH_FRONTEND: &str = "switch-frontend";

/// The binary name of the frontend launcher.
pub const LAUNCHER_BINARY_NAME: &str = "sakura-netscope";

/// The binary that ships beside the current executable — the destination is
/// always a binary of THIS installed product, never a separately installed
/// build. v0.9.67: `product_exe` — under the bundled runtime loader
/// `/proc/self/exe` names the LOADER, not this binary.
pub fn find_sibling_binary(name: &str) -> Option<PathBuf> {
    let current = crate::platform::rtld::product_exe();
    let directory = current.parent()?;
    let candidate = directory.join(name);
    candidate.is_file().then_some(candidate)
}

/// The binary that ships beside the current executable for `frontend` — the
/// destination is always the other frontend of THIS installed product, never
/// a separately installed GUI-only/TUI-only build.
pub fn find_frontend_binary(frontend: Frontend) -> anyhow::Result<PathBuf> {
    // v0.9.67: product_exe — see find_sibling_binary.
    let current = crate::platform::rtld::product_exe();
    let directory = current
        .parent()
        .ok_or_else(|| anyhow::anyhow!("the running executable has no parent directory"))?;
    let candidate = directory.join(frontend.binary_name());
    if candidate.is_file() {
        return Ok(candidate);
    }
    anyhow::bail!(
        "the {} frontend binary is missing next to this one (expected {}). Rebuild the workspace or reinstall Sakura NetScope.",
        frontend.binary_name(),
        candidate.display()
    )
}

/// What a switch request should do, decided up front from the requirement
/// manifest so the UI can explain a blocked switch without closing anything.
#[derive(Clone, Debug, PartialEq)]
pub enum SwitchDecision {
    /// The switch may proceed: the destination's requirements are satisfied.
    Proceed {
        destination: Frontend,
        binary: PathBuf,
    },
    /// The switch cannot run: keep the current frontend and explain.
    Blocked {
        destination: Frontend,
        missing: Vec<&'static str>,
    },
}

/// Decide a requested switch from already-established facts: the
/// destination's gate result and its sibling-binary probe. Split out of
/// `decide_switch` so the decision matrix is testable on any machine,
/// regardless of which runtimes happen to be installed — the live gate and
/// the live binary probe are what vary between hosts, not the decision.
pub fn decide_from(
    destination: Frontend,
    missing: Vec<&'static str>,
    binary: Option<PathBuf>,
) -> SwitchDecision {
    if !missing.is_empty() {
        return SwitchDecision::Blocked {
            destination,
            missing,
        };
    }
    match binary {
        Some(binary) => SwitchDecision::Proceed {
            destination,
            binary,
        },
        None => SwitchDecision::Blocked {
            destination,
            missing: vec!["frontend-binary"],
        },
    }
}

/// v0.9.10: the .AppImage file this process was launched from, if any. The
/// AppImage runtime exports `APPIMAGE` (the image path) and `APPDIR` into
/// every payload process. Only a still-existing image file can be
/// re-executed; a moved/deleted image falls back to the sibling-binary
/// probes below.
pub fn appimage_launch_source() -> Option<PathBuf> {
    let image = std::env::var_os("APPIMAGE")?;
    let image = PathBuf::from(image);
    image.is_file().then_some(image)
}

/// v0.9.10: the restart vehicle AND its arguments for a switch into
/// `target`, given the detected AppImage context:
///
/// * running from an AppImage → the AppImage FILE plus `--gui`/`--tui`.
///   Re-executing the image starts a fresh runtime instance with a fresh
///   mount owned by the restarted process tree — the caller's exit can
///   never unmount the destination out from under it (§14: never depend on
///   a temporary AppImage mount after exit). The flag routes through the
///   image's launcher, so `restart_in_frontend` refreshes the first-run
///   record before spawning.
/// * a plain installation → the v0.9.9 vehicles: the GUI binary DIRECTLY
///   (the launcher's first-run layer must not sit between a mid-session
///   switch and the product UI) with no arguments, and the launcher for a
///   TUI destination (its validated terminal adapter opens the window).
///
/// Pure (no environment access) so the routing matrix is testable on any
/// host; `restart_vehicle` and `restart_in_frontend` feed it the live
/// detection.
pub fn switch_vehicle_for(
    target: Frontend,
    appimage: Option<&Path>,
) -> Option<(PathBuf, Vec<OsString>)> {
    if let Some(image) = appimage {
        let flag = match target {
            Frontend::Gui => "--gui",
            Frontend::Tui => "--tui",
        };
        return Some((image.to_path_buf(), vec![OsString::from(flag)]));
    }
    let binary = match target {
        Frontend::Gui => find_frontend_binary(target).ok()?,
        Frontend::Tui => find_sibling_binary(LAUNCHER_BINARY_NAME)?,
    };
    Some((binary, Vec::new()))
}

/// v0.9.9: the restart vehicle for a switch into `target`.
///
/// * `Frontend::Gui` → the GUI BINARY itself. The switch has already gated
///   the destination's requirements, so the launcher's first-run/wizard
///   layer must not sit between the switch and the product UI — after a
///   version upgrade its stale setup record opened the Requirements wizard
///   instead of the app (the "F1 crashed" report).
/// * `Frontend::Tui` → the LAUNCHER. The caller (the GUI) has no controlling
///   TTY, so the launcher's terminal-window adapter is exactly what the TUI
///   destination needs; and the TUI launch path never shows the wizard.
/// * v0.9.10: under an AppImage, both destinations ride the .AppImage FILE
///   — a sibling binary lives inside the temporary `/tmp/.mount_*` payload,
///   which is unmounted when this process tree exits (the "crashes midway"
///   switch report); re-executing the image gives the restart a mount of
///   its own.
pub fn restart_vehicle(target: Frontend) -> Option<PathBuf> {
    switch_vehicle_for(target, appimage_launch_source().as_deref()).map(|(binary, _)| binary)
}

/// Decide a requested switch against the current requirement manifest. This
/// is the gate BOTH frontends call before anything else: the destination's
/// mandatory requirements first, then the restart vehicle — the destination
/// binary for a GUI target, the launcher for a TUI target (it opens the
/// terminal window), each falling back to the other when its preferred
/// vehicle is absent.
pub fn decide_switch(destination: Frontend) -> SwitchDecision {
    let requirements = requirements::collect_requirements();
    let missing = requirements::frontend_gate(destination, &requirements);
    let binary = restart_vehicle(destination).or_else(|| {
        // The preferred vehicle is absent: the other candidate can still
        // perform the restart (the GUI binary directly, or the launcher).
        find_sibling_binary(LAUNCHER_BINARY_NAME)
            .or_else(|| find_frontend_binary(destination).ok())
    });
    decide_from(destination, missing, binary)
}

/// Human name of a frontend for notes ("graphical interface" / "terminal
/// interface").
pub fn frontend_label(frontend: Frontend) -> &'static str {
    match frontend {
        Frontend::Gui => "graphical interface",
        Frontend::Tui => "terminal interface",
    }
}

/// The blocked-switch explanation: the destination's missing mandatory
/// requirements, named like the Requirements screen names them.
fn blocked_note(destination: Frontend, missing: &[&str]) -> String {
    let requirements = requirements::collect_requirements();
    let names: Vec<&str> = requirements
        .iter()
        .filter(|requirement| missing.contains(&requirement.id))
        .map(|requirement| requirement.name)
        .collect();
    format!(
        "the {} is unavailable (missing: {}). Install the requirement and re-run sakura-netscope --requirements.",
        frontend_label(destination),
        if names.is_empty() {
            missing.join(", ")
        } else {
            names.join(", ")
        }
    )
}

/// v0.9.7 (Blueprint 4.2.0 §21.10): the restart-based interface switch —
/// the ONE routine F1, the About `Switch to …` action and the Settings
/// `Default interface` row run. Flips the saved default to `target`, starts
/// the restart vehicle detached (v0.9.9: the GUI binary directly for a GUI
/// target — never through the launcher's first-run wizard; the launcher for
/// a TUI target, which opens the terminal window), and tells the caller to
/// exit. Every failure path restores the previous default and returns an
/// explanatory note; `Ok(())` means the caller may quit and the destination
/// takes over.
pub fn restart_in_frontend(target: Frontend) -> Result<(), String> {
    // The graphical interface needs a graphical session to open its window
    // in; a headless switch would close the TUI into nothing. Explain and
    // keep the current frontend running.
    if target == Frontend::Gui
        && std::env::var_os("WAYLAND_DISPLAY").is_none()
        && std::env::var_os("DISPLAY").is_none()
    {
        return Err(
            "no graphical session is available, so the graphical interface cannot open here."
                .into(),
        );
    }
    match decide_switch(target) {
        SwitchDecision::Blocked { missing, .. } => Err(blocked_note(target, &missing)),
        SwitchDecision::Proceed { .. } => {
            // 1. Persist the flipped default first; a failed save changes
            //    nothing and keeps the current frontend running.
            let paths = crate::persistence::AppPaths::discover();
            let mut settings = paths
                .load_settings()
                .unwrap_or_else(|_| crate::model::Settings::default_for_system());
            let previous = settings.default_interface.clone();
            settings.default_interface = match target {
                Frontend::Gui => "gui".into(),
                Frontend::Tui => "tui".into(),
            };
            settings.validate();
            if let Err(error) = paths.save_settings(&settings) {
                return Err(format!(
                    "could not save the {} as the default interface: {error}",
                    frontend_label(target)
                ));
            }
            let rollback = || {
                let mut restored = settings.clone();
                restored.default_interface = previous.clone();
                restored.validate();
                paths.save_settings(&restored).is_ok()
            };
            // 2. v0.9.10: the restart vehicle. Under an AppImage the switch
            //    re-executes THE .AppImage FILE with `--gui`/`--tui` — the
            //    sibling binaries live inside the temporary mount that is
            //    unmounted when THIS process exits, so spawning them killed
            //    the restart midway; a fresh runtime instance owns the new
            //    mount. A plain installation keeps the v0.9.9 vehicles: the
            //    GUI binary directly (never through the first-run layer) and
            //    the launcher for a TUI target. Either falls back to the
            //    other candidate when its preferred vehicle is absent.
            let restart = switch_vehicle_for(target, appimage_launch_source().as_deref()).or_else(
                || {
                    find_sibling_binary(LAUNCHER_BINARY_NAME)
                        .map(|binary| (binary, Vec::new()))
                        .or_else(|| find_frontend_binary(target).ok().map(|binary| (binary, Vec::new())))
                },
            );
            let Some((restart, arguments)) = restart else {
                let _ = rollback();
                return Err(
                    "the interface switch needs the destination frontend binary (GUI) or the sakura-netscope launcher (TUI) next to this one. Rebuild the workspace or reinstall Sakura NetScope.".into(),
                );
            };
            // v0.9.10: the AppImage route (and the launcher fallback) rides
            // the launcher, whose first-run layer must never hijack the
            // restart. The switch has ALREADY gated the destination's
            // mandatory requirements — the exact facts the setup record
            // persists — so a stale record is refreshed exactly like the
            // launcher does for an explicit frontend flag that reached the
            // product UI.
            let rides_the_launcher = !arguments.is_empty()
                || restart
                    .file_name()
                    .is_some_and(|name| name == LAUNCHER_BINARY_NAME);
            if rides_the_launcher {
                let manifest = requirements::collect_requirements();
                if requirements::first_run_needed(&manifest) {
                    let _ = requirements::complete_setup(&manifest);
                }
            }
            // 3. Spawn detached: its own process group and null stdio keep the
            //    restart independent of the caller's terminal lifecycle. The
            //    vehicle's stderr is mirrored into the app's cache log so a
            //    failed restart on an exotic host leaves a diagnosable trace
            //    instead of vanishing with the null stdio.
            if let Err(error) = spawn_detached_with(&restart, &arguments, Some(&paths)) {
                let restored = rollback();
                return Err(format!(
                    "starting the {} failed: {error}{}",
                    frontend_label(target),
                    if restored { "" } else { " (also could not restore the previous default)" }
                ));
            }
            Ok(())
        }
    }
}

/// Start `binary` fully detached: its own process group (immune to the
/// caller's exit signals) and null stdio (nothing it writes can corrupt the
/// caller's terminal). v0.9.67: when `binary` is one of THIS product's own
/// binaries and the bundled runtime loader context is live, it rides that
/// loader — the .AppImage FILE (the AppImage route's vehicle) and host
/// programs stay on the classic direct exec, because the AppImage runtime
/// is a static ELF that starts the loader dance through its own AppRun
/// anyway. The child is deliberately not reaped — the launcher
/// outlives the frontend that spawned it.
///
/// v0.9.10: `arguments` support — the AppImage vehicle needs `--gui`/
/// `--tui`. When `paths` is given, the vehicle's stderr is also mirrored to
/// `<cache>/frontend-restart.log` (truncated per restart): a restart that
/// dies on an exotic host leaves a trace instead of disappearing into the
/// null stdio. stdin and stdout stay null — the GUI owns no console and a
/// TUI destination gets its terminal from the launcher's adapter.
#[cfg(unix)]
pub fn spawn_detached_with(
    binary: &Path,
    arguments: &[OsString],
    paths: Option<&crate::persistence::AppPaths>,
) -> std::io::Result<()> {
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    // The vehicle's stderr is mirrored into the app's cache log (truncated
    // per restart) so a restart that dies on an exotic host leaves a
    // diagnosable trace instead of vanishing with the null stdio.
    let stderr_log = paths.and_then(|paths| {
        let log = paths.cache_dir.join("frontend-restart.log");
        std::fs::create_dir_all(&paths.cache_dir).ok()?;
        std::fs::File::create(log).ok().map(Stdio::from)
    });
    let child = crate::platform::rtld::command(binary)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stderr_log.unwrap_or(Stdio::null()))
        .process_group(0)
        .spawn()?;
    std::mem::forget(child);
    Ok(())
}

/// Start `binary` detached with no arguments and no log (the bootstrap
/// screen's launch path).
#[cfg(unix)]
pub fn spawn_detached(binary: &Path) -> std::io::Result<()> {
    spawn_detached_with(binary, &[], None)
}

#[cfg(not(unix))]
pub fn spawn_detached_with(
    binary: &Path,
    arguments: &[OsString],
    _paths: Option<&crate::persistence::AppPaths>,
) -> std::io::Result<()> {
    use std::process::Stdio;
    let child = crate::platform::rtld::command(binary)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::mem::forget(child);
    Ok(())
}

#[cfg(not(unix))]
pub fn spawn_detached(binary: &std::path::Path) -> std::io::Result<()> {
    spawn_detached_with(binary, &[], None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_decision_blocks_on_missing_gui_runtime() {
        // On a machine without the WebKitGTK runtime the GUI switch must be
        // blocked with the exact missing requirement, never silently run —
        // even when the destination binary itself is present. The decision
        // matrix is exercised through `decide_from` so the assertion holds
        // on every host, not only on boxes that happen to lack WebKitGTK.
        let manifest = requirements::collect_requirements();
        assert!(
            manifest.iter().any(|row| row.id == "gui-webkit2gtk"),
            "the injected row must stay a real manifest row"
        );
        match decide_from(
            Frontend::Gui,
            vec!["gui-webkit2gtk"],
            Some(PathBuf::from("/usr/bin/sakura-netscope-gui")),
        ) {
            SwitchDecision::Proceed { .. } => {
                panic!("a missing GUI runtime must block the switch")
            }
            SwitchDecision::Blocked { missing, .. } => {
                assert_eq!(missing, vec!["gui-webkit2gtk"]);
            }
        }
    }

    #[test]
    fn switch_decision_blocks_when_the_sibling_binary_is_absent() {
        // Every requirement satisfied but no sibling binary — exactly the
        // `cargo test` situation, where the running executable is the test
        // harness in target/debug/deps: blocked with the explicit
        // frontend-binary explanation, never a silent Proceed.
        match decide_from(Frontend::Gui, Vec::new(), None) {
            SwitchDecision::Proceed { .. } => {
                panic!("a missing sibling binary must block the switch")
            }
            SwitchDecision::Blocked { missing, .. } => {
                assert_eq!(missing, vec!["frontend-binary"]);
            }
        }
    }

    #[test]
    fn switch_decision_proceeds_when_gate_and_binary_are_ready() {
        let binary = PathBuf::from("/opt/sakura/usr/bin/sakura-netscope-gui");
        match decide_from(Frontend::Tui, Vec::new(), Some(binary.clone())) {
            SwitchDecision::Proceed {
                destination,
                binary: found,
            } => {
                assert_eq!(destination, Frontend::Tui);
                assert_eq!(found, binary);
            }
            SwitchDecision::Blocked { .. } => {
                panic!("a satisfied gate plus a sibling binary must proceed")
            }
        }
    }

    #[test]
    fn live_switch_decision_stays_coherent_on_any_host() {
        // The live wrapper must stay coherent whatever this machine has
        // installed: it proceeds only with a destination binary that exists
        // on disk, and every block explains itself.
        for destination in [Frontend::Gui, Frontend::Tui] {
            match decide_switch(destination) {
                SwitchDecision::Proceed { binary, .. } => assert!(binary.is_file()),
                SwitchDecision::Blocked { missing, .. } => assert!(!missing.is_empty()),
            }
        }
    }

    #[test]
    fn restart_reports_blocked_switches_without_touching_settings() {
        // A blocked destination (here: no sibling launcher/frontend binary
        // exists next to the test harness, and the runtime gate may also
        // block) must return a note, never spawn anything.
        let target = if crate::persistence::AppPaths::discover()
            .load_settings()
            .map(|settings| settings.default_interface == "tui")
            .unwrap_or(false)
        {
            Frontend::Gui
        } else {
            Frontend::Tui
        };
        // The test harness has no sibling binaries, so either the gate or the
        // binary resolution blocks; both paths return Err and print nothing.
        if let SwitchDecision::Proceed { .. } = decide_switch(target) {
            // Unexpected on a test host, but if it proceeds the restart would
            // genuinely run — skip the assertion in that unlikely case.
            return;
        }
        assert!(restart_in_frontend(target).is_err());
    }

    #[test]
    fn blocked_note_names_the_missing_requirements() {
        let note = blocked_note(Frontend::Gui, &["gui-webkit2gtk"]);
        assert!(note.contains("graphical interface"), "{note}");
        assert!(note.contains("--requirements"), "{note}");
    }

    #[test]
    fn restart_vehicle_prefers_the_gui_binary_and_the_tui_launcher() {
        // v0.9.9: a GUI switch must restart DIRECTLY into the GUI binary —
        // never through the launcher, whose first-run wizard hijacked
        // post-upgrade switches into the Requirements screen. A TUI switch
        // rides the launcher, whose terminal-window adapter the TUI needs.
        // Whatever this host has on disk, the routing must hold.
        if let Some(binary) = restart_vehicle(Frontend::Gui) {
            assert!(
                binary.file_name().is_some_and(|name| name == "sakura-netscope-gui"),
                "a GUI switch must restart into the GUI binary, got {}",
                binary.display()
            );
        }
        if let Some(binary) = restart_vehicle(Frontend::Tui) {
            assert!(
                binary.file_name().is_some_and(|name| name == "sakura-netscope"),
                "a TUI switch must ride the launcher, got {}",
                binary.display()
            );
        }
    }

    #[test]
    fn the_appimage_route_reexecutes_the_image_with_the_frontend_flag() {
        // v0.9.10: under an AppImage both destinations must re-execute THE
        // .AppImage FILE — the sibling binaries live inside the temporary
        // /tmp/.mount_* payload that is unmounted when the caller exits, so
        // spawning them killed the restart midway. The image is spawned with
        // the destination flag so its launcher opens the requested frontend.
        let image = PathBuf::from("/home/owner/AppImages/SakuraNetScope.AppImage");
        for (target, flag) in [(Frontend::Gui, "--gui"), (Frontend::Tui, "--tui")] {
            let (binary, arguments) = switch_vehicle_for(target, Some(&image))
                .unwrap_or_else(|| panic!("the AppImage route must resolve for {target:?}"));
            assert_eq!(binary, image, "the vehicle is the image itself");
            assert_eq!(arguments, vec![OsString::from(flag)], "the flag routes the launcher");
        }
        // No AppImage context: no arguments ride the direct binary vehicles.
        if let Some((_, arguments)) = switch_vehicle_for(Frontend::Gui, None) {
            assert!(arguments.is_empty(), "the direct GUI binary takes no arguments");
        }
    }

    #[test]
    fn frontend_labels_are_human_words() {
        assert_eq!(frontend_label(Frontend::Gui), "graphical interface");
        assert_eq!(frontend_label(Frontend::Tui), "terminal interface");
    }
}
