use crate::platform::find_executable;
use std::process::Command;

/// Requirement group mirrors the reference installer panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolGroup {
    /// Required for the monitor to start.
    Must,
    /// Recommended for a better experience.
    Better,
    /// Unlocks an optional feature.
    Optional,
}

impl ToolGroup {
    pub fn label(self) -> &'static str {
        match self {
            Self::Must => "MUST BE INSTALLED",
            Self::Better => "BETTER TO INSTALL",
            Self::Optional => "OPTIONAL",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolStatus {
    pub name: &'static str,
    pub installed: bool,
    pub purpose: &'static str,
    pub package: &'static str,
    pub group: ToolGroup,
}

pub fn collect_diagnostics() -> Vec<ToolStatus> {
    [
        // Must: the native HTTPS/DNS engines always work; ping adds ICMP.
        (
            "ping",
            "ICMP connectivity probes",
            "iputils",
            ToolGroup::Must,
        ),
        // Better to install.
        (
            "curl",
            "Interface-bound public IP lookup fallback",
            "curl",
            ToolGroup::Better,
        ),
        ("wget", "HTTPS fallback probes", "wget", ToolGroup::Better),
        (
            "ip",
            "Routes and interface addresses",
            "iproute2",
            ToolGroup::Better,
        ),
        ("timeout", "Probe limits", "coreutils", ToolGroup::Better),
        // Optional enhancements.
        (
            "ss",
            "Traffic Watch socket inventory",
            "iproute2",
            ToolGroup::Optional,
        ),
        (
            "iwgetid",
            "Wi-Fi network name",
            "wireless_tools",
            ToolGroup::Optional,
        ),
        (
            "iw",
            "Wireless interface details",
            "iw",
            ToolGroup::Optional,
        ),
        (
            "nmcli",
            "NetworkManager integration",
            "networkmanager",
            ToolGroup::Optional,
        ),
        (
            "getent",
            "DNS lookup fallback",
            "libc-bin",
            ToolGroup::Optional,
        ),
        (
            "ssh",
            "Outgoing SSH connections",
            "openssh",
            ToolGroup::Optional,
        ),
        (
            "sshd",
            "Local SSH server controls",
            "openssh-server",
            ToolGroup::Optional,
        ),
        (
            "ssh-keygen",
            "SSH key management",
            "openssh",
            ToolGroup::Optional,
        ),
        (
            "ssh-copy-id",
            "Install public keys on remote devices",
            "openssh-clients",
            ToolGroup::Optional,
        ),
        (
            "qrencode",
            "Optional SSH connection QR codes",
            "qrencode",
            ToolGroup::Optional,
        ),
        (
            "gpg",
            "Optional encrypted SSH key backups",
            "gnupg",
            ToolGroup::Optional,
        ),
        (
            "wl-copy",
            "Wayland clipboard",
            "wl-clipboard",
            ToolGroup::Optional,
        ),
        ("xclip", "X11 clipboard", "xclip", ToolGroup::Optional),
        (
            "xsel",
            "X11 clipboard (alternative)",
            "xsel",
            ToolGroup::Optional,
        ),
        (
            "systemctl",
            "SSH service management",
            "systemd",
            ToolGroup::Optional,
        ),
        (
            "sudo",
            "Privileged SSH service actions",
            "sudo",
            ToolGroup::Optional,
        ),
        (
            "flatpak",
            "Flatpak remote discovery",
            "flatpak",
            ToolGroup::Optional,
        ),
        ("pgrep", "Process detection", "procps", ToolGroup::Optional),
        ("pkill", "Cleanup helpers", "procps", ToolGroup::Optional),
    ]
    .into_iter()
    .map(|(name, purpose, package, group)| ToolStatus {
        name,
        installed: find_executable(name).is_some(),
        purpose,
        package,
        group,
    })
    .collect()
}

/// v0.9.4: clipboard tools substitute for one another across display servers
/// — wl-copy serves Wayland sessions, xclip/xsel serve X11. A missing tool
/// from this group needs no attention when any sibling is installed.
const CLIPBOARD_ALTERNATIVES: &[&str] = &["wl-copy", "xclip", "xsel"];

/// v0.9.4: true when `tool` is not installed but a substitute from its
/// alternative group is — the tool is effectively covered (e.g. xclip while
/// wl-copy serves the clipboard on a Wayland session). Only the clipboard
/// group has substitutes today; every other tool is its own requirement.
pub fn alternative_installed(tools: &[ToolStatus], tool: &ToolStatus) -> bool {
    if tool.installed || !CLIPBOARD_ALTERNATIVES.contains(&tool.name) {
        return false;
    }
    tools.iter().any(|other| {
        other.installed
            && other.name != tool.name
            && CLIPBOARD_ALTERNATIVES.contains(&other.name)
    })
}

/// The native HTTPS and DNS engines make the monitor usable without external
/// tools; this gate mirrors the reference requirement check.
pub fn requirements_probe_ok() -> bool {
    true
}

pub fn version_of(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().next().unwrap_or("").trim();
    (!line.is_empty()).then(|| line.to_string())
}
