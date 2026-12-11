pub mod cleaner;
pub mod configs;
pub mod diagnostics;
pub mod environment;
pub mod handoff;
pub mod libprobe;
pub mod mihomo;
pub mod npv_profile;
pub mod npvt;
pub mod npvt_cipher;
mod npvt_tables;
pub mod npvs_unlock;
pub mod procmeta;
pub mod release_check;
pub mod release_notes;
pub mod requirements;
pub mod scanner;
pub mod sound;
pub mod speedtest;
pub mod ssh;
pub mod system_mirrors;
pub mod traffic;
pub mod updater;
pub mod usage;

pub use cleaner::{CleanupItem, discover_cleanup_items, remove_cleanup_items};
pub use environment::{EnvironmentSnapshot, collect_environment};
pub use handoff::{SwitchDecision, decide_switch, restart_in_frontend};
pub use requirements::{
    Requirement, RequirementClass, RequirementScope, RequirementStatus, collect_requirements,
    complete_setup, first_run_needed, frontend_available, frontend_gate, load_setup_record,
};
pub use release_check::{RemoteRelease, ReleaseCheckOutcome, check_latest_release, download_release_asset};
pub use scanner::scan_providers;
pub use sound::{APP_NAME, NOTIFY_PROGRAM, PLAYER_PROGRAM, SoundEvent, announce_done, force_play, notifier_available, notify, player_available, play};
pub use speedtest::{SpeedTestResult, run_speed_test};
pub use traffic::collect_traffic;
pub use updater::{
    CURRENT_VERSION, UpdatePlan, UpdateReport, find_update_plan, is_installed, perform_update,
    perform_update_from, remote_update_plan,
};
pub use usage::{UsageLedger, sample_process_usage, usage_ledger_file};
