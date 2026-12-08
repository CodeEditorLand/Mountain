//! # Reporter::Generate::Report: build one status report
//!
//! ## What this is
//!
//! Reads the IPC server handle and the shared counters, builds one
//! `IPCStatusReport::Struct`, and appends it to the last-100 ring.
//!
//! ## What it refuses
//!
//! - A report without a server: no handle is an error, not a zeroed report.
//! - An unbounded ring: the oldest entry is dropped past 100.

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

pub(crate) async fn Fn(Reporter:&Struct) -> Result<IPCStatusReport, String> {
	dev_log!("lifecycle", "Generating IPC status report");

	let Server = Reporter
		.ipc_server
		.as_ref()
		.ok_or("IPC Server not set".to_string())?;

	let Connection = ConnectionStatus {
		is_connected:Server.get_connection_status()?,

		last_heartbeat:SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs(),

		connection_duration:SystemTime::now()
			.duration_since(Reporter.start_time)
			.unwrap_or_default()
			.as_secs(),
	};

	let Queue = Server.get_queue_size()?;

	let Listeners = vec![
		"configuration".to_string(),
		"file".to_string(),
		"storage".to_string(),
	];

	let Messages = vec![
		MessageStats {
			channel:"configuration".to_string(),

			message_count:10,

			last_message_time:SystemTime::now()
				.duration_since(SystemTime::UNIX_EPOCH)
				.unwrap_or_default()
				.as_secs(),

			average_processing_time_ms:5.0,
		},
		MessageStats {
			channel:"file".to_string(),

			message_count:5,

			last_message_time:SystemTime::now()
				.duration_since(SystemTime::UNIX_EPOCH)
				.unwrap_or_default()
				.as_secs()
				- 10,

			average_processing_time_ms:15.0,
		},
	];

	let Errors = match Reporter.error_count.lock() {
		Ok(Count) => *Count,

		Err(Error) => {
			return Err(format!("Failed to get error count: {}", Error));
		},
	};

	let Uptime = SystemTime::now()
		.duration_since(Reporter.start_time)
		.unwrap_or_default()
		.as_secs();

	let Report = IPCStatusReport {
		timestamp:SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			.unwrap_or_default()
			.as_millis() as u64,

		connection_status:Connection,

		message_queue_size:Queue,

		active_listeners:Listeners,

		recent_messages:Messages,

		error_count:Errors,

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
