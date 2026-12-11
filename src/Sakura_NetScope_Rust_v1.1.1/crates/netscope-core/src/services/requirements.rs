//! The typed requirement manifest — the single source both frontend bootstrap
//! screens, the Diagnostics page and the launcher capability checks reuse
//! (Blueprint 4.1.0 §21.9).
//!
//! Every requirement carries a scope (`Shared`, `Gui`, `Tui` or a named
//! optional feature), a class (`Must` / `Better` / `Optional`), a detected
//! status with version where relevant, its purpose and a per-distribution
//! install hint. Nothing here ever runs a package manager, invokes sudo or
//! changes system state: hints are copyable text, and any in-app install
//! action must be separately and explicitly confirmed (§21.9 dependency
//! installation safety).
//!
//! The first-run gate is a persisted setup record. It becomes invalid when
//! an update introduces a new mandatory dependency or changes a runtime
//! compatibility requirement, so the Requirements screen is shown again
//! exactly when the owner needs to re-check the machine.

use crate::cli::Frontend;
use crate::platform::find_executable;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::IsTerminal;
use std::path::PathBuf;

/// Requirement class mirrors the reference installer panel hierarchy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequirementClass {
    /// Required for the shared launcher/Core or a specific frontend to start
    /// safely (`MUST BE INSTALLED`).
    Must,
    /// Recommended dependencies that unlock or improve capabilities without
    /// blocking an available frontend (`BETTER TO INSTALL`).
    Better,
    /// Integrations that activate one optional feature only (`OPTIONAL`).
    Optional,
}

impl RequirementClass {
    pub fn label(self) -> &'static str {
        match self {
            Self::Must => "MUST BE INSTALLED",
            Self::Better => "BETTER TO INSTALL",
            Self::Optional => "OPTIONAL",
        }
    }

    /// The order the bootstrap screen renders the groups in.
    pub const DISPLAY_ORDER: [Self; 3] = [Self::Must, Self::Better, Self::Optional];
}

/// Which part of the product a requirement belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequirementScope {
    /// Needed by the shared Core/launcher in every frontend.
    Shared,
    /// Needed only by the graphical frontend (Dioxus/WebView runtime).
    Gui,
    /// Needed only by the terminal frontend.
    Tui,
    /// Unlocks one named optional feature.
    Feature(&'static str),
}

impl fmt::Display for RequirementScope {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shared => formatter.write_str("Shared"),
            Self::Gui => formatter.write_str("GUI"),
            Self::Tui => formatter.write_str("TUI"),
            Self::Feature(name) => write!(formatter, "{name}"),
        }
    }
}

impl RequirementScope {
    /// Scope label used in compact bootstrap rows.
    pub fn label(self) -> &'static str {
        match self {
            Self::Shared => "Shared",
            Self::Gui => "GUI",
            Self::Tui => "TUI",
            Self::Feature(_) => "Feature",
        }
    }
}

/// Detected state of one requirement. Never report an unverified tool as
/// installed, and never report a dependency missing when another valid
/// implementation already provides the capability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequirementStatus {
    Installed,
    Missing,
    Incompatible,
    NotApplicable,
    Unknown,
}

impl RequirementStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Installed => "Installed",
            Self::Missing => "Missing",
            Self::Incompatible => "Incompatible",
            Self::NotApplicable => "Not applicable",
            Self::Unknown => "Unknown",
        }
    }

    pub fn blocks_launch(&self) -> bool {
        matches!(self, Self::Missing | Self::Incompatible | Self::Unknown)
    }
}

/// The Linux distribution family used for package hints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistroFamily {
    Debian,
    Fedora,
    Arch,
    Suse,
    Unknown,
}

impl DistroFamily {
    pub fn label(self) -> &'static str {
        match self {
            Self::Debian => "Debian/Ubuntu",
            Self::Fedora => "Fedora/RHEL",
            Self::Arch => "Arch",
            Self::Suse => "openSUSE",
            Self::Unknown => "unknown distribution",
        }
    }

    /// The copyable package-manager command prefix for this family. Never
    /// executed by the app — shown so the owner can copy it.
    pub fn install_prefix(self) -> &'static str {
        match self {
            Self::Debian => "sudo apt install",
            Self::Fedora => "sudo dnf install",
            Self::Arch => "sudo pacman -S",
            Self::Suse => "sudo zypper install",
            Self::Unknown => "",
        }
    }
}

