//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation::History::HistoryCanGoForward: forward-stack predicate
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>) -> Result<Value, String>`: returns
//!   `Value::Bool(NavigationHistory.CanGoForward())`, true when the stack is
//!   non-empty and `Index + 1 < len`.
//! - `MUST NOT` mutate the navigation history.
//!
//! ## Limits
//!
//! - Never returns `Err`; the `Result` is the handler signature only.

/// Returns whether a next history entry exists as a JSON boolean.
///
/// Always returns `Ok`; the history is only read.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	Ok(Value::Bool(
		RunTime
			.Environment
			.ApplicationState
			.Feature
			.NavigationHistory
			.CanGoForward(),
	))
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
