//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation::History::HistoryGoForward: move forward in history
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>) -> Result<Value, String>`: moves the history
//!   cursor forward one entry and returns the URI now active as a JSON string.
//! - Refuses a step at the end or on an empty stack: returns `null` (mechanism:
//!   `Option` mapped to `Value::Null`).
//!
//! ## Limits
//!
//! - Never returns `Err`; does not pop entries and does not return the URI that
//!   was left.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;

/// Moves the history cursor forward one entry and returns the URI now active,
/// or JSON `null` at the end or on an empty stack.
///
/// Always returns `Ok`.
pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let URI = RunTime
		.Environment
		.ApplicationState
		.Feature
		.NavigationHistory
		.GoForward();

	Ok(URI.map(Value::String).unwrap_or(Value::Null))
}
