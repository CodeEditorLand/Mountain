//! # Mountain::IPC::WindServiceHandlers::UI::WorkingCopyGetDirtyCount: count dirty URIs
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `workingCopy:getDirtyCount`; returns the number of dirty URIs as a JSON
//!   number.
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Counts only URIs marked through `SetDirty`; in-memory state only.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Returns the number of dirty working copies.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Count = RunTime
		.Environment
		.ApplicationState
		.Feature
		.WorkingCopy
		.GetDirtyCount();

	Ok(json!(Count))
}
