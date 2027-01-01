//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation::History::HistoryGetStack: history snapshot
//!
//! ## Contract
//!
//! - `Fn(Arc<ApplicationRunTime>) -> Result<Value, String>`: returns every URI
//!   in the navigation-history stack as a JSON array of strings, oldest first.
//! - `MUST NOT` mutate the navigation history.
//!
//! ## Limits
//!
//! - Never returns `Err`; does not report the active cursor index.

/// Returns every history URI oldest first as a JSON array of strings.
///
/// Always returns `Ok`; the history is only read.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Stack = RunTime
		.Environment
		.ApplicationState
		.Feature
		.NavigationHistory
		.GetStack();

	Ok(Value::Array(Stack.into_iter().map(Value::String).collect()))
}

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
