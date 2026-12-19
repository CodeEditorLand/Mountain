//! # Mountain::IPC::StatusReporter::Reporter::Emit::Report: report to Sky
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>`: generates the basic report, refreshes
//!   performance metrics and health, reads both snapshots, then emits
//!   `ipc-status-report` with a `ComprehensiveStatusReport` followed by the
//!   `ipc-performance-metrics` and `ipc-health-status` slices.
//! - `MUST` return `Err` when generation, the performance update, the health
//!   check or the comprehensive emit fails (mechanism: `?` and the `return Err`
//!   in the `match` arm).
//! - `MUST NOT` fail the call on a slice-emit error; those errors are logged
//!   (mechanism: `match` logs the `Err` arm and continues).
//!
//! ## Limits
//!
//! - Slice emits are best-effort; a failed slice is not retried.
//! - Snapshot freshness and values belong to `Generate::Report`,
//!   `Update::Performance`, `Check::Health`, `Read::Performance` and
//!   `Read::Health`.

use std::time::SystemTime;

use tauri::Emitter;

use crate::{
	IPC::StatusReporter::{
		ComprehensiveStatusReport::Struct as ComprehensiveStatusReport,
		Reporter::{Check, Generate, Read, Struct, Update},
	},
	dev_log,
};

/// Refreshes the snapshots and emits the comprehensive report and its slices.
///
/// # Errors
/// Returns a string error when report generation, the performance update, the
/// health check or the comprehensive emit fails.
pub(crate) async fn Fn(Reporter:&Struct) -> Result<(), String> {
	dev_log!("lifecycle", "Reporting IPC status to Sky");

	let Report = Generate::Report::Fn(Reporter).await?;

	Update::Performance::Fn(Reporter).await?;

	Check::Health::Fn(Reporter).await?;

	let PerformanceMetrics = Read::Performance::Fn(Reporter)?;

	let HealthStatus = Read::Health::Fn(Reporter)?;

	let Comprehensive = ComprehensiveStatusReport {
		basic_status:Report.clone(),

		health_status:HealthStatus.clone(),

		performance_metrics:PerformanceMetrics.clone(),

		timestamp:M!(SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			|> Map(|Each| Each.as_millis() as u64)
			|> Default),
	};

	match Reporter
		.runtime
		.Environment
		.ApplicationHandle
		.emit("ipc-status-report", &Comprehensive)
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"error: [StatusReporter] Failed to emit status report to Sky: \
				 {}",
				Error
			);

			return Err(format!("Failed to emit status report: {}", Error));
		},
	}

	match Reporter
		.runtime
		.Environment
		.ApplicationHandle
		.emit("ipc-performance-metrics", &PerformanceMetrics)
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"error: [StatusReporter] Failed to emit performance metrics: \
				 {}",
				Error
			);
		},
	}

	match Reporter
		.runtime
		.Environment
		.ApplicationHandle
		.emit("ipc-health-status", &HealthStatus)
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"error: [StatusReporter] Failed to emit health status: {}",
				Error
			);
		},
	}

	dev_log!("lifecycle", "Comprehensive status report sent to Sky");

	Ok(())
}
