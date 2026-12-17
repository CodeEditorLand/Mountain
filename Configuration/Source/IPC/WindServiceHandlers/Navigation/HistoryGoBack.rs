//! # Mountain::IPC::WindServiceHandlers::Navigation::HistoryGoBack
//!
//! ## What this is
//!
//! Pops the previous URI off the back-stack and returns it; `null` when the
//! stack is empty (caller should disable the back button).
//!
//! ## What it refuses
//!
//! - Nothing at this level: empty stack returns `null`.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let URI =
		RunTime.Environment.ApplicationState.Feature.NavigationHistory.GoBack();

	Ok(URI.map(Value::String).unwrap_or(Value::Null))
}