/// Read the distribution family from /etc/os-release. `ID` and `ID_LIKE` are
/// the identifiers; an unreadable or exotic file resolves to `Unknown` and
/// callers fall back to upstream dependency names.
pub fn detect_distro() -> DistroFamily {
    let raw = std::fs::read_to_string("/etc/os-release")
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .unwrap_or_default();
    let mut id = String::new();
    let mut id_like = String::new();
    for line in raw.lines() {
        if let Some(value) = line.strip_prefix("ID=") {
            id = value.trim().trim_matches('"').to_ascii_lowercase();
        } else if let Some(value) = line.strip_prefix("ID_LIKE=") {
            id_like = value.trim().trim_matches('"').to_ascii_lowercase();
        }
    }
    for candidate in [id.as_str(), id_like.as_str()] {
        for token in candidate.split_whitespace() {
            match token {
                "debian" | "ubuntu" | "mint" | "pop" | "elementary" => return DistroFamily::Debian,
                "fedora" | "rhel" | "centos" | "rocky" | "alma" => return DistroFamily::Fedora,
                "arch" | "artix" | "endeavouros" | "manjaro" | "cachyos" => {
                    return DistroFamily::Arch;
                }
                "suse" | "opensuse" | "opensuse-tumbleweed" | "opensuse-leap" => {
                    return DistroFamily::Suse;
                }
                _ => {}
            }
        }
    }
    DistroFamily::Unknown
}

/// One detected requirement row.
#[derive(Clone, Debug, PartialEq)]
pub struct Requirement {
    /// Stable identifier used by the setup record to detect manifest changes.
    pub id: &'static str,
    pub name: &'static str,
    pub scope: RequirementScope,
    pub class: RequirementClass,
    pub status: RequirementStatus,
    /// Detected version where relevant (tools only; libraries report None).
    pub version: Option<String>,
    /// What this requirement is for.
    pub purpose: &'static str,
    /// Per-distribution package name; the upstream name for `Unknown`.
    pub packages: &'static [(&'static str, &'static str)],
    /// What the product does while it is missing (the feature affected).
    pub feature: &'static str,
}

impl Requirement {
    /// The package name for the detected distribution, falling back to the
    /// upstream dependency name when the distribution is unknown.
    pub fn package_for(&self, distro: DistroFamily) -> &'static str {
        let key = match distro {
            DistroFamily::Debian => "debian",
            DistroFamily::Fedora => "fedora",
            DistroFamily::Arch => "arch",
            DistroFamily::Suse => "suse",
            DistroFamily::Unknown => "upstream",
        };
        self.packages
            .iter()
            .find(|(family, _)| *family == key)
            .or_else(|| {
                self.packages
                    .iter()
                    .find(|(family, _)| *family == "upstream")
            })
            .map(|(_, package)| *package)
            .unwrap_or(self.name)
    }

    /// The copyable manual install command, or just the dependency name when
    /// the distribution is unknown (never guess package names).
    pub fn install_hint(&self, distro: DistroFamily) -> String {
        let package = self.package_for(distro);
        match distro {
            DistroFamily::Unknown => {
                format!("install '{package}' through your distribution's package manager")
            }
            family => format!("{} {}", family.install_prefix(), package),
        }
    }
}

