//! # LibraryMountain::IPC::StatusReporter::Reporter::Read::Health: health snapshot
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<HealthMonitor, String>`: returns a copy of the
//!   `HealthMonitor::HealthHealthMonitorRow` that `Reporter::Check::Health`
//!   last wrote.
//! - Refuses a poisoned `health_monitor` lock (mechanism: `map_err` returns
//!   `Err`).
//!
//! ## Limits
//!
//! - The caller receives a clone, not a live handle; no guard escapes the call
//!   and later writes are not reflected in the copy.

/// Returns a copy of the cached health snapshot.
///
/// # Errors
/// Returns a string error when the health-monitor lock is poisoned.
pub(crate) fn Fn(
	Reporter: &StatusReporterReporter,
) -> Result<HealthMonitor, String> {
	let Monitor = Reporter.health_monitor.lock().map_err(|Error| {
		format!("Failed to access health monitor: {}", Error)
	})?;

	Ok(Monitor.clone())
}

use crate::IPC::StatusReporter::{
	Health::HealthMonitor::HealthHealthMonitorRow as HealthMonitor,
	Reporter::StatusReporterReporter,
};
