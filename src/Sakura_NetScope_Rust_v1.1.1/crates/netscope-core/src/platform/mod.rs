use anyhow::Context;
use std::path::{Path, PathBuf};

pub mod desktop_entry;
pub mod fonts;
mod icon;
pub mod rtld;

pub use desktop_entry::{
    APP_WINDOW_IDENTITY, DESKTOP_ENTRY_NAME, DESKTOP_ICON_NAME, desktop_directory,
    desktop_entry_contents, desktop_entry_path, desktop_icon_path, desktop_shortcut_path,
    install_desktop_integration,
};
pub use fonts::{CUSTOM_FONT_FAMILY, fonts_embedded};
pub use icon::app_icon_bytes;
pub use rtld::{RTLD_ENV, RTLD_LIBRARY_PATH_ENV, RTLD_TARGET_ENV};

/// UI language suggested by the system locale: "fa" when any locale
/// environment variable names Persian, otherwise "en". Used only until the
/// user saves an explicit language choice in Settings.
pub fn system_language_code() -> &'static str {
    for key in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        let Ok(value) = std::env::var(key) else {
            continue;
        };
        for tag in value.split([',', ':', ';']) {
            let tag = tag.trim().to_ascii_lowercase();
            if tag.starts_with("fa") {
                return "fa";
            }
        }
    }
    "en"
}

/// v0.4.3: the desktop's own light/dark colour-scheme preference, used when
/// the appearance mode is set to "system".
///
/// Sources, best-effort in order: the `COLOR_SCHEME`/`DESKTOP_THEME`
/// conventions are not standard, so the real checks are GNOME/Cinnamon/MATE
/// `gsettings` (`org.gnome.desktop.interface color-scheme`), KDE's
/// `kreadconfig`/`kreadconfig5` on `kdeglobals`, and the freedesktop
/// `~/.config/kdeglobals` file as a parser fallback. When nothing can be
/// read — headless boxes, exotic desktops, Windows/macOS without a registry
/// adapter — the answer is Dark, the application's historical default.
pub fn system_preferred_appearance() -> crate::theme::Appearance {
    #[cfg(target_os = "linux")]
    {
        if let Some(answer) = linux_desktop_appearance() {
            return answer;
        }
    }
    crate::theme::Appearance::Dark
}

/// v0.9.40: the desktop's reduced-motion preference, best effort — the
/// OS-level signal the GUI's ambient motion (the sidebar's falling-blossom
/// midground) downgrades to its calmer profile with. GNOME / Cinnamon /
/// MATE / anything speaking the gsettings schema answers through the
/// `enable-animations` switch; KDE answers through `AnimationDurationFactor`
/// (kreadconfig6 first, the kreadconfig5 fallback); a plain desktop with
/// neither answers reports NO preference, and the application's own
/// Appearance settings always speak louder (the explicit reduced-motion
/// override wins outright; see the GUI's `PetalMotionMode::resolve`).
/// Read through the same bounded-subprocess adapter pattern as the
/// appearance probe above.
pub fn system_prefers_reduced_motion() -> bool {
    #[cfg(target_os = "linux")]
    {
        if let Some(answer) = linux_prefers_reduced_motion() {
            return answer;
        }
    }
    false
}

#[cfg(target_os = "linux")]
fn linux_prefers_reduced_motion() -> Option<bool> {
    use std::process::{Command, Stdio};

    let run = |program: &str, args: &[&str]| -> Option<String> {
        let output = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    };

    // GNOME & friends: "false" is the desktop asking for less motion.
    if let Some(animations) = run(
        "gsettings",
        &["get", "org.gnome.desktop.interface", "enable-animations"],
    ) {
        if animations.eq_ignore_ascii_case("false") {
            return Some(true);
        }
        if animations.eq_ignore_ascii_case("true") {
            return Some(false);
        }
    }

    // KDE Plasma: a zero AnimationDurationFactor is "disable animations".
    for reader in ["kreadconfig6", "kreadconfig5"] {
        if let Some(factor) = run(
            reader,
            &["--group", "KDE", "--key", "AnimationDurationFactor"],
        ) {
            let factor = factor.trim();
            if factor == "0" || factor == "0.0" {
                return Some(true);
            }
            if !factor.is_empty() {
                return Some(false);
            }
        }
    }

    None
}

