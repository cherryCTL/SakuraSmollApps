//! OS application icon bytes (window/taskbar/launcher icon).
//!
//! The window icon is resolved in this order:
//!
//! 1. An icon embedded at **build time** from the workspace `assets/` folder:
//!    the build script copies `assets/icon.png`, `assets/icon.ico` or
//!    `assets/icon` (magic-number checked) into the binary.
//! 2. An `assets/icon.*` file placed next to the executable (or in the working
//!    directory) at runtime — handy for portable installs where the icon is
//!    added after the build.
//! 3. Nothing — the platform's default/system icon is kept.
//!
//! v0.9.12: ONE icon everywhere. The v0.9.3–0.9.11 appearance-aware pair
//! (`assets/icons/light.png` / `dark.png`) was retired — the single
//! `assets/icon.png` is the GUI window icon, the in-app About brand artwork,
//! the desktop-entry / desktop-shortcut artwork the Linux install flow
//! writes, and the AppImage's own icon. It never flips with the light/dark
//! mode, so the window, taskbar and launcher always carry the same picture.
//!
//! The GUI frontend decodes these bytes into its toolkit window icon; the
//! Linux desktop-integration installer (either frontend) writes the same
//! bytes so the taskbar icon matches the window icon exactly.

/// Raw icon bytes from the resolution chain above — embedded at build time,
/// or a portable `assets/icon.*` next to the executable.
pub fn app_icon_bytes() -> Option<Vec<u8>> {
    #[cfg(embedded_app_icon)]
    {
        const EMBEDDED_ICON: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/app-icon.bin"));
        return Some(EMBEDDED_ICON.to_vec());
    }
    #[cfg(not(embedded_app_icon))]
    {
        for base in runtime_icon_bases() {
            for candidate in ["icon.png", "icon.ico", "icon"] {
                let path = base.join("assets").join(candidate);
                if let Ok(bytes) = std::fs::read(&path) {
                    if looks_like_icon(&bytes) {
                        return Some(bytes);
                    }
                }
            }
        }
        None
    }
}

/// Cheap magic-number sniff so a stray text file named `icon` is never
/// treated as an image on the runtime-file path — the build script already
/// validated the embedded bytes.
#[cfg(not(embedded_app_icon))]
fn looks_like_icon(bytes: &[u8]) -> bool {
    bytes.len() >= 8
        && (bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])
            || bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]))
}

/// Directories probed for a portable `assets/icon.*` at runtime.
#[cfg(not(embedded_app_icon))]
fn runtime_icon_bases() -> Vec<std::path::PathBuf> {
    let mut bases = Vec::new();
    // v0.9.67: product_exe — under the bundled runtime loader
    // /proc/self/exe names the LOADER, not this binary.
    let exe = crate::platform::rtld::product_exe();
    if let Some(directory) = exe.parent() {
        bases.push(directory.to_path_buf());
    }
    if let Ok(cwd) = std::env::current_dir() {
        bases.push(cwd.to_path_buf());
    }
    bases
}
