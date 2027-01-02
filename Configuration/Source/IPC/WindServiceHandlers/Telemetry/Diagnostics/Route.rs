//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::Diagnostics::Route::Fn: dispatches one `diagnostics:*` command, or `None` when unknown

/// Dispatches one `diagnostics:*` command, or `None` when unknown.
pub fn Fn(
	Command: &str,

	_Arguments: &[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"diagnostics:getSystemInfo" => {
			let (Total, Used, Free, _) =
				super::Memory::Fn().unwrap_or((0, 0, 0, 0));

			Some(Ok(json!({
				"cpus": sysinfo::System::new().map(|Sys| Sys.cpus().len()).unwrap_or(0),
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
				super::Memory::Fn().unwrap_or((0, 0, 0, 0));

			Some(Ok(json!({
				"memory": {
					"availableBytes": Available,
					"freeBytes": Free,
					"totalBytes": Total,
					"usedBytes": Used,
				},
				"process": {
					"memoryBytes": sysinfo::get_current_pid()
				.ok()
				.and_then(|PID| {
					let mut Sys = sysinfo::System::new().ok()?;

					Sys.refresh_processes(
						sysinfo::ProcessesToUpdate::Some(&[PID]),

						true,
					);

					Sys.process(PID).map(|Process| Process.memory())
				})
				.unwrap_or(0),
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

use serde_json::{Value, json};