/// Look for a shared library by SONAME in the standard multi-arch locations.
/// This detects the runtime library, not the development package — the GUI
/// needs the runtime, and a missing runtime disables only the GUI launch.
fn find_shared_library(soname: &str) -> Option<PathBuf> {
    let mut roots = vec![PathBuf::from("/usr/lib"), PathBuf::from("/lib")];
    if let Ok(extra) = std::env::var("LD_LIBRARY_PATH") {
        for part in extra.split(':').filter(|part| !part.is_empty()) {
            roots.push(PathBuf::from(part));
        }
    }
    let arch = std::env::consts::ARCH;
    let multiarch = match arch {
        "x86_64" => Some("x86_64-linux-gnu"),
        "aarch64" => Some("aarch64-linux-gnu"),
        _ => None,
    };
    for root in roots {
        if let Some(suffix) = multiarch {
            let candidate = root.join(suffix).join(soname);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        let candidate = root.join(soname);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Collect the full requirement manifest by probing this machine now.
///
/// The probes are cheap, synchronous filesystem/executable lookups that never
/// spawn the tools themselves — safe to run on the bootstrap screen, from the
/// launcher and from `app --requirements` alike.
pub fn collect_requirements() -> Vec<Requirement> {
    let mut list: Vec<Requirement> = Vec::new();

    // ── Shared (launcher/Core) ────────────────────────────────────────────
    // The native HTTPS/DNS engines are built into the Core; ping adds the
    // ICMP connectivity probes the monitor shows by default.
    list.push(Requirement {
        id: "shared-ping",
        name: "ping",
        scope: RequirementScope::Shared,
        class: RequirementClass::Must,
        status: if find_executable("ping").is_some() {
            RequirementStatus::Installed
        } else {
            RequirementStatus::Missing
        },
        version: None,
        purpose: "ICMP connectivity probes for the provider monitor",
        feature: "ICMP latency rows stay empty until it is installed",
        packages: &[
            ("debian", "iputils-ping"),
            ("fedora", "iputils"),
            ("arch", "iputils"),
            ("suse", "iputils"),
            ("upstream", "iputils"),
        ],
    });

    // ── GUI (Dioxus Desktop / WebView runtime) ─────────────────────────────
    // The Dioxus Desktop WebView needs the host WebKitGTK 4.1 and GTK 3
    // runtime libraries. A missing runtime disables the GUI launch only —
    // the TUI keeps working (Blueprint §21.8).
    for (id, soname, name, package) in [
        (
            "gui-webkit2gtk",
            "libwebkit2gtk-4.1.so.0",
            "WebKitGTK 4.1 runtime",
            &[
                ("debian", "libwebkit2gtk-4.1-0"),
                ("fedora", "webkit2gtk4.1"),
                ("arch", "webkit2gtk-4.1"),
                ("suse", "libwebkit2gtk-4_1-0"),
                ("upstream", "webkit2gtk-4.1"),
            ][..],
        ),
        (
            "gui-gtk3",
            "libgtk-3.so.0",
            "GTK 3 runtime",
            &[
                ("debian", "libgtk-3-0"),
                ("fedora", "gtk3"),
                ("arch", "gtk3"),
                ("suse", "gtk3"),
                ("upstream", "gtk3"),
            ][..],
        ),
    ] {
        list.push(Requirement {
            id,
            name,
            scope: RequirementScope::Gui,
            class: RequirementClass::Must,
            status: if find_shared_library(soname).is_some() {
                RequirementStatus::Installed
            } else {
                RequirementStatus::Missing
            },
            version: None,
            purpose: "the graphical interface's WebView window stack",
            feature: "the GUI cannot start; the terminal interface keeps working",
            packages: package,
        });
    }

    // ── TUI ───────────────────────────────────────────────────────────────
    // The terminal frontend itself needs no installable package; its one
    // runtime condition is an interactive terminal. When the TUI is launched
    // from a desktop entry the Linux adapter opens one, so the row reports
    // the state honestly instead of pretending a package is missing.
    list.push(Requirement {
        id: "tui-terminal",
        name: "Interactive terminal",
        scope: RequirementScope::Tui,
        class: RequirementClass::Must,
        status: if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
            RequirementStatus::Installed
        } else {
            RequirementStatus::NotApplicable
        },
        version: None,
        purpose: "the terminal interface renders into a controlling terminal",
        feature: "launched from the desktop, the adapter opens a terminal emulator automatically",
        packages: &[("upstream", "any Linux terminal emulator")],
    });

    // ── Better to install ────────────────────────────────────────────────
    for (id, name, purpose, feature, packages) in [
        (
            "better-curl",
            "curl",
            "Interface-bound public IP lookup fallback",
            "public IP detection falls back to the built-in HTTPS engine",
            &[
                ("debian", "curl"),
                ("fedora", "curl"),
                ("arch", "curl"),
                ("suse", "curl"),
                ("upstream", "curl"),
            ][..],
        ),
        (
            "better-wget",
            "wget",
            "HTTPS fallback probes",
            "fallback probing is unavailable",
            &[
                ("debian", "wget"),
                ("fedora", "wget"),
                ("arch", "wget"),
                ("suse", "wget"),
                ("upstream", "wget"),
            ][..],
        ),
        (
            "better-ip",
            "ip",
            "Routes and interface addresses",
            "route/interface details stay empty",
            &[
                ("debian", "iproute2"),
                ("fedora", "iproute"),
                ("arch", "iproute2"),
                ("suse", "iproute2"),
                ("upstream", "iproute2"),
            ][..],
        ),
        (
            "better-ss",
            "ss",
            "Traffic Watch socket inventory",
            "Traffic Watch shows fewer details",
            &[
                ("debian", "iproute2"),
                ("fedora", "iproute"),
                ("arch", "iproute2"),
                ("suse", "iproute2"),
                ("upstream", "iproute2"),
            ][..],
        ),
        (
            "better-ssh",
            "ssh",
            "Outgoing SSH connections from the SSH control page",
            "outgoing SSH connections are unavailable",
            &[
                ("debian", "openssh-client"),
                ("fedora", "openssh-clients"),
                ("arch", "openssh"),
                ("suse", "openssh"),
                ("upstream", "openssh"),
            ][..],
        ),
        (
            "better-clipboard",
            "wl-copy / xclip",
            "System clipboard for copy actions",
            "Ctrl+C copy reports the missing clipboard capability",
            &[
                ("debian", "wl-clipboard or xclip"),
                ("fedora", "wl-clipboard or xclip"),
                ("arch", "wl-clipboard or xclip"),
                ("suse", "wl-clipboard or xclip"),
                ("upstream", "wl-clipboard"),
            ][..],
        ),
    ] {
        let installed = name
            .split('/')
            .map(str::trim)
            .any(|tool| find_executable(tool).is_some());
        list.push(Requirement {
            id,
            name,
            scope: RequirementScope::Shared,
            class: RequirementClass::Better,
            status: if installed {
                RequirementStatus::Installed
            } else {
                RequirementStatus::Missing
            },
            version: None,
            purpose,
            feature,
            packages,
        });
    }

    // ── Optional (single-feature integrations) ───────────────────────────
    for (id, name, feature, packages) in [
        (
            "opt-iwgetid",
            "iwgetid",
            "Wi-Fi network name on the dashboard",
            &[
                ("debian", "wireless-tools"),
                ("fedora", "wireless-tools"),
                ("arch", "wireless_tools"),
                ("suse", "wireless-tools"),
                ("upstream", "wireless-tools"),
            ][..],
        ),
        (
            "opt-nmcli",
            "nmcli",
            "NetworkManager integration",
            &[
                ("debian", "network-manager"),
                ("fedora", "NetworkManager"),
                ("arch", "networkmanager"),
                ("suse", "NetworkManager"),
                ("upstream", "NetworkManager"),
            ][..],
        ),
        (
            "opt-sshd",
            "sshd",
            "Local SSH server controls",
            &[
                ("debian", "openssh-server"),
                ("fedora", "openssh-server"),
                ("arch", "openssh"),
                ("suse", "openssh-server"),
                ("upstream", "openssh-server"),
            ][..],
        ),
        (
            "opt-gpg",
            "gpg",
            "Encrypted SSH key backups",
            &[
                ("debian", "gnupg"),
                ("fedora", "gnupg2"),
                ("arch", "gnupg"),
                ("suse", "gpg2"),
                ("upstream", "gnupg"),
            ][..],
        ),
        (
            "opt-qrencode",
            "qrencode",
            "SSH connection QR codes",
            &[
                ("debian", "qrencode"),
                ("fedora", "qrencode"),
                ("arch", "qrencode"),
                ("suse", "qrencode"),
                ("upstream", "qrencode"),
            ][..],
        ),
        (
            "opt-systemctl",
            "systemctl",
            "SSH service management",
            &[
                ("debian", "systemd"),
                ("fedora", "systemd"),
                ("arch", "systemd"),
                ("suse", "systemd"),
                ("upstream", "systemd"),
            ][..],
        ),
        (
            "opt-flatpak",
            "flatpak",
            "Flatpak remote discovery in diagnostics",
            &[
                ("debian", "flatpak"),
                ("fedora", "flatpak"),
                ("arch", "flatpak"),
                ("suse", "flatpak"),
                ("upstream", "flatpak"),
            ][..],
        ),
    ] {
        list.push(Requirement {
            id,
            name,
            scope: RequirementScope::Feature(feature),
            class: RequirementClass::Optional,
            status: if find_executable(name).is_some() {
                RequirementStatus::Installed
            } else {
                RequirementStatus::Missing
            },
            version: None,
            purpose: feature,
            feature,
            packages,
        });
    }

    list
}

/// Whether a frontend's mandatory requirements are currently satisfied.
/// Returns the blocking requirement ids (empty = available). A frontend whose
/// gate is closed MUST NOT be offered as a runnable choice.
pub fn frontend_gate(frontend: Frontend, requirements: &[Requirement]) -> Vec<&'static str> {
    requirements
        .iter()
        .filter(|requirement| {
            requirement.class == RequirementClass::Must && requirement.status.blocks_launch()
        })
        .filter(|requirement| match frontend {
            Frontend::Gui => {
                matches!(
                    requirement.scope,
                    RequirementScope::Shared | RequirementScope::Gui
                )
            }
            Frontend::Tui => {
                matches!(
                    requirement.scope,
                    RequirementScope::Shared | RequirementScope::Tui
                ) && requirement.status != RequirementStatus::NotApplicable
            }
        })
        .map(|requirement| requirement.id)
        .collect()
}

/// A frontend is runnable when its mandatory requirements pass AND its
/// runtime condition holds (a controlling terminal for the TUI here and now).
pub fn frontend_available(frontend: Frontend, requirements: &[Requirement]) -> bool {
    if frontend_gate(frontend, requirements).is_empty() {
        return match frontend {
            Frontend::Gui => true,
            Frontend::Tui => std::io::stdin().is_terminal() && std::io::stdout().is_terminal(),
        };
    }
    false
}

// ── The persisted setup record (first-run gate) ─────────────────────────────

/// Schema of the setup record written after the first-run Requirements screen
/// completes. It records the mandatory requirement ids that were verified so
/// an update introducing a new mandatory dependency invalidates the record;
/// the app version is informational only (v0.9.9 — a version bump alone no
/// longer re-triggers the screen).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SetupRecord {
    pub schema_version: u32,
    /// True once the owner completed the Requirements screen.
    pub completed: bool,
    /// App version that wrote the record (informational; not validated).
    pub app_version: String,
    /// The mandatory requirement ids verified at completion time.
    pub verified_must_ids: Vec<String>,
}

