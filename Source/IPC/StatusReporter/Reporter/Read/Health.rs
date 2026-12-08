//! # Reporter::Read::Health: the health snapshot
//!
//! ## What this is
//!
//! The `HealthMonitor::Struct` score and issues that
//! `Reporter::Check::Health` last wrote.
//!
//! ## What it refuses
//!
//! - A live handle to the monitor: the caller gets a copy, so a listener that
//!   re-enters the state cannot deadlock against this read.

use crate::IPC::StatusReporter::{
	HealthMonitor::Struct as HealthMonitor,
	Reporter::Struct,
};

pub(crate) fn Fn(Reporter:&Struct) -> Result<HealthMonitor, String> {
	let Monitor = Reporter
		.health_monitor
		.lock()
		.map_err(|Error| format!("Failed to access health monitor: {}", Error))?;

	Ok(Monitor.clone())
}