#[cfg(target_os = "linux")]
fn linux_desktop_appearance() -> Option<crate::theme::Appearance> {
    use crate::theme::Appearance;
    use std::process::{Command, Stdio};

    let run = |program: &str, args: &[&str]| -> Option<String> {
        let output = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
    };

    // GNOME / Cinnamon / MATE / anything speaking the gsettings schema.
    if let Some(scheme) = run(
        "gsettings",
        &["get", "org.gnome.desktop.interface", "color-scheme"],
    ) {
        let scheme = scheme.trim_matches(['\"', '\'']).to_ascii_lowercase();
        if scheme.contains("prefer-dark") {
            return Some(Appearance::Dark);
        }
        if scheme.contains("prefer-light") {
            return Some(Appearance::Light);
        }
    }

    // KDE Plasma: kdeglobals may carry ColorScheme (e.g. BreezeLight).
    for reader in ["kreadconfig6", "kreadconfig5", "kreadconfig"] {
        if command_exists(reader) {
            if let Some(name) = run(
                reader,
                &[
                    "--file",
                    "kdeglobals",
                    "--group",
                    "General",
                    "--key",
                    "ColorScheme",
                ],
            ) {
                let lowered = name.trim_matches(['\"', '\'']).to_ascii_lowercase();
                if lowered.contains("light") || lowered.contains("bright") {
                    return Some(Appearance::Light);
                }
                if lowered.contains("dark") {
                    return Some(Appearance::Dark);
                }
            }
            break;
        }
    }

    // Parser fallback for desktops where the query tools are absent.
    if let Some(home) = dirs::home_dir() {
        if let Ok(raw) = std::fs::read_to_string(home.join(".config").join("kdeglobals")) {
            for line in raw.lines() {
                if let Some((key, value)) = line.trim().split_once('=') {
                    if key.trim().eq_ignore_ascii_case("ColorScheme") {
                        let lowered = value.trim().to_ascii_lowercase();
                        if lowered.contains("light") || lowered.contains("bright") {
                            return Some(Appearance::Light);
                        }
                        if lowered.contains("dark") {
                            return Some(Appearance::Dark);
                        }
                    }
                }
            }
        }
    }
    None
}

/// Pick a Wayland-first GTK backend order without overriding an explicit user choice.
/// GTK 3 accepts a comma-separated backend list and tries it in order.
pub fn preferred_gdk_backend_override(
    explicit_backend: Option<&str>,
    wayland_available: bool,
) -> Option<&'static str> {
    if explicit_backend.is_some_and(|value| !value.trim().is_empty()) {
        return None;
    }
    wayland_available.then_some("wayland,x11")
}

/// Configure GTK before Dioxus creates its first window.
///
/// On Linux, a Wayland session gets `wayland,x11`: native Wayland is preferred,
/// while X11 remains a fallback if the Wayland backend cannot be opened. An
/// existing GDK_BACKEND is always respected (including explicit X11 testing).
pub fn configure_display_backend() {
    #[cfg(target_os = "linux")]
    {
        let explicit = std::env::var("GDK_BACKEND").ok();
        let wayland_available = std::env::var_os("WAYLAND_DISPLAY").is_some();
        if let Some(order) = preferred_gdk_backend_override(explicit.as_deref(), wayland_available)
        {
            // SAFETY: this runs synchronously in main before GTK/Dioxus initialises
            // the display and before the app starts worker threads.
            unsafe {
                std::env::set_var("GDK_BACKEND", order);
            }
        }
    }
}