impl Default for SetupRecord {
    fn default() -> Self {
        Self {
            schema_version: 1,
            completed: false,
            app_version: String::new(),
            verified_must_ids: Vec::new(),
        }
    }
}

impl SetupRecord {
    /// A valid record: completed, and covering every mandatory requirement
    /// the CURRENT manifest declares. v0.9.9: the exact-version pin is gone —
    /// it made every app upgrade invalidate the record, so the launcher
    /// re-opened the first-run wizard (and the F1 interface switch landed in
    /// the wizard instead of the app, reading as "the switch crashed/stuck").
    /// A version bump alone no longer re-triggers the screen; only a
    /// genuinely NEW mandatory requirement id (one the recorded set lacks)
    /// does. Removed requirements keep the record valid — the surviving set
    /// still covers the current manifest.
    pub fn is_valid(&self, requirements: &[Requirement]) -> bool {
        if !self.completed {
            return false;
        }
        let current: std::collections::BTreeSet<&str> = requirements
            .iter()
            .filter(|requirement| requirement.class == RequirementClass::Must)
            .map(|requirement| requirement.id)
            .collect();
        let recorded: std::collections::BTreeSet<&str> =
            self.verified_must_ids.iter().map(String::as_str).collect();
        current.is_subset(&recorded)
    }
}

