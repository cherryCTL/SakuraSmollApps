//! TUI build-time configuration.
//!
//! v0.9.83: the Persian terminal pack embedding is RETIRED — the TUI is an
//! English-only interface from this version on (the shared catalogue still
//! carries the Persian strings the GUI renders). Only the frontend-variant
//! cfg remains, the one contract the launcher and the core build script
//! share.

fn main() {
    variant_cfg();
}

/// v0.9.78: the frontend-variant cfg — see netscope-core/build.rs (the
/// one shared contract: SAKURA_VARIANT both|gui|tui, default both).
fn variant_cfg() {
    println!("cargo:rerun-if-env-changed=SAKURA_VARIANT");
    let variant = match std::env::var("SAKURA_VARIANT").as_deref() {
        Ok("gui") => "gui",
        Ok("tui") => "tui",
        _ => "both",
    };
    println!("cargo:rustc-cfg=sakura_variant_{variant}");
}