/// Best-effort display-session hint for About/Diagnostics.
/// This reports the requested/preferred backend order, not the backend confirmed
/// by the GTK display object at runtime.
pub fn display_session_hint() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        if let Ok(backend) = std::env::var("GDK_BACKEND") {
            if let Some(first) = backend
                .split(',')
                .map(str::trim)
                .find(|part| !part.is_empty())
            {
                if first.eq_ignore_ascii_case("wayland") {
                    return if backend
                        .split(',')
                        .skip(1)
                        .any(|part| part.trim().eq_ignore_ascii_case("x11"))
                    {
                        "Wayland preferred; X11 fallback configured (not runtime-verified)"
                    } else {
                        "Wayland requested (not runtime-verified)"
                    };
                }
                if first.eq_ignore_ascii_case("x11") {
                    return "X11 requested (not runtime-verified)";
                }
            }
        }
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return "Wayland session detected; GTK backend not confirmed";
        }
        if std::env::var_os("DISPLAY").is_some() {
            return "X11 session detected; GTK backend not confirmed";
        }
        "Unknown display session"
    }
    #[cfg(target_os = "windows")]
    {
        "Windows native"
    }
    #[cfg(target_os = "macos")]
    {
        "macOS native"
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        "Unknown platform"
    }
}

/// Whether this desktop backend can provide Sakura-owned window controls.
///
/// Linux and Windows use Tao's compositor/OS initiated drag and resize APIs.
/// Dioxus Desktop's current Tao backend does not expose the required borderless
/// resize initiation on macOS, so macOS retains its native frame until a native
/// AppKit adapter is added and tested. This is a toolkit integration limitation,
/// not a detected desktop-environment decision.
pub const fn custom_window_controls_supported() -> bool {
    cfg!(any(target_os = "linux", target_os = "windows"))
}

/// Explain why custom controls are unavailable on this build.
pub const fn custom_window_controls_unavailable_reason() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Custom controls are not enabled on this build because the current Tao adapter does not expose native macOS borderless resize handling. Native macOS controls remain available."
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        "Custom window controls are not supported on this platform; native window controls remain available."
    }
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    {
        "Custom Sakura window controls are supported on this platform."
    }
}

