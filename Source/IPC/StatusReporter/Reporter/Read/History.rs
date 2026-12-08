//! # Reporter::Read::History: the report ring
//!
//! ## What this is
//!
//! The last-100 generated reports, oldest first.
//!
//! ## What it refuses
//!
//! - A live handle to the ring: the caller gets a copy, so no guard escapes.

use crate::IPC::StatusReporter::{
	IPCStatusReport::Struct as IPCStatusReport,
	Reporter::Struct,
};

pub(crate) fn Fn(Reporter:&Struct) -> Result<Vec<IPCStatusReport>, String> {
	let History = Reporter
		.status_history
		.lock()
		.map_err(|Error| format!("Failed to access status history: {}", Error))?;

	Ok(History.clone())
}
