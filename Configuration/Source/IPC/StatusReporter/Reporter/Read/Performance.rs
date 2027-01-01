//! # LibraryMountain::IPC::StatusReporter::Reporter::Read::Performance: cached metrics
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> Result<PerformanceMetrics, String>`: returns a copy of the
//!   `PerformanceMetrics::ReportPerformanceMetricsRow` that
//!   `Reporter::Update::Performance` last wrote.
//! - Refuses a poisoned `performance_metrics` lock (mechanism: `map_err`
//!   returns `Err`).
//!
//! ## Limits
//!
//! - The caller receives a clone, not a live handle; later updates are not
//!   reflected in the copy.

/// Returns a copy of the cached performance snapshot.
///
/// # Errors
/// Returns a string error when the performance-metrics lock is poisoned.
pub(crate) fn Fn(
	Reporter: &StatusReporterReporter,
) -> Result<PerformanceMetrics, String> {
	let Metrics = Reporter.performance_metrics.lock().map_err(|Error| {
		format!("Failed to access performance metrics: {}", Error)
	})?;

	Ok(Metrics.clone())
}

use crate::IPC::StatusReporter::{
	Report::PerformanceMetrics::ReportPerformanceMetricsRow as PerformanceMetrics,
	Reporter::StatusReporterReporter,
};
