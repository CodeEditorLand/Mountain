//! # Mountain::IPC::WindServiceHandlers::Diagnostics: diagnostics channel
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

use serde_json::{Value, json};

/// Memory totals in bytes from one refreshed `sysinfo` system snapshot:
/// `(total, used, free, available)`. Returns `None` when `System::new()` fails.
fn Memory() -> Option<(u64, u64, u64, u64)> {
	let mut Sys = sysinfo::System::new().ok()?;

	Sys.refresh_memory();

	Some((
		Sys.total_memory(),
		Sys.used_memory(),
		Sys.free_memory(),
		Sys.available_memory(),
	))
}

/// Dispatches one `diagnostics:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"diagnostics:getSystemInfo" => {
			let (Total, Used, Free, _) = Memory().unwrap_or((0, 0, 0, 0));

			let Cpus =
				sysinfo::System::new().map(|Sys| Sys.cpus().len()).unwrap_or(0);

			Some(Ok(json!({
				"cpus": Cpus,
				"memory": {
					"freeBytes": Free,
					"totalBytes": Total,
					"usedBytes": Used,
				},
				"os": {
					"arch": std::env::consts::ARCH,
					"hostname": sysinfo::System::host_name().unwrap_or_default(),
					"release": sysinfo::System::kernel_version().unwrap_or_default(),
					"type": std::env::consts::OS,
					"version": sysinfo::System::os_version().unwrap_or_default(),
				},
				"pid": std::process::id(),
			})))
		},

		"diagnostics:getPerformanceInfo" => {
			let (Total, Used, Free, Available) =
				Memory().unwrap_or((0, 0, 0, 0));

			let Resident = sysinfo::get_current_pid()
				.ok()
				.and_then(|PID| {
					let mut Sys = sysinfo::System::new().ok()?;

					Sys.refresh_processes(
						sysinfo::ProcessesToUpdate::Some(&[PID]),
						true,
					);

					Sys.process(PID).map(|Process| Process.memory())
				})
				.unwrap_or(0);

			Some(Ok(json!({
				"memory": {
					"availableBytes": Available,
					"freeBytes": Free,
					"totalBytes": Total,
					"usedBytes": Used,
				},
				"process": {
					"memoryBytes": Resident,
					"pid": std::process::id(),
				},
			})))
		},

		"diagnostics:getDiagnostics" => Some(Ok(json!([]))),

		"diagnostics:getWorkspaceFileExtensions" => {
			Some(Ok(json!({ "extensions": [] })))
		},

		"diagnostics:reportWorkspaceStats" => {
			Some(Ok(json!({
				"configFiles": [],
				"fileTypes": [],
				"launchConfigFiles": [],
			})))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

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
}
