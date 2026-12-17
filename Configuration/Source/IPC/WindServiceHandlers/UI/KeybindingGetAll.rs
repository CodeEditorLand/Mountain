//! # Mountain::IPC::WindServiceHandlers::UI::KeybindingGetAll
//!
//! ## What this is
//!
//! Wire method `keybinding:getAll`: returns all registered keybindings from
//! the run time's application state.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure read of shared state.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let All = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Keybindings
		.GetAllKeybindings();

	Ok(json!(All))
}
