//! # LibraryMountain::IPC::StatusReporter::Reporter::Generate::Report: status report
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<IPCStatusReport, String>`: reads the attached IPC
//!   server and shared counters, builds one
//!   `IPCStatusReport::ReportIPCStatusReport`, appends it to the
//!   `status_history` ring (oldest entry dropped past 100) and returns the
//!   report.
//! - Refuses a report without an attached IPC server (mechanism: `ok_or`
//!   returns `Err("IPC Server not set")`).
//! - Refuses a poisoned `status_history` lock (mechanism: `match` returns
//!   `Err`). `error_count` is an atomic load and cannot fail.
//!
//! ## Limits
//!
//! - `active_listeners` and `recent_messages` are fixed sample values, not live
//!   listener or counter data; only `is_connected`, `message_queue_size`,
//!   `error_count` and the uptimes come from state.
//! - `timestamp` is milliseconds since the Unix epoch; `last_heartbeat`,
//!   `last_message_time`, `connection_duration` and `uptime_seconds` are
//!   seconds.
//! - Server status errors from `GetConnectionStatus` and `GetQueueSize`
//!   propagate through `?`.

/// Builds one basic IPC status report and appends it to the history ring.
///
/// # Errors
/// Returns a string error when the IPC server is not attached, a server status
/// call fails or a shared lock is poisoned.
pub(crate) async fn Fn(
	Reporter: &StatusReporterReporter,
) -> Result<IPCStatusReport, String> {
	dev_log!("lifecycle", "Generating IPC status report");

	let Server =
		Reporter.ipc_server.as_ref().ok_or("IPC Server not set".to_string())?;

	let Connection = ConnectionStatus {
		connection_duration: Hosted::Time::Now_Millis::Fn()
			.checked_sub(Reporter.start_time)
			.map(|Each| Each / 1000)
			.unwrap_or(0),

		is_connected: Server.GetConnectionStatus()?,

		last_heartbeat: Hosted::Time::Now_Seconds::Fn(),
	};

	let Queue = Server.GetQueueSize()?;

	let Listeners = vec![
		"configuration".to_string(),
		"file".to_string(),
		"storage".to_string(),
	];

	let Messages = vec![
		MessageStats {
			channel: "configuration".to_string(),

			message_count: 10,

			last_message_time: Hosted::Time::Now_Seconds::Fn(),

			average_processing_time_ms: 5.0,
		},
		MessageStats {
			channel: "file".to_string(),

			message_count: 5,

			last_message_time: Hosted::Time::Now_Seconds::Fn() - 10,

			average_processing_time_ms: 15.0,
		},
	];

	let Errors = Reporter.error_count.load(Ordering::Acquire);

	let Uptime = Hosted::Time::Now_Millis::Fn()
		.checked_sub(Reporter.start_time)
		.map(|Each| Each / 1000)
		.unwrap_or(0);

	let Report = IPCStatusReport {
		active_listeners: Listeners,

		connection_status: Connection,

		error_count: Errors,

		message_queue_size: Queue,

		recent_messages: Messages,

		timestamp: Hosted::Time::Now_Millis::Fn(),

		uptime_seconds: Uptime,
	};

	match Reporter.status_history.lock() {
		Ok(mut History) => {
			History.push(Report.clone());

			if History.len() > 100 {
				History.remove(0);
			}
		},

		Err(Error) => {
			return Err(format!("Failed to access status history: {}", Error));
		},
	}

	Ok(Report)
}

use std::{sync::atomic::Ordering, time::SystemTime};

use crate::{
	IPC::StatusReporter::{
		ConnectionStatus::ReportConnectionStatusRow as ConnectionStatus,
		IPCStatusReport::ReportIPCStatusReport as IPCStatusReport,
		MessageStats::ReportMessageStats as MessageStats,
		Reporter::StatusReporterReporter,
	},
	dev_log,
};
