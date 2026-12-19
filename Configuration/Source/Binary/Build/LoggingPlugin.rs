//! # Mountain::Binary::Build::LoggingPlugin: logging plugin builder
//!
//! ## Contract
//!
//! - `LoggingPlugin(<LogLevel>) -> TauriPlugin<R>`: builds the logging plugin
//!   with Stdout, `Mountain.log` in the log directory (keep-all rotation, local
//!   timezone) and Webview targets, base level `LogLevel`.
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

use log::LevelFilter;
use tauri::plugin::TauriPlugin;
use tauri_plugin_log::{
	RotationStrategy,
	Target,
	TargetKind,
	TimezoneStrategy,
};

use crate::IPC::DevLog;

/// Compress a Rust module target path to its final segment.
///
/// `D::Binary::Main::Entry` → `Entry`
/// `D::Environment::StorageProvider` → `StorageProvider`
fn CompressTarget(Target:&str) -> &str {
	Target.rsplit("::").next().unwrap_or(Target)
}

/// Creates and configures the logging plugin with multi-target output and level
/// filtering.
///
/// # Arguments
///
/// * `LogLevel` - The desired base log level (Trace, Debug, Info, Warn, Error)
///
/// # Returns
///
/// A configured `tauri_plugin_log::TauriPlugin` instance.
///
/// # Targets
///
/// - Stdout: Console output for development/terminal viewing
/// - LogDir: Persistent log file (`Mountain.log`) in the app's log directory
/// - Webview: Logs sent to the webview console for frontend debugging
///
/// # Noise Filtering
///
/// Noisy dependencies are capped at Info (`hyper`, `mio`, `tao`, `tracing`,
/// `tauri::webview`, `wry`) or Warn (`ignore`, `ignore::walk`,
/// `ignore::gitignore`, `globset`, `keyring`, `tauri::manager`,
/// `tauri::manager::asset`). Targets starting with `polling`, `tokio_reactor`
/// or `want` are filtered out.
///
/// # Short Mode
///
/// When `Trace=short`:
/// - Module targets are compressed to their final segment
/// - Long app-data paths are aliased to `$APP`
pub fn LoggingPlugin<R:tauri::Runtime>(LogLevel:LevelFilter) -> TauriPlugin<R> {
	tauri_plugin_log::Builder::new()
		// Configure output targets
		.targets([
			Target::new(TargetKind::Stdout),
			Target::new(TargetKind::LogDir {
				file_name:Some("Mountain.log".into()),
			}),
			Target::new(TargetKind::Webview),
		])
		// Configure file rotation and timezone
		.timezone_strategy(TimezoneStrategy::UseLocal)
		.rotation_strategy(RotationStrategy::KeepAll)
		// Set base log level
		.level(LogLevel)
		// Cap very noisy dependencies at Info level
		.level_for("hyper", LevelFilter::Info)
		.level_for("mio", LevelFilter::Info)
		.level_for("tao", LevelFilter::Info)
		.level_for("tracing", LevelFilter::Info)
		// `ignore` and `globset` (used by Mountain's extension scanner and
		// file walking) emit a DEBUG line per `.gitignore` opened, per glob
		// compiled and per file whitelisted/ignored, drowning out extension
		// activation, SCM and IPC traces. Cap to Warn so those signals stay
		// readable.
		.level_for("ignore", LevelFilter::Warn)
		.level_for("ignore::walk", LevelFilter::Warn)
		.level_for("ignore::gitignore", LevelFilter::Warn)
		.level_for("globset", LevelFilter::Warn)
		// `keyring` (used by Mountain's secret-storage path) emits a 3-line
		// DEBUG block per `get_password` call - "creating entry", "created
		// entry", "get password from entry" - per refresh tick. Cap to Warn
		// alongside the other dependency mutes.
		.level_for("keyring", LevelFilter::Warn)
		// Tauri's asset manager logs every fallback probe (`asset.html`,
		// `asset/index.html`, etc.) at DEBUG and then a single ERROR when the
		// asset is not in the bundled resources. Missing sourcemap and module
		// URLs in dev are expected and harmless. Cap the chatter to Warn so
		// the extension-activation signal stays readable.
		.level_for("tauri::manager", LevelFilter::Warn)
		.level_for("tauri::manager::asset", LevelFilter::Warn)
		.level_for("tauri::webview", LevelFilter::Info)
		.level_for("wry", LevelFilter::Info)
		// Filter out extremely noisy targets
		.filter(|Metadata| {
			!Metadata.target().starts_with("polling")
				&& !Metadata.target().starts_with("tokio_reactor")
				&& !Metadata.target().starts_with("want")
		})
		// Format logs with category-like structure: [LEVEL] [TARGET] message
		.format(|out, message, record| {
			if DevLog::IsShort::Fn() {
				let ShortTarget = CompressTarget(record.target());

				let RawMessage = format!("{}", message);

				let Aliased = DevLog::AliasPath::Fn(&RawMessage);

				out.finish(format_args!(
					"[{:<5}] [{}] {}",
					record.level(),
					ShortTarget,
					Aliased
				))
			} else {
				out.finish(format_args!(
					"[{:<5}] [{}] {}",
					record.level(),
					record.target(),
					message
				))
			}
		})
		.build()
}
