//! Sakura NetScope — the Ratatui/Crossterm terminal frontend (Blueprint §22).
//!
//! Published as a library so the deterministic renderer can be tested with
//! Ratatui's `TestBackend` at representative sizes; `main.rs` is the thin
//! binary entry point.

pub mod app;
pub mod art;
pub mod bootstrap;
pub mod dashboard;
pub mod keyboard;
pub mod liberrors;
pub mod glyphs;
pub mod line;
pub mod metrics;
pub mod screens;
pub mod term;
pub mod theme;

pub use app::{AppState, CoreMsg, RunOptions};
pub use bootstrap::BootstrapOutcome;
pub use liberrors::LibErrorsOutcome;
