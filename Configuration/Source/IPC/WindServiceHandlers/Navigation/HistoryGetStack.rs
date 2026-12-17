//! # Mountain::IPC::WindServiceHandlers::Navigation::HistoryGetStack
//!
//! ## What this is
//!
//! Snapshot of the entire navigation history as `Vec<String>`; used by the
//! navigate-history quick-pick (Cmd+Alt+-) listing every recently-visited
//! file inline.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure read of shared state.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Stack = RunTime
		.Environment
		.ApplicationState
		.Feature
		.NavigationHistory
		.GetStack();

	Ok(Value::Array(Stack.into_iter().map(Value::String).collect()))
}
