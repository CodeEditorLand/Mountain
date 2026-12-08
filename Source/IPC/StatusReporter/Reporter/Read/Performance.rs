//! # Reporter::Read::Performance: the cached metrics
//!
//! ## What this is
//!
//! The `PerformanceMetrics::Struct` snapshot `Reporter::Update::Performance`
//! last wrote.
//!
//! ## What it refuses
//!
//! - A live handle to the metrics: the caller gets a copy.

use crate::IPC::StatusReporter::{
	PerformanceMetrics::Struct as PerformanceMetrics,
	Reporter::Struct,
};

pub(crate) fn Fn(Reporter:&Struct) -> Result<PerformanceMetrics, String> {
	let Metrics = Reporter
		.performance_metrics
		.lock()
		.map_err(|Error| {
			format!("Failed to access performance metrics: {}", Error)
		})?;

	Ok(Metrics.clone())
}
