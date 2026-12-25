//! Sakura Starter — the Ratatui/Crossterm terminal frontend (Blueprint §22).
//!
//! Published as a library so the deterministic renderer can be tested with
//! Ratatui's `TestBackend` at representative sizes; `main.rs` is the thin
//! binary entry point.
//!
//! The retired Persian terminal pipeline (`rtl.rs`, `persian_shaper.rs`,
//! `persian_font.rs`) is retained in-tree as historical source — the
//! owner-approved record of the family's only terminal-RTL attempt; it is
//! NOT compiled (see `agent/tui/tui_appearance.md` §8).

pub mod app;
pub mod art;
pub mod bootstrap;
pub mod glyphs;
pub mod keyboard;
pub mod liberrors;
pub mod line;
pub mod screens;
pub mod term;
pub mod theme;

pub use app::{AppState, CoreMsg, RunOptions};
pub use bootstrap::BootstrapOutcome;
pub use liberrors::LibErrorsOutcome;
