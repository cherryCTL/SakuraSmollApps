//! The shared domain model. The Starter's model carries the shared
//! Settings; a product built on the Starter adds its own domain types as
//! sibling modules here (never inside `settings`).

pub mod settings;

pub use settings::Settings;
