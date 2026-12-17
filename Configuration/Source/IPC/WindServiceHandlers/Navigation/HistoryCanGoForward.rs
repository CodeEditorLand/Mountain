//! # Mountain::IPC::WindServiceHandlers::Navigation::HistoryCanGoForward
//!
//! ## What this is
//!
//! Predicate: is the forward-stack non-empty? Twin of `HistoryCanGoBack`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure read of shared state.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	Ok(Value::Bool(
		RunTime
			.Environment
			.ApplicationState
			.Feature
			.NavigationHistory
			.CanGoForward(),
	))
}
