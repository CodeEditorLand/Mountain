//! # Mountain::IPC::StatusReporter::Reporter::Record::Error: count failure
//!
//! ## Contract
//!
//! - `Fn(&Struct)`: increments `error_count` by one under its mutex.
//! - `MUST NOT` fail or panic on a poisoned lock; the counter is left unchanged
//!   (mechanism: `match` ignores the `Err` arm).
//!
//! ## Limits
//!
//! - Returns nothing; a poisoned lock is silent and the increment is lost.
//! - The `u32` increment is unchecked; nothing reports or clamps overflow.

use crate::IPC::StatusReporter::Reporter::Struct;

/// Increments the shared failed-operation counter by one.
pub(crate) fn Fn(Reporter:&Struct) {
	match Reporter.error_count.lock() {
		Ok(mut Count) => *Count += 1,

		Err(_) => {},
	}
}
