//! # Mountain::IPC::WindServiceHandlers::Navigation::HistoryPush
//!
//! ## What this is
//!
//! Pushes a URI onto the navigation history; called by Wind on every active
//! editor change so the back/forward chain reflects the jump trail.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: returns the error `"history:push requires
//!   uri"`.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("history:push requires uri".to_string())?
		.to_owned();

	RunTime.Environment.ApplicationState.Feature.NavigationHistory.Push(URI);

	Ok(Value::Null)
}
