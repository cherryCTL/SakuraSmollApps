//! Core build-time asset embedding (Blueprint §4.6/§4.7).
//!
//! The shared workspace owns one `assets/` tree at the repository root; both
//! the core and the GUI build scripts read that single source of truth:
//!
//! * `assets/icon.png|ico|icon` → `OUT_DIR/app-icon.bin` + `embedded_app_icon`
//!   cfg. The core exposes it through `platform::app_icon_bytes()` so the
//!   GUI window icon, the Linux desktop-integration artwork and the AppImage
//!   icon are all the SAME one image (v0.9.12: the appearance-aware
//!   light/dark pair was retired — one icon everywhere).
//! * `assets/custom_fonts/*` → `embedded_custom_fonts` cfg. The shared
//!   settings schema needs to know whether bundled fonts exist (the default
//!   font-family slot), while the actual `@font-face` CSS embedding lives in
//!   the GUI crate where the WebView consumes it.
//!
//! The in-app brand artwork is GUI-only and is embedded by the GUI build
//! script (also from `assets/icon.png` since v0.9.12).

use std::{env, fs, path::Path};

fn main() {
    let manifest_dir =
        env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is always set by cargo");
    // crates/netscope-core → workspace root → assets
    let assets_dir = Path::new(&manifest_dir)
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| Path::new(&manifest_dir).join("../.."))
        .join("assets");

    println!("cargo:rerun-if-changed=../../assets");
    println!("cargo:rerun-if-changed=../../assets/icon.png");
    println!("cargo:rerun-if-changed=../../assets/custom_fonts");

    variant_cfg();

    embed_icon(&assets_dir);
    embed_custom_fonts_cfg(&assets_dir);
}

/// v0.9.78: the frontend-variant cfg. SAKURA_VARIANT (both|gui|tui) is
/// set by build.sh per cargo invocation; an unset or unknown value
/// defaults to BOTH — the historical full build — so a plain
/// `cargo build` / `cargo test` in the tree keeps every feature. The
/// single-frontend values strip the cross-frontend affordances (the
/// About switch button, the shared F1 chord) from the binaries that
/// keep compiling: `sakura_variant_gui`, `sakura_variant_tui`,
/// `sakura_variant_both`.
fn variant_cfg() {
    println!("cargo:rerun-if-env-changed=SAKURA_VARIANT");
    let variant = match env::var("SAKURA_VARIANT").as_deref() {
        Ok("gui") => "gui",
        Ok("tui") => "tui",
        _ => "both",
    };
    println!("cargo:rustc-cfg=sakura_variant_{variant}");
}

fn embed_icon(assets_dir: &Path) {
    for candidate in ["icon.png", "icon.ico", "icon"] {
        let path = assets_dir.join(candidate);
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        if !looks_like_icon(&bytes) {
            eprintln!(
                "sakura-netscope-core: assets/{candidate} exists but is not a PNG/ICO image; using the default icon"
            );
            continue;
        }
        let out_dir = env::var("OUT_DIR").expect("OUT_DIR is always set by cargo");
        let out_path = Path::new(&out_dir).join("app-icon.bin");
        fs::write(&out_path, &bytes).expect("write embedded icon into OUT_DIR");
        println!("cargo:rustc-cfg=embedded_app_icon");
        println!(
            "cargo:rustc-env=SAKURA_APP_ICON_CANDIDATE={}",
            path.display()
        );
        println!(
            "cargo:warning=sakura-netscope-core: app icon embedded from assets/{candidate} ({})",
            human_size(bytes.len())
        );
        return;
    }
    println!(
        "cargo:warning=sakura-netscope-core: no custom app icon found in assets/ (icon.png / icon.ico / icon); the system default icon will be used"
    );
}

/// The core only needs the boolean "are custom fonts bundled with this
/// workspace build"; the GUI build script embeds the actual CSS.
fn embed_custom_fonts_cfg(assets_dir: &Path) {
    let fonts_dir = assets_dir.join("custom_fonts");
    let Ok(entries) = fs::read_dir(&fonts_dir) else {
        println!(
            "cargo:warning=sakura-netscope-core: no custom fonts folder found; the custom font-family slot stays unavailable"
        );
        return;
    };
    let mut bundled = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_string);
        let Some(name) = file_name else {
            continue;
        };
        let lowered = name.to_ascii_lowercase();
        let is_font = matches!(
            lowered.rsplit_once('.').map(|(_, ext)| ext),
            Some("ttf" | "otf" | "woff" | "woff2")
        );
        if is_font {
            bundled += 1;
        }
    }
    if bundled > 0 {
        println!("cargo:rustc-cfg=embedded_custom_fonts");
        println!(
            "cargo:warning=sakura-netscope-core: {bundled} bundled custom font(s) detected in assets/custom_fonts/"
        );
    } else {
        println!(
            "cargo:warning=sakura-netscope-core: no custom fonts found in assets/custom_fonts/; the app will use system fonts only"
        );
    }
}

/// Cheap magic-number sniff so a stray text file named `icon` is not embedded.
fn looks_like_icon(bytes: &[u8]) -> bool {
    is_png(bytes) || is_ico(bytes)
}

fn is_png(bytes: &[u8]) -> bool {
    bytes.len() >= 8 && bytes[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
}

fn is_ico(bytes: &[u8]) -> bool {
    bytes.len() >= 6 && bytes[0] == 0 && bytes[1] == 0 && bytes[2] == 1 && bytes[3] == 0
}

fn human_size(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    }
}
