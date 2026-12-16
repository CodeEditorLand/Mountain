//! # Reporter::Record::Error: count a failed operation
//!
//! ## What this is
//!
//! Increments the counter the next `IPCStatusReport::Struct` carries.
//!
//! ## What it refuses
//!
//! - A poisoned lock that aborts the caller: a reporter that cannot count is
//!   not a reporter that should fail an unrelated operation.

use crate::IPC::StatusReporter::Reporter::Struct;

pub(crate) fn Fn(Reporter:&Struct) {
	match Reporter.error_count.lock() {
		Ok(mut Count) => *Count += 1,

		Err(_) => {},
	}
}
