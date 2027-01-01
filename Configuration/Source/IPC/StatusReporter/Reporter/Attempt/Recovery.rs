//! # LibraryMountain::IPC::StatusReporter::Reporter::Attempt::Recovery: restart bridge
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<(), String>`: increments `recovery_attempts`,
//!   disposes and reinitialises the attached IPC server when one is present,
//!   then zeroes `error_count` and returns `Ok(())`.
//! - `MUST NOT` hold the health-monitor guard across the server awaits
//!   (mechanism: the lock is released at the end of the inner block before
//!   `dispose` and `initialize`).
//! - Refuses to clear `error_count` on a failed restart: a poisoned
//!   health-monitor lock, a failed `dispose` or a failed `initialize` returns
//!   `Err` before the counter is cleared (mechanism: early `return Err`).
//!
//! ## Limits
//!
//! - A missing IPC server skips dispose and initialise but still zeroes
//!   `error_count`.
//! - The `error_count` reset is an atomic store and cannot fail.

/// Runs one recovery attempt against the attached IPC server.
///
/// # Errors
/// Returns a string error when the health-monitor lock is poisoned, `dispose`
/// fails or `initialize` fails.
pub(crate) async fn Fn(Reporter:&StatusReporterReporter) -> Result<(), String> {

	// The guard is released before the awaits below: a std MutexGuard is not
	// Send, and holding it across `Server.initialize().await` made the
	// enclosing Tauri command future non-Send.
	let Attempt = {
		let mut Monitor =
			M!(Take_Ok(Reporter.health_monitor.lock(), Guard, Error, {
				return Err(format!(
					"Failed to access health monitor: {}",

					Error
				));
			}));

		Monitor.recovery_attempts += 1;

		Monitor.recovery_attempts
	};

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

	Reporter.error_count.store(0, Ordering::Release);

	dev_log!(
		"lifecycle",

		"[StatusReporter] Recovery attempt {} completed",

		Attempt
	);

	Ok(())
}

use std::sync::atomic::Ordering;

use crate::{IPC::StatusReporter::Reporter::StatusReporterReporter, dev_log};