/// Resolve an executable once through the current process PATH.
/// Platform-specific path extensions are handled without shell invocation.
pub fn find_executable(program: &str) -> Option<PathBuf> {
    if program.is_empty()
        || program.contains(std::path::MAIN_SEPARATOR)
        || program.contains('/')
        || program.contains('\\')
    {
        return None;
    }
    let path = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path) {
        let candidate = directory.join(program);
        if is_runnable_file(&candidate) {
            return Some(candidate);
        }
        #[cfg(windows)]
        if candidate.extension().is_none() {
            let extensions =
                std::env::var_os("PATHEXT").unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".into());
            for extension in extensions.to_string_lossy().split(';') {
                let extension = extension.trim().trim_start_matches('.');
                if extension.is_empty() {
                    continue;
                }
                let candidate = candidate.with_extension(extension);
                if is_runnable_file(&candidate) {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

pub fn command_exists(program: &str) -> bool {
    find_executable(program).is_some()
}

/// Quote a value for safe interpolation into a generated shell script.
pub fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// v0.8.0: the per-terminal window-identity arguments that make a spawned
/// terminal window carry THIS product's class/app_id — so docks and taskbars
/// group it under the app's own desktop-entry icon (StartupWMClass match)
/// instead of the terminal's default icon. GTK option style (`--flag=value`)
/// for terminals built on GOption, separate tokens where the CLI documents
/// them that way. Terminals that offer no class override (konsole, kgx,
/// ptyxis, the x-terminal-emulator dispatcher) return no args: their window
/// keeps the terminal's own identity, a documented limitation.
fn terminal_identity_args(terminal: &str) -> Vec<std::ffi::OsString> {
    use std::ffi::OsString;
    let class: OsString = APP_WINDOW_IDENTITY.into();
    match terminal {
        // kitty: --class sets the X11 WM_CLASS class part and the Wayland app_id.
        // A frontend handoff intentionally exits the terminal child; disable
        // Kitty's OS-window close confirmation for this app-owned window so
        // the old TUI window closes instead of waiting for another key press.
        "kitty" => vec![
            "--class".into(),
            class,
            "--override".into(),
            "confirm_os_window_close=0".into(),
        ],
        // alacritty: --class <general>|<instance>; general is the Wayland app_id.
        "alacritty" => vec!["--class".into(), class],
        // ghostty: --class=<gtk-application-id> opens a custom instance.
        "ghostty" => vec![OsString::from(format!("--class={APP_WINDOW_IDENTITY}"))],
        // foot: --app-id sets the Wayland app_id (foot is Wayland-only).
        "foot" => vec![OsString::from(format!("--app-id={APP_WINDOW_IDENTITY}"))],
        // wezterm: start options accept --class before the "--" command.
        "wezterm" => vec!["--class".into(), class],
        // GTK/GOption terminals accept the single-token --flag=value form.
        "xfce4-terminal" | "mate-terminal" | "gnome-terminal" | "tilix" => {
            vec![OsString::from(format!("--class={APP_WINDOW_IDENTITY}"))]
        }
        "xterm" => vec!["-class".into(), class],
        // urxvt: -name sets the WM_CLASS instance part (and the resource name).
        "urxvt" => vec!["-name".into(), class],
        _ => Vec::new(),
    }
}

/// Open a terminal and run an executable with a separate argument vector.
/// This is the preferred path for interactive tasks such as SSH: no shell
/// wrapper is generated, and the child receives the terminal's real streams.
/// v0.8.0: every supported terminal also receives the product's window
/// class/app-id so the dock shows the app's icon for the opened window.
pub fn launch_program_in_terminal(
    title: &str,
    executable: &Path,
    command_args: &[std::ffi::OsString],
) -> anyhow::Result<()> {
    use std::{
        ffi::OsString,
        process::{Command, Stdio},
    };

    let title = OsString::from(title);
    let title_text = title.to_string_lossy().to_string();
    // v0.9.67: when the program to run is one of THIS product's binaries,
    // it rides the BUNDLED runtime loader. The terminal itself is a host
    // process; a plain kernel exec of our binary would hand it the HOST's
    // ld.so — the exact `GLIBC_2.43 not found` death a Mint friend saw —
    // so the terminal is asked to run [loader, --library-path, <path>,
    // binary] instead. The child's SAKURA_RTLD_TARGET travels through the
    // terminal's own environment (terminals pass their env to the command
    // they open), so the binary still knows its real path — /proc/self/exe
    // under the loader names the LOADER, not the program.
    let launch = rtld::wrapped(executable);
    let program_argv: Vec<OsString> = match &launch {
        Some(launch) => launch.argv().to_vec(),
        None => vec![executable.as_os_str().to_os_string()],
    };
    // One candidate per terminal: its identity args + its title/prefix args +
    // the program argv + the command's own arguments.
    let with_command = |terminal: &str, mut prefix: Vec<OsString>| {
        prefix.extend(terminal_identity_args(terminal));
        prefix.extend(program_argv.clone());
        prefix.extend(command_args.iter().cloned());
        prefix
    };
    let title_flag = |flag: &str| vec![OsString::from(flag), title.clone()];

    let candidates: Vec<(&str, Vec<OsString>)> = vec![
        ("kitty", with_command("kitty", title_flag("--title"))),
        (
            "ghostty",
            with_command("ghostty", {
                let mut args = title_flag("--title");
                args.push(OsString::from("-e"));
                args
            }),
        ),
        ("foot", with_command("foot", title_flag("--title"))),
        (
            "alacritty",
            with_command("alacritty", {
                let mut args = title_flag("--title");
                args.push(OsString::from("-e"));
                args
            }),
        ),
        (
            "wezterm",
            with_command(
                "wezterm",
                vec!["start".into(), "--always-new-process".into(), "--".into()],
            ),
        ),
        (
            "konsole",
            with_command(
                "konsole",
                vec![
                    "--separate".into(),
                    "-p".into(),
                    format!("tabtitle={title_text}").into(),
                    "-e".into(),
                ],
            ),
        ),
        (
            "gnome-terminal",
            with_command(
                "gnome-terminal",
                vec![format!("--title={title_text}").into(), "--".into()],
            ),
        ),
        (
            "xfce4-terminal",
            with_command(
                "xfce4-terminal",
                vec![
                    "--disable-server".into(),
                    format!("--title={title_text}").into(),
                    "--execute".into(),
                ],
            ),
        ),
        (
            "mate-terminal",
            with_command(
                "mate-terminal",
                vec![format!("--title={title_text}").into(), "--".into()],
            ),
        ),
        (
            "tilix",
            with_command(
                "tilix",
                vec![
                    "--new-window".into(),
                    format!("--title={title_text}").into(),
                    "-e".into(),
                ],
            ),
        ),
        (
            "kgx",
            with_command("kgx", vec!["--title".into(), title.clone(), "--".into()]),
        ),
        (
            "ptyxis",
            with_command("ptyxis", vec!["--title".into(), title.clone(), "--".into()]),
        ),
        (
            "xterm",
            with_command("xterm", vec!["-T".into(), title.clone(), "-e".into()]),
        ),
        (
            "urxvt",
            with_command("urxvt", vec!["-title".into(), title.clone(), "-e".into()]),
        ),
        (
            "x-terminal-emulator",
            with_command(
                "x-terminal-emulator",
                vec!["-T".into(), title.clone(), "-e".into()],
            ),
        ),
    ];

    let mut failures = Vec::new();
    for (terminal, args) in candidates {
        if !command_exists(terminal) {
            continue;
        }
        let mut command = Command::new(terminal);
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(launch) = &launch {
            command.env(rtld::RTLD_TARGET_ENV, launch.target_env());
        }
        match command.spawn()
        {
            Ok(_) => return Ok(()),
            Err(error) => failures.push(format!("{terminal}: {error}")),
        }
    }

    if failures.is_empty() {
        anyhow::bail!(
            "No supported terminal emulator found. Install a supported terminal such as Kitty, Ghostty, Foot, Alacritty, WezTerm, Konsole, GNOME Terminal, XFCE Terminal, MATE Terminal, Tilix, KGX, Ptyxis or XTerm."
        );
    }
    anyhow::bail!(
        "Could not launch a terminal emulator: {}",
        failures.join("; ")
    )
}

/// Write a small self-cleaning wrapper script and open it in a terminal window.
/// This legacy path is still used by the remaining privileged SSH setup tasks;
/// interactive SSH client sessions use `launch_program_in_terminal` instead.

pub fn run_in_terminal(title: &str, body: &str, tasks_dir: &Path) -> anyhow::Result<()> {
    let _ = std::fs::create_dir_all(tasks_dir);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(tasks_dir, std::fs::Permissions::from_mode(0o700));
    }
    let sequence = format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_nanos())
            .unwrap_or(0)
    );
    let wrapper = tasks_dir.join(format!("task-{sequence}.sh"));
    let quoted_title = shell_quote(&format!("Sakura NetScope — {title}"));
    let script = format!(
        "#!/usr/bin/env bash\n# Generated by Sakura NetScope; removes itself after use.\n\
         printf '\\033]2;{quoted_title}\\007'\n{body}\n\
         rc=$?\n\
         printf '\\n\\033[1;36mTask finished (exit %%s).\\033[0m\\n' \"$rc\"\n\
         read -r -p 'Press Enter to close this window... ' _\n\
         rm -f -- \"$0\" 2>/dev/null || :\n\
         exit \"$rc\"\n",
    );
    std::fs::write(&wrapper, script).context("writing terminal task script")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o700))
            .context("making terminal task script executable")?;
    }
    launch_terminal(&wrapper, title)
}

