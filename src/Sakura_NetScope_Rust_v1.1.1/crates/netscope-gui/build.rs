//! GUI build-time asset embedding (Blueprint §4.6/§4.7).
//!
//! Reads the single workspace `assets/` tree (crates/netscope-gui → root):
//!
//! * `assets/icon.png` → a base64 data URI in
//!   `OUT_DIR/brand-icon-data-uri.txt` + the `embedded_brand_icon` cfg
//!   (v0.9.12: ONE icon everywhere — the appearance-aware light/dark pair
//!   was retired; the in-app brand artwork on the About page is the same
//!   single image as the window/taskbar/AppImage icon).
//! * `assets/default-process-icon.png` → a base64 data URI in
//!   `OUT_DIR/default-process-icon-data-uri.txt` + the
//!   `embedded_default_process_icon` cfg (v0.9.19: the fallback icon for
//!   Traffic Watch processes without a desktop icon of their own).
//! * `assets/custom_fonts/*` → base64 `@font-face` rules (alias family
//!   "Sakura Custom Font") in `OUT_DIR/custom-fonts.css` +
//!   `embedded_custom_fonts` cfg. Injected before `main.css` at startup.
//!
//! The OS application icon is embedded by the core build script (also from
//! `assets/icon.png`) and shared with both frontends through
//! `platform::app_icon_bytes()`.

use std::{env, fs, path::Path};

fn main() {
    let manifest_dir =
        env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is always set by cargo");
    let assets_dir = Path::new(&manifest_dir)
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| Path::new(&manifest_dir).join("../.."))
        .join("assets");

    println!("cargo:rerun-if-changed=../../assets/icon.png");
    println!("cargo:rerun-if-changed=../../assets/default-process-icon.png");
    println!("cargo:rerun-if-changed=../../assets/custom_fonts");

    variant_cfg();

    embed_brand_icon(&assets_dir);
    embed_default_process_icon(&assets_dir);
    embed_custom_fonts(&assets_dir);
}

/// v0.9.78: the frontend-variant cfg — see netscope-core/build.rs (the
/// one shared contract: SAKURA_VARIANT both|gui|tui, default both).
fn variant_cfg() {
    println!("cargo:rerun-if-env-changed=SAKURA_VARIANT");
    let variant = match env::var("SAKURA_VARIANT").as_deref() {
        Ok("gui") => "gui",
        Ok("tui") => "tui",
        _ => "both",
    };
    println!("cargo:rustc-cfg=sakura_variant_{variant}");
}

/// v0.9.12: the ONE in-app brand icon. Optional at build time; a missing or
/// invalid file falls back to the text-only identity at runtime.
fn embed_brand_icon(assets_dir: &Path) {
    let path = assets_dir.join("icon.png");
    let Ok(bytes) = fs::read(&path) else {
        println!(
            "cargo:warning=sakura-netscope-gui: assets/icon.png not found; the About brand artwork will use its text-only fallback"
        );
        return;
    };
    if !is_png(&bytes) {
        eprintln!("sakura-netscope-gui: assets/icon.png is not a valid PNG; skipped");
        return;
    }
    let data_uri = format!("data:image/png;base64,{}", base64_encode(&bytes));
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is always set by cargo");
    fs::write(
        Path::new(&out_dir).join("brand-icon-data-uri.txt"),
        data_uri,
    )
    .unwrap_or_else(|error| panic!("write brand-icon-data-uri.txt into OUT_DIR: {error}"));
    println!("cargo:rustc-cfg=embedded_brand_icon");
    println!(
        "cargo:warning=sakura-netscope-gui: in-app brand icon embedded from assets/icon.png ({})",
        human_size(bytes.len())
    );
}

/// v0.9.19: the default process icon — the neutral window glyph every
/// Traffic Watch row shows when the process has no desktop icon of its
/// own. Optional at build time; an empty string falls back to the category
/// glyph at runtime.
fn embed_default_process_icon(assets_dir: &Path) {
    let path = assets_dir.join("default-process-icon.png");
    let Ok(bytes) = fs::read(&path) else {
        println!(
            "cargo:warning=sakura-netscope-gui: assets/default-process-icon.png not found; process rows without an icon use the category glyph"
        );
        return;
    };
    if !is_png(&bytes) {
        eprintln!("sakura-netscope-gui: assets/default-process-icon.png is not a valid PNG; skipped");
        return;
    }
    let data_uri = format!("data:image/png;base64,{}", base64_encode(&bytes));
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is set by cargo");
    fs::write(
        Path::new(&out_dir).join("default-process-icon-data-uri.txt"),
        data_uri,
    )
    .unwrap_or_else(|error| panic!("write default-process-icon-data-uri.txt into OUT_DIR: {error}"));
    println!("cargo:rustc-cfg=embedded_default_process_icon");
    println!(
        "cargo:warning=sakura-netscope-gui: default process icon embedded from assets/default-process-icon.png ({})",
        human_size(bytes.len())
    );
}

