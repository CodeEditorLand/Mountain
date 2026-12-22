//! # LibraryMountain::IPC::StatusReporter::Reporter::Check::Health: health scoring
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>`: scores connection state (25 points),
//!   queue depth above 100 (15 points) and average latency above 100 ms (20
//!   points) into `HealthMonitor::Struct`, clamps the stored score at zero, and
//!   raises `ipc-health-alert` when the unclamped score is below
//!   `Reporter::Alert::Threshold::Const`.
//! - `MUST` release the health-monitor guard before calling
//!   `Reporter::Emit::Alert::Fn` (mechanism: `drop(Monitor)` before the emit).
//! - Refuses a silent connection error: `GetConnectionStatus` and
//!   `GetQueueSize` errors propagate through `?` (mechanism: `Result`).
//! - Refuses a poisoned health-monitor or performance-metrics lock (mechanism:
//!   `match` returns `Err`).
//!
//! ## Limits
//!
//! - When `ipc_server` is `None`, the connection and queue deductions are
//!   skipped; only the latency check still applies.
//! - The performance-metrics guard remains alive through the emit; only the
//!   health-monitor guard is dropped first.
//! - Alert emit errors are logged, not returned.

pub mod Now {
	//! # LibraryMountain::IPC::StatusReporter::Reporter::Check::Health::Now: clock
	//!
	//! ## Contract
	//!
	//! - `Fn() -> u64`: Unix time in milliseconds, used for `detected_at`
	//!   stamps and the `last_health_check` marker.
	//!
	//! ## Limits
	//!
	//! - A pre-epoch or out-of-range clock reads as zero rather than panicking
	//!   (mechanism: `Default` on the failed duration).

	use std::time::SystemTime;

	/// Returns Unix time in milliseconds, or `0` when the clock is before the
	/// Unix epoch.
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

/// Recomputes the health snapshot and emits an alert below the threshold.
///
/// # Errors
/// Returns a string error when a lock is poisoned or the IPC server status
/// calls fail.
pub(crate) async fn Fn(Reporter:&Struct) -> Result<(), String> {

	let mut Monitor =
		M!(Take_Ok(Reporter.health_monitor.lock(), Guard, Error, {
			return Err(format!("Failed to access health monitor: {}", Error));
		}));

	let mut Score:f64 = 100.0;

	let mut Issues = Vec::new();

	match &Reporter.ipc_server {
		Some(Server) => {
			match Server.GetConnectionStatus()? {
				true => {},

				false => {
					Score -= 25.0;

					Issues.push(HealthIssue {
						description:"IPC connection lost".to_string(),
						detected_at:Now::Fn(),
						issue_type:HealthIssueType::ConnectionLoss,
						resolved_at:None,
						severity:SeverityLevel::Critical,
					});
				},
			}
		},

		None => {},
	}

	match &Reporter.ipc_server {
		Some(Server) => {
			let Queue = Server.GetQueueSize()?;

			if Queue > 100 {
				Score -= 15.0;

				Issues.push(HealthIssue {
					description:format!(
						"Message queue overflow: {} messages",

						Queue
					),
					detected_at:Now::Fn(),
					issue_type:HealthIssueType::QueueOverflow,
					resolved_at:None,
					severity:SeverityLevel::High,
				});
			}
		},

		None => {},
	}

	let Metrics =
		M!(Take_Ok(Reporter.performance_metrics.lock(), Guard, Error, {
			return Err(format!(
				"Failed to access performance metrics: {}",

				Error
			));
		}));

	if Metrics.average_latency_ms > 100.0 {
		Score -= 20.0;

		Issues.push(HealthIssue {
			description:format!(
				"High latency detected: {:.2}ms",

				Metrics.average_latency_ms
			),
			detected_at:Now::Fn(),
			issue_type:HealthIssueType::HighLatency,
			resolved_at:None,
			severity:SeverityLevel::High,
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