fn launch_terminal(wrapper: &Path, title: &str) -> anyhow::Result<()> {
    use std::process::{Command, Stdio};
    let wrapper = wrapper.display().to_string();
    let title = title.to_string();
    // v0.8.0: the same window-identity flags as `launch_program_in_terminal`,
    // so privileged SSH task windows also group under the app icon.
    let identity = |terminal: &str| -> Vec<String> {
        terminal_identity_args(terminal)
            .into_iter()
            .map(|argument| argument.to_string_lossy().to_string())
            .collect()
    };
    let candidates: [(&str, Vec<String>); 15] = [
        ("kitty", {
            let mut args = identity("kitty");
            args.splice(0..0, ["--title".into(), title.clone()]);
            args.push(wrapper.clone());
            args
        }),
        ("ghostty", {
            let mut args = identity("ghostty");
            args.splice(0..0, ["--title".into(), title.clone()]);
            args.push("-e".into());
            args.push(wrapper.clone());
            args
        }),
        ("foot", {
            let mut args = identity("foot");
            args.splice(0..0, ["--title".into(), title.clone()]);
            args.push(wrapper.clone());
            args
        }),
        ("alacritty", {
            let mut args = identity("alacritty");
            args.splice(0..0, ["--title".into(), title.clone()]);
            args.push("-e".into());
            args.push(wrapper.clone());
            args
        }),
        ("wezterm", {
            let mut args = vec!["start".to_string(), "--always-new-process".to_string()];
            args.extend(identity("wezterm"));
            args.push("--".into());
            args.push(wrapper.clone());
            args
        }),
        (
            "konsole",
            vec![
                "--separate".into(),
                "-p".into(),
                format!("tabtitle={title}"),
                "-e".into(),
                wrapper.clone(),
            ],
        ),
        ("gnome-terminal", {
            let mut args = identity("gnome-terminal");
            args.insert(0, format!("--title={title}"));
            args.push("--".into());
            args.push(wrapper.clone());
            args
        }),
        ("xfce4-terminal", {
            let mut args = identity("xfce4-terminal");
            args.insert(0, "--disable-server".to_string());
            args.push(format!("--title={title}"));
            args.push(format!("--command={wrapper}"));
            args
        }),
        ("mate-terminal", {
            let mut args = identity("mate-terminal");
            args.insert(0, format!("--title={title}"));
            args.push("--".into());
            args.push(wrapper.clone());
            args
        }),
        ("tilix", {
            let mut args = identity("tilix");
            args.insert(0, "--new-window".to_string());
            args.push(format!("--title={title}"));
            args.push("-e".into());
            args.push(wrapper.clone());
            args
        }),
        (
            "kgx",
            vec![format!("--title={title}"), "--".into(), wrapper.clone()],
        ),
        (
            "ptyxis",
            vec![
                "--new-window".into(),
                format!("--title={title}"),
                "-e".into(),
                wrapper.clone(),
            ],
        ),
        ("xterm", {
            let mut args = identity("xterm");
            args.splice(0..0, ["-T".to_string(), title.clone()]);
            args.push("-e".into());
            args.push(wrapper.clone());
            args
        }),
        ("urxvt", {
            let mut args = identity("urxvt");
            args.splice(0..0, ["-title".to_string(), title.clone()]);
            args.push("-e".into());
            args.push(wrapper.clone());
            args
        }),
        (
            "x-terminal-emulator",
            vec!["-T".into(), title.clone(), "-e".into(), wrapper.clone()],
        ),
    ];
    for (program, args) in candidates {
        if command_exists(program) {
            Command::new(program)
                .args(args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .with_context(|| format!("launching {program}"))?;
            return Ok(());
        }
    }
    anyhow::bail!(
        "No supported terminal emulator found. Install kitty, ghostty, foot, alacritty, konsole, gnome-terminal or xterm."
    )
}

#[cfg(unix)]
fn is_runnable_file(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(windows)]
fn is_runnable_file(path: &std::path::Path) -> bool {
    path.is_file()
}

#[cfg(not(any(unix, windows)))]
fn is_runnable_file(path: &std::path::Path) -> bool {
    path.is_file()
}

// ── Linux clipboard adapter (Blueprint 4.1.0 §22.7) ─────────────────────────
//
// One canonical implementation for the shared Ctrl+C copy / Ctrl+V paste
// semantics. Wayland/X11 providers are probed in order; a missing capability
// is reported precisely instead of being silently repurposed.

/// Copy text to the system clipboard through the first available provider
/// (wl-copy, xclip or xsel).
pub async fn copy_text_to_clipboard(value: &str) -> anyhow::Result<()> {
    use std::process::Stdio;
    use tokio::io::AsyncWriteExt;
    use tokio::process::Command as AsyncCommand;
    for (program, args) in [
        ("wl-copy", vec![]),
        ("xclip", vec!["-selection", "clipboard"]),
        ("xsel", vec!["--clipboard", "--input"]),
    ] {
        if command_exists(program) {
            let mut child = AsyncCommand::new(program)
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .kill_on_drop(true)
                .spawn()?;
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(value.as_bytes()).await?;
            }
            let status = child.wait().await?;
            if status.success() {
                return Ok(());
            }
        }
    }
    anyhow::bail!("No supported clipboard tool found (wl-copy, xclip or xsel).")
}