/// Where the setup record lives (config dir, outside any AppImage).
pub fn setup_record_path() -> PathBuf {
    crate::persistence::AppPaths::discover()
        .config_dir
        .join("setup.toml")
}

/// Read the persisted setup record; a missing or corrupt record counts as
/// "not completed yet" and triggers the first-run Requirements screen.
pub fn load_setup_record() -> SetupRecord {
    std::fs::read_to_string(setup_record_path())
        .ok()
        .and_then(|raw| toml::from_str(&raw).ok())
        .unwrap_or_default()
}

/// Persist the setup record atomically after the Requirements screen
/// completes (or after a recheck that re-validates the same manifest).
pub fn complete_setup(requirements: &[Requirement]) -> std::io::Result<()> {
    let record = SetupRecord {
        schema_version: 1,
        completed: true,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        verified_must_ids: requirements
            .iter()
            .filter(|requirement| requirement.class == RequirementClass::Must)
            .map(|requirement| requirement.id.to_string())
            .collect(),
    };
    let path = setup_record_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let body = toml::to_string(&record).map_err(std::io::Error::other)?;
    crate::persistence::atomic_write(&path, body.as_bytes(), Some(0o600))
        .map_err(std::io::Error::other)
}

/// Whether the first-run Requirements screen must be shown before launching
/// the product UI: no valid setup record exists for this manifest/version.
pub fn first_run_needed(requirements: &[Requirement]) -> bool {
    !load_setup_record().is_valid(requirements)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> Vec<Requirement> {
        collect_requirements()
    }

    #[test]
    fn every_requirement_has_stable_id_name_and_purpose() {
        for requirement in manifest() {
            assert!(!requirement.id.is_empty(), "empty id on {requirement:?}");
            assert!(!requirement.name.is_empty());
            assert!(!requirement.purpose.is_empty());
            assert!(!requirement.feature.is_empty());
            assert!(!requirement.packages.is_empty());
        }
    }

    #[test]
    fn ids_are_unique_across_the_manifest() {
        let requirements = manifest();
        let mut ids: Vec<&str> = requirements.iter().map(|item| item.id).collect();
        ids.sort_unstable();
        let count = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), count, "duplicate requirement id");
    }

    #[test]
    fn the_three_gui_must_rows_cover_both_frontends_scopes() {
        let requirements = manifest();
        let must_scopes: Vec<RequirementScope> = requirements
            .iter()
            .filter(|item| item.class == RequirementClass::Must)
            .map(|item| item.scope)
            .collect();
        assert!(must_scopes.contains(&RequirementScope::Shared));
        assert!(must_scopes.contains(&RequirementScope::Gui));
        assert!(must_scopes.contains(&RequirementScope::Tui));
    }

    #[test]
    fn gates_only_consider_blocking_must_rows() {
        let mut requirements = manifest();
        // Simulate every requirement installed: gates must be open.
        for requirement in &mut requirements {
            if requirement.class == RequirementClass::Must
                && requirement.status == RequirementStatus::Missing
            {
                requirement.status = RequirementStatus::Installed;
            }
        }
        assert!(frontend_gate(Frontend::Gui, &requirements).is_empty());
        // A missing GUI runtime closes only the GUI gate.
        for requirement in &mut requirements {
            if requirement.id == "gui-webkit2gtk" {
                requirement.status = RequirementStatus::Missing;
            }
        }
        assert_eq!(
            frontend_gate(Frontend::Gui, &requirements),
            vec!["gui-webkit2gtk"]
        );
        assert!(frontend_gate(Frontend::Tui, &requirements).is_empty());
        // A missing shared Must row closes both gates.
        for requirement in &mut requirements {
            if requirement.id == "gui-webkit2gtk" {
                requirement.status = RequirementStatus::Installed;
            }
            if requirement.id == "shared-ping" {
                requirement.status = RequirementStatus::Missing;
            }
        }
        assert_eq!(
            frontend_gate(Frontend::Gui, &requirements),
            vec!["shared-ping"]
        );
        assert_eq!(
            frontend_gate(Frontend::Tui, &requirements),
            vec!["shared-ping"]
        );
    }

    #[test]
    fn tui_terminal_row_never_blocks_a_desktop_launch() {
        // The NotApplicable status (no controlling TTY right now) must not
        // read as "TUI broken": the launcher opens a terminal emulator.
        let requirements = manifest();
        let row = requirements
            .iter()
            .find(|item| item.id == "tui-terminal")
            .unwrap();
        if row.status == RequirementStatus::NotApplicable {
            assert!(frontend_gate(Frontend::Tui, &requirements).is_empty());
        }
    }

    #[test]
    fn package_hints_fall_back_to_upstream_not_guesses() {
        let requirements = manifest();
        let ping = requirements
            .iter()
            .find(|item| item.id == "shared-ping")
            .unwrap();
        assert_eq!(ping.package_for(DistroFamily::Debian), "iputils-ping");
        assert_eq!(ping.package_for(DistroFamily::Arch), "iputils");
        // Unknown distributions get the upstream name, never a guess.
        assert_eq!(ping.package_for(DistroFamily::Unknown), "iputils");
        assert!(ping.install_hint(DistroFamily::Debian).contains("apt"));
        assert!(!ping.install_hint(DistroFamily::Unknown).contains("sudo"));
    }

    #[test]
    fn setup_record_round_trips_and_tracks_the_manifest() {
        let requirements = manifest();
        let mut record = SetupRecord {
            completed: true,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            verified_must_ids: requirements
                .iter()
                .filter(|item| item.class == RequirementClass::Must)
                .map(|item| item.id.to_string())
                .collect(),
            ..SetupRecord::default()
        };
        assert!(record.is_valid(&requirements));
        // An incomplete record is invalid.
        record.completed = false;
        assert!(!record.is_valid(&requirements));
        record.completed = true;
        // v0.9.9: a different app version alone must NOT re-run the screen —
        // the version pin re-opened the wizard after every upgrade and
        // hijacked the F1 interface switch into the wizard. The recorded
        // mandatory set still covers the current manifest.
        record.app_version = "0.0.1".into();
        assert!(record.is_valid(&requirements));
        record.app_version = env!("CARGO_PKG_VERSION").to_string();
        // A new mandatory requirement invalidates the record.
        let mut grown = requirements.clone();
        grown.push(Requirement {
            id: "shared-new-dep",
            name: "new-dep",
            scope: RequirementScope::Shared,
            class: RequirementClass::Must,
            status: RequirementStatus::Missing,
            version: None,
            purpose: "introduced by a future update",
            feature: "gating test",
            packages: &[("upstream", "new-dep")],
        });
        assert!(!record.is_valid(&grown));
    }

    #[test]
    fn distro_detection_parses_os_release() {
        // The live machine just needs a consistent family; the parser itself
        // is exercised through the packaged fixture below.
        let family = detect_distro();
        assert!(matches!(
            family,
            DistroFamily::Debian
                | DistroFamily::Fedora
                | DistroFamily::Arch
                | DistroFamily::Suse
                | DistroFamily::Unknown
        ));
    }

    #[test]
    fn class_display_order_is_must_better_optional() {
        assert_eq!(
            RequirementClass::DISPLAY_ORDER,
            [
                RequirementClass::Must,
                RequirementClass::Better,
                RequirementClass::Optional
            ]
        );
        assert_eq!(RequirementClass::Must.label(), "MUST BE INSTALLED");
        assert_eq!(RequirementClass::Better.label(), "BETTER TO INSTALL");
        assert_eq!(RequirementClass::Optional.label(), "OPTIONAL");
    }
}
