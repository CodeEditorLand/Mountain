//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product::ProductRouter::System_Version::Fn: System_Version
//!

use serde_json::{Map, Value, json};

/// The host OS version string, falling back to the OS name.
pub(super) fn Fn() -> String {
	sysinfo::System::os_version()
		.ok()
		.filter(|Version| !Version.trim().is_empty())
		.unwrap_or_else(|| std::env::consts::OS.to_string())
}
