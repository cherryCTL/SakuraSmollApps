//! v0.9.78: the launcher's build script — the frontend-variant cfg only.
//!
//! The launcher owns `--gui/--tui` dispatch; in a single-frontend build
//! it must KNOW the AppImage carries only one frontend, so the saved
//! `default_interface` can never point at a binary that did not ship.
//! The cfg contract is the one netscope-core/build.rs documents:
//! SAKURA_VARIANT (both|gui|tui, default both) exported by build.sh per
//! cargo invocation.

use std::env;

fn main() {
    variant_cfg();
}

/// See netscope-core/build.rs — the one shared variant contract.
fn variant_cfg() {
    println!("cargo:rerun-if-env-changed=SAKURA_VARIANT");
    let variant = match env::var("SAKURA_VARIANT").as_deref() {
        Ok("gui") => "gui",
        Ok("tui") => "tui",
        _ => "both",
    };
    println!("cargo:rustc-cfg=sakura_variant_{variant}");
}
