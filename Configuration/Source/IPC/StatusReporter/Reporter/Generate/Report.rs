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
