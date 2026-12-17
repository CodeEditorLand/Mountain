//! # Mountain::IPC::WindServiceHandlers::UI::LifecycleGetPhase
//!
//! ## What this is
//!
//! Wire method `lifecycle:getPhase`: returns the current lifecycle phase from
//! the run time's application state.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure read of shared state.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Phase =
		RunTime.Environment.ApplicationState.Feature.Lifecycle.GetPhase();

	Ok(json!(Phase))
}
