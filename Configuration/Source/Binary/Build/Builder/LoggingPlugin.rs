//! # LibraryMountain::Binary::Build::Builder::LoggingPlugin: logging plugin builder
//!
//! ## Contract
//!
//! - `LoggingPlugin::Fn(<LogLevel>) -> TauriPlugin<R>`: builds the logging
//!   plugin with Stdout, `Mountain.log` in the log directory (keep-all
//!   rotation, local timezone) and Webview targets, base level `LogLevel`.
//! - `MUST` cap `hyper`, `mio`, `tao`, `tracing`, `tauri::webview` and `wry` at
//!   `Info`, and `ignore`, `ignore::walk`, `ignore::gitignore`, `globset`,
//!   `keyring`, `tauri::manager` and `tauri::manager::asset` at `Warn`.
//! - Refuses logs whose target starts with `polling`, `tokio_reactor` or `want`
//!   (mechanism: `filter` closure).
//!
//! ## Limits
//!
//! - Level caps and filters are static; the caller supplies the base level.
//! - In short mode (`DevLog::IsShort::Fn`) it compresses targets to the final
//!   `::` segment and aliases app-data paths; it does not change level
//!   filtering.
//! - Level caps and filters are static; the caller supplies the base level.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Compress a Rust module target path to its final segment.
pub mod CompressTarget;

/// Creates and configures the logging plugin.
pub mod LoggingPlugin;
