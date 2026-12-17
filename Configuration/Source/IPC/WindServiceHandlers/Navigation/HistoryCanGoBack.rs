//! # Mountain::IPC::WindServiceHandlers::Navigation::HistoryCanGoBack
//!
//! ## What this is
//!
//! Predicate: is the back-stack non-empty? Drives the enabled state of the
//! workbench's back-arrow button.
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
			.CanGoBack(),
	))
}
