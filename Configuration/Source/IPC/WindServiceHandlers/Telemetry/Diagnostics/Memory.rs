//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::Diagnostics::Memory::Fn: Memory
//!

/// Memory totals in bytes from one refreshed `sysinfo` system snapshot:
/// `(total, used, free, available)`. Returns `None` when `System::new()` fails.
pub(super) fn Fn() -> Option<(u64, u64, u64, u64)> {
	let mut Sys = sysinfo::System::new().ok()?;

	Sys.refresh_memory();

	Some((
		Sys.total_memory(),
		Sys.used_memory(),
		Sys.free_memory(),
		Sys.available_memory(),
	))
}

use serde_json::{Value, json};
