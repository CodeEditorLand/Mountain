//! # LibraryMountain::IPC::DevLog::SessionTimestamp: cached session stamp
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns the local-time `%Y%m%dT%H%M%S` stamp, computed
//!   once per process and cloned on each call.
//! - `MUST` use the same stamp format as
//!   `WindServiceHandlers::nativeHost:getEnvironmentPaths` so the Mountain dev
//!   log and VS Code's `window<N>/output_*` log share a session directory.
//!
//! ## Limits
//!
//! - Frozen on first call; it does not refresh or advance.
//! - Uses local time, so a timezone change mid-process is not reflected.

use std::sync::OnceLock;

/// Cached local-time `%Y%m%dT%H%M%S` session stamp.
pub fn Fn() -> String {

	static Stamp:OnceLock<String> = OnceLock::new();

	Stamp
		.get_or_init(|| {
			chrono::Local::now().format("%Y%m%dT%H%M%S").to_string()
		})
		.clone()
}
