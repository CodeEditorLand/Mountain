//! # Mountain::IPC::WindServiceHandlers::Navigation::HistoryGoForward
//!
//! ## What this is
//!
//! Pops the next URI off the forward-stack and returns it; mirrors
//! `HistoryGoBack`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: empty stack returns `null`.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let URI = RunTime
		.Environment
		.ApplicationState
		.Feature
		.NavigationHistory
		.GoForward();

	Ok(URI.map(Value::String).unwrap_or(Value::Null))
}
