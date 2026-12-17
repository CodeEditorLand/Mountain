//! # Reporter::Check::Health: score the connection
//!
//! ## What this is
//!
//! Scores connection state, queue depth and average latency into
//! `HealthMonitor::Struct`, then raises `ipc-health-alert` below
//! `Reporter::Alert::Threshold::Const`.
//!
//! ## What it refuses
//!
//! - A guard held across the emit: the snapshot is written, the guard dropped,
//!   and only then is the alert emitted - a listener that re-enters the state
//!   would otherwise deadlock.
//! - A silent connection error: `get_connection_status` and `get_queue_size`
//!   propagate, because a check that cannot read the server is not a score.

pub mod Now {
	//! # Check::Health::Now: the millisecond clock
	//!
	//! ## What this is
	//!
	//! Unix time in milliseconds, for `detected_at` stamps and the
	//! last-health-check marker.
	//!
	//! ## What it refuses
	//!
	//! - A panic on a pre-epoch clock: an out-of-range duration reads as zero
	//!   rather than aborting a health check.

	use std::time::SystemTime;

	pub(crate) fn Fn() -> u64 {
		M!(SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			|> Map(|Each| Each.as_millis() as u64)
			|> Default)
	}
}

use tauri::Emitter;

use crate::{
	IPC::StatusReporter::{
		HealthIssue::Struct as HealthIssue,
		HealthIssueType::Enum as HealthIssueType,
		Reporter::{Alert, Emit, Struct},
		SeverityLevel::Enum as SeverityLevel,
	},
	dev_log,
};

pub(crate) async fn Fn(Reporter:&Struct) -> Result<(), String> {
	let mut Monitor = match Reporter.health_monitor.lock() {
		Ok(Guard) => Guard,

		Err(Error) => {
			return Err(format!("Failed to access health monitor: {}", Error));
		},
	};

	let mut Score:f64 = 100.0;

	let mut Issues = Vec::new();

	match &Reporter.ipc_server {
		Some(Server) => {
			match Server.get_connection_status()? {
				true => {},

				false => {
					Score -= 25.0;

					Issues.push(HealthIssue {
						issue_type:HealthIssueType::ConnectionLoss,
						severity:SeverityLevel::Critical,
						description:"IPC connection lost".to_string(),
						detected_at:Now::Fn(),
						resolved_at:None,
					});
				},
			}
		},

		None => {},
	}

	match &Reporter.ipc_server {
		Some(Server) => {
			let Queue = Server.get_queue_size()?;

			if Queue > 100 {
				Score -= 15.0;

				Issues.push(HealthIssue {
					issue_type:HealthIssueType::QueueOverflow,
					severity:SeverityLevel::High,
					description:format!(
						"Message queue overflow: {} messages",
						Queue
					),
					detected_at:Now::Fn(),
					resolved_at:None,
				});
			}
		},

		None => {},
	}

	let Metrics = match Reporter.performance_metrics.lock() {
		Ok(Guard) => Guard,

		Err(Error) => {
			return Err(format!(
				"Failed to access performance metrics: {}",
				Error
			));
		},
	};

	if Metrics.average_latency_ms > 100.0 {
		Score -= 20.0;

		Issues.push(HealthIssue {
			issue_type:HealthIssueType::HighLatency,
			severity:SeverityLevel::High,
			description:format!(
				"High latency detected: {:.2}ms",
				Metrics.average_latency_ms
			),
			detected_at:Now::Fn(),
			resolved_at:None,
		});
	}

	Monitor.health_score = Score.max(0.0);

	Monitor.issues_detected = Issues;

	Monitor.last_health_check = Now::Fn();

	drop(Monitor);

	if Score < Alert::Threshold::Const {
		dev_log!(
			"lifecycle",
			"warn: [StatusReporter] Health check failed: score {:.1}%",
			Score
		);

		match Emit::Alert::Fn(
			&Reporter.health_monitor,
			Score,
			|Event, Payload| {
				Reporter
					.runtime
					.Environment
					.ApplicationHandle
					.emit(Event, Payload)
					.map_err(|Error| Error.to_string())
			},
		) {
			Ok(()) => {},

			Err(Error) => {
				dev_log!(
					"lifecycle",
					"error: [StatusReporter] Failed to emit health alert: {}",
					Error
				);
			},
		}
	}

	Ok(())
}
