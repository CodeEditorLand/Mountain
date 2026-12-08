//! # Reporter::Attempt::Recovery: restart the bridge
//!
//! ## What this is
//!
//! Disposes and reinitialises the IPC server, zeroes the error counter, and
//! records the attempt on `HealthMonitor::Struct`.
//!
//! ## What it refuses
//!
//! - A half restart: a failed dispose or initialise returns before the error
//!   counter is cleared, so the counter still shows the failures.

use crate::{
	IPC::StatusReporter::Reporter::Struct,
	dev_log,
};

pub(crate) async fn Fn(Reporter:&Struct) -> Result<(), String> {
	let mut Monitor = match Reporter.health_monitor.lock() {
		Ok(Guard) => Guard,

		Err(Error) => {
			return Err(format!("Failed to access health monitor: {}", Error));
		},
	};

	Monitor.recovery_attempts += 1;

	match &Reporter.ipc_server {
		Some(Server) => {
			match Server.dispose() {
				Ok(()) => {},

				Err(Error) => {
					return Err(format!(
						"Failed to dispose IPC server: {}",
						Error
					));
				},
			}

			match Server.initialize().await {
				Ok(()) => {},

				Err(Error) => {
					return Err(format!(
						"Failed to reinitialize IPC server: {}",
						Error
					));
				},
			}
		},

		None => {},
	}

	match Reporter.error_count.lock() {
		Ok(mut Count) => *Count = 0,

		Err(_) => {},
	}

	dev_log!(
		"lifecycle",
		"[StatusReporter] Recovery attempt {} completed",
		Monitor.recovery_attempts
	);

	Ok(())
}
