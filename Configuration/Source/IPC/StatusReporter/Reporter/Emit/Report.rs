//! # Reporter::Emit::Report: send the report to Sky
//!
//! ## What this is
//!
//! Refreshes performance and health, then emits `ipc-status-report` with the
//! comprehensive payload and its two slices (`ipc-performance-metrics`,
//! `ipc-health-status`).
//!
//! ## What it refuses
//!
//! - A silent first failure: the comprehensive emit is the report, so its error
//!   is returned; the two slice emits only log.
//! - A stale snapshot: the emit reads the values it just refreshed.

use std::time::SystemTime;

use FactoryMacro::T;
use tauri::Emitter;

use crate::{
	IPC::StatusReporter::{
		ComprehensiveStatusReport::Struct as ComprehensiveStatusReport,
		Reporter::{Check, Generate, Read, Struct, Update},
	},
	dev_log,
};

pub(crate) async fn Fn(Reporter:&Struct) -> Result<(), String> {
	dev_log!("lifecycle", "Reporting IPC status to Sky");

	let Report = Generate::Report::Fn(Reporter).await?;

	Update::Performance::Fn(Reporter).await?;

	Check::Health::Fn(Reporter).await?;

	let PerformanceMetrics = Read::Performance::Fn(Reporter)?;

	let HealthStatus = Read::Health::Fn(Reporter)?;

	let Comprehensive = ComprehensiveStatusReport {
		basic_status:Report.clone(),

		performance_metrics:PerformanceMetrics.clone(),

		health_status:HealthStatus.clone(),

		timestamp:T!(SystemTime::now()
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
