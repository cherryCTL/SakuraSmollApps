//! The shared services — one module per renderer-neutral capability of the
//! family's shared application shell.
//!
//! A product built on the Starter adds ITS services here as sibling
//! modules; the shared services below are finished infrastructure and are
//! never rebuilt (see `agent/AGENTS.md` §1).

pub mod cleaner;
pub mod handoff;
pub mod libprobe;
pub mod release_check;
pub mod release_notes;
pub mod requirements;
pub mod sound;
pub mod updater;

pub use cleaner::{CleanupItem, discover_cleanup_items, remove_cleanup_items};
pub use handoff::{SwitchDecision, decide_switch, restart_in_frontend};
pub use release_check::{
    RemoteRelease, ReleaseCheckOutcome, check_latest_release, download_release_asset,
};
pub use requirements::{
    Requirement, RequirementClass, RequirementScope, RequirementStatus, collect_requirements,
    complete_setup, first_run_needed, frontend_available, frontend_gate, load_setup_record,
};
pub use sound::{SoundEvent, ALL_EVENTS};
pub use updater::{
    CURRENT_VERSION, UpdatePlan, UpdateReport, find_update_plan, is_installed, perform_update,
    perform_update_from, remote_update_plan,
};
