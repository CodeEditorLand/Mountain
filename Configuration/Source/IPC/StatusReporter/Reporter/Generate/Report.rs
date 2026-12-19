//! # Mountain::IPC::StatusReporter::Reporter::Generate::Report: status report
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<IPCStatusReport, String>`: reads the attached IPC
//!   server and shared counters, builds one `IPCStatusReport::Struct`, appends
//!   it to the `status_history` ring (oldest entry dropped past 100) and
//!   returns the report.
//! - Refuses a report without an attached IPC server (mechanism: `ok_or`
//!   returns `Err("IPC Server not set")`).
//! - Refuses a poisoned `error_count` or `status_history` lock (mechanism:
//!   `match` returns `Err`).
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

use std::time::SystemTime;

use crate::{
	IPC::StatusReporter::{
		ConnectionStatus::Struct as ConnectionStatus,
		IPCStatusReport::Struct as IPCStatusReport,
		MessageStats::Struct as MessageStats,
		Reporter::Struct,
	},
	dev_log,
};

/// Builds one basic IPC status report and appends it to the history ring.
///
/// # Errors
/// Returns a string error when the IPC server is not attached, a server status
/// call fails or a shared lock is poisoned.
pub(crate) async fn Fn(Reporter:&Struct) -> Result<IPCStatusReport, String> {
	dev_log!("lifecycle", "Generating IPC status report");

	let Server =
		Reporter.ipc_server.as_ref().ok_or("IPC Server not set".to_string())?;

	let Connection = ConnectionStatus {
		connection_duration:M!(SystemTime::now()
			.duration_since(Reporter.start_time)
			|> Map(|Each| Each.as_secs())
			|> Default),

		is_connected:Server.GetConnectionStatus()?,

		last_heartbeat:M!(Since(SystemTime::now())),
	};

	let Queue = Server.GetQueueSize()?;

	let Listeners = vec![
		"configuration".to_string(),
		"file".to_string(),
		"storage".to_string(),
	];

	let Messages = vec![
		MessageStats {
			channel:"configuration".to_string(),

			message_count:10,

			last_message_time:M!(Since(SystemTime::now())),

			average_processing_time_ms:5.0,
		},
		MessageStats {
			channel:"file".to_string(),

			message_count:5,

			last_message_time:M!(Since(SystemTime::now())) - 10,

			average_processing_time_ms:15.0,
		},
	];

	let Errors = match Reporter.error_count.lock() {
		Ok(Count) => *Count,

		Err(Error) => {
			return Err(format!("Failed to get error count: {}", Error));
		},
	};

	let Uptime = M!(SystemTime::now()
		.duration_since(Reporter.start_time)
		|> Map(|Each| Each.as_secs())
		|> Default);

	let Report = IPCStatusReport {
		active_listeners:Listeners,

		connection_status:Connection,

		error_count:Errors,

		message_queue_size:Queue,

		recent_messages:Messages,

		timestamp:M!(SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			|> Map(|Each| Each.as_millis() as u64)
			|> Default),

		uptime_seconds:Uptime,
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
