//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::Diagnostics: diagnostics channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `diagnostics:*`:
//!   - `diagnostics:getSystemInfo()`: OS type/arch/release/version/hostname,
//!     CPU count and memory totals from `sysinfo` plus the process id;
//!   - `diagnostics:getPerformanceInfo()`: memory totals from `sysinfo` plus
//!     this process's resident memory (`Process::memory()`);
//!   - `diagnostics:getDiagnostics()`: `[]` (no diagnostics collected here);
//!   - `diagnostics:getWorkspaceFileExtensions()`: `{ extensions: [] }` (no
//!     workspace scan is owned by this handler);
//!   - `diagnostics:reportWorkspaceStats()`: `{ configFiles: [], fileTypes: [],
//!     launchConfigFiles: [] }`;
//!   - unknown `diagnostics:*` commands return `None`.
//! - `MUST` read real system values when `sysinfo` succeeds and fall back to
//!   zero/empty values when it fails (mechanism: `System::new().ok()`).
//!
//! ## Limits
//!
//! - Does not walk the workspace for file extensions, diagnostics or config
//!   files; those arrays are empty by design here.
//! - CPU usage percentages are not reported (only the CPU count).

pub mod Memory;

pub mod Route;

#[cfg(test)]
mod Test {

	#[test]
	fn Diagnostics_Reports_System_And_Performance_Info() {
		let SystemInfo = Route("diagnostics:getSystemInfo", &[])
			.expect("system info arm")
			.expect("ok");

		assert_eq!(SystemInfo["os"]["type"], std::env::consts::OS);

		assert_eq!(SystemInfo["pid"], std::process::id());

		assert!(SystemInfo["memory"]["totalBytes"].is_u64());

		let Perf = Route("diagnostics:getPerformanceInfo", &[])
			.expect("performance arm")
			.expect("ok");

		assert!(Perf["memory"]["availableBytes"].is_u64());

		assert!(Perf["process"]["memoryBytes"].is_u64());

		assert_eq!(
			Route("diagnostics:getDiagnostics", &[])
				.expect("diagnostics arm")
				.unwrap(),
			json!([])
		);

		assert!(Route("diagnostics:unknown", &[]).is_none());
	}

	use serde_json::json;

	use super::{
	Memory::Fn as Memory,
	Route::Fn as Route,
};
}