/// Read text from the system clipboard through the first available provider.
pub async fn read_text_from_clipboard() -> anyhow::Result<String> {
    use tokio::process::Command as AsyncCommand;
    for (program, args) in [
        ("wl-paste", vec!["--no-newline"]),
        ("xclip", vec!["-selection", "clipboard", "-o"]),
        ("xsel", vec!["--clipboard", "--output"]),
    ] {
        if command_exists(program) {
            let output = AsyncCommand::new(program).args(args).output().await?;
            if output.status.success() {
                return Ok(String::from_utf8_lossy(&output.stdout)
                    .trim_end_matches(['\r', '\n'])
                    .to_string());
            }
        }
    }
    anyhow::bail!("No supported clipboard tool found (wl-paste, xclip or xsel).")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_path_like_program_names_are_rejected() {
        assert!(find_executable("").is_none());
        assert!(find_executable("../sh").is_none());
        assert!(!command_exists(""));
    }

    #[test]
    fn terminal_windows_carry_the_product_window_identity() {
        // v0.8.0: every terminal with a documented class/app-id override
        // receives the canonical identity, so the dock groups the TUI window
        // under the app's own icon (StartupWMClass=sakura-netscope).
        let args_of = |terminal: &str| {
            terminal_identity_args(terminal)
                .into_iter()
                .map(|argument| argument.to_string_lossy().to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            args_of("kitty"),
            vec![
                "--class",
                "sakura-netscope",
                "--override",
                "confirm_os_window_close=0"
            ]
        );
        assert_eq!(args_of("alacritty"), vec!["--class", "sakura-netscope"]);
        assert_eq!(args_of("wezterm"), vec!["--class", "sakura-netscope"]);
        assert_eq!(args_of("ghostty"), vec!["--class=sakura-netscope"]);
        assert_eq!(args_of("foot"), vec!["--app-id=sakura-netscope"]);
        assert_eq!(args_of("xfce4-terminal"), vec!["--class=sakura-netscope"]);
        assert_eq!(args_of("mate-terminal"), vec!["--class=sakura-netscope"]);
        assert_eq!(args_of("gnome-terminal"), vec!["--class=sakura-netscope"]);
        assert_eq!(args_of("tilix"), vec!["--class=sakura-netscope"]);
        assert_eq!(args_of("xterm"), vec!["-class", "sakura-netscope"]);
        assert_eq!(args_of("urxvt"), vec!["-name", "sakura-netscope"]);
        // Terminals without a class override keep their own identity — no
        // invented flags that would break their command lines.
        for terminal in ["konsole", "kgx", "ptyxis", "x-terminal-emulator"] {
            assert!(
                args_of(terminal).is_empty(),
                "{terminal} has no class override"
            );
        }
    }

    #[test]
    fn wayland_is_preferred_with_x11_fallback_when_no_override_exists() {
        assert_eq!(
            preferred_gdk_backend_override(None, true),
            Some("wayland,x11")
        );
        assert_eq!(
            preferred_gdk_backend_override(Some(""), true),
            Some("wayland,x11")
        );
    }

    #[test]
    fn explicit_backend_choice_is_never_overridden() {
        assert_eq!(preferred_gdk_backend_override(Some("x11"), true), None);
        assert_eq!(preferred_gdk_backend_override(Some("wayland"), true), None);
        assert_eq!(preferred_gdk_backend_override(None, false), None);
    }

    #[test]
    fn display_session_report_is_nonempty() {
        assert!(!display_session_hint().is_empty());
    }

    #[test]
    fn system_appearance_always_answers_a_concrete_mode() {
        // Whatever the desktop exposes, the "system" mode resolves to either
        // Dark or Light — never to an unknown third state.
        let appearance = system_preferred_appearance();
        assert!(matches!(
            appearance,
            crate::theme::Appearance::Dark | crate::theme::Appearance::Light
        ));
    }
}