fn embed_custom_fonts(assets_dir: &Path) {
    let fonts_dir = assets_dir.join("custom_fonts");
    let entries = match fs::read_dir(&fonts_dir) {
        Ok(entries) => entries,
        Err(_) => {
            println!(
                "cargo:warning=sakura-netscope-gui: no custom fonts folder found; no fonts will be bundled"
            );
            return;
        }
    };
    let mut fonts: Vec<(String, Vec<u8>)> = Vec::new();
    let mut skipped = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let lowered = name.to_ascii_lowercase();
        let Some((mime, format)) = (match lowered.rsplit_once('.') {
            Some((_, "ttf")) => Some(("font/ttf", "truetype")),
            Some((_, "otf")) => Some(("font/otf", "opentype")),
            Some((_, "woff")) => Some(("font/woff", "woff")),
            Some((_, "woff2")) => Some(("font/woff2", "woff2")),
            _ => None,
        }) else {
            continue;
        };
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        if !looks_like_font(&bytes, &lowered) {
            eprintln!(
                "sakura-netscope-gui: assets/custom_fonts/{name} exists but is not a valid font file; skipped"
            );
            skipped += 1;
            continue;
        }
        fonts.push((format!("{}|{mime}|{format}", name), bytes));
    }
    if fonts.is_empty() {
        println!(
            "cargo:warning=sakura-netscope-gui: no custom fonts found in assets/custom_fonts/ (expected .ttf/.otf/.woff/.woff2); the app will use system fonts only"
        );
        if skipped > 0 {
            println!(
                "cargo:warning=sakura-netscope-gui: {skipped} file(s) in assets/custom_fonts/ were skipped because they are not valid fonts"
            );
        }
        return;
    }

    // One @font-face rule per file, all sharing the alias family
    // "Sakura Custom Font"; weight/style come from the file name so a
    // `Vazirmatn-Bold.ttf` really maps to the bold face.
    let mut css = String::new();
    for (name, bytes) in &fonts {
        let (file_name, mime, _format) = split_descriptor(name);
        let weight = font_weight_from_name(&file_name);
        let style = if file_name.contains("italic") || file_name.contains("oblique") {
            "italic"
        } else {
            "normal"
        };
        css.push_str(&format!(
            "@font-face{{font-family:'Sakura Custom Font';font-style:{style};font-weight:{weight};font-display:block;src:url(data:{mime};base64,{});}}\n",
            base64_encode(bytes)
        ));
    }
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is always set by cargo");
    fs::write(Path::new(&out_dir).join("custom-fonts.css"), css)
        .expect("write embedded custom-font CSS into OUT_DIR");
    println!("cargo:rustc-cfg=embedded_custom_fonts");
    println!(
        "cargo:warning=sakura-netscope-gui: {} custom font(s) bundled from assets/custom_fonts/ as family 'Sakura Custom Font' ({})",
        fonts.len(),
        fonts
            .iter()
            .map(|(name, bytes)| {
                let (file_name, _, _) = split_descriptor(name);
                format!("{} ({})", file_name, human_size(bytes.len()))
            })
            .collect::<Vec<_>>()
            .join(", ")
    );
}

fn split_descriptor(descriptor: &str) -> (&str, &str, &str) {
    match descriptor.split_once('|') {
        Some((name, rest)) => match rest.rsplit_once('|') {
            Some((mime, _format)) => (name, mime, _format),
            None => (name, "font/ttf", "truetype"),
        },
        None => (descriptor, "font/ttf", "truetype"),
    }
}

/// Weight keywords recognised in the file name (case-insensitive).
fn font_weight_from_name(name: &str) -> u32 {
    let lowered = name.to_ascii_lowercase();
    if lowered.contains("black") {
        900
    } else if lowered.contains("extrabold") || lowered.contains("extra-bold") {
        800
    } else if lowered.contains("bold") {
        700
    } else if lowered.contains("semibold")
        || lowered.contains("semi-bold")
        || lowered.contains("demibold")
    {
        600
    } else if lowered.contains("medium") {
        500
    } else if lowered.contains("light") {
        300
    } else if lowered.contains("thin") {
        100
    } else {
        400
    }
}

/// Cheap magic-number sniff so a stray text file is not bundled as a font.
fn looks_like_font(bytes: &[u8], lowered_name: &str) -> bool {
    if lowered_name.ends_with("ttf") || lowered_name.ends_with("otf") {
        // TrueType/OpenType collections or plain sfnt containers.
        bytes.len() >= 4
            && (&bytes[..4] == b"\x00\x01\x00\x00"
                || &bytes[..4] == b"OTTO"
                || &bytes[..4] == b"true"
                || &bytes[..4] == b"ttcf")
    } else if lowered_name.ends_with("woff") {
        bytes.len() >= 4 && &bytes[..4] == b"wOFF"
    } else {
        bytes.len() >= 4 && &bytes[..4] == b"wOF2"
    }
}

fn is_png(bytes: &[u8]) -> bool {
    bytes.len() >= 8 && bytes[..8] == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]
}

fn human_size(bytes: usize) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    }
}

/// Minimal standard base64 encoder (RFC 4648) — avoids a build-dependency.
fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(triple >> 18) as usize & 0x3f] as char);
        out.push(ALPHABET[(triple >> 12) as usize & 0x3f] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[(triple >> 6) as usize & 0x3f] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[triple as usize & 0x3f] as char
        } else {
            '='
        });
    }
    out
}
