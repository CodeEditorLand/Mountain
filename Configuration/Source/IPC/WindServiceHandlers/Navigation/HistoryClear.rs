//! # Mountain::IPC::WindServiceHandlers::Navigation::HistoryClear
//!
//! ## What this is
//!
//! Wipes both the back- and forward-stacks of navigation history; issued on
//! workspace close/reload so a stale URL list does not leak into the next
//! session.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure state clear.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	RunTime.Environment.ApplicationState.Feature.NavigationHistory.Clear();

	Ok(Value::Null)
}
