//! # Mountain::IPC::WindServiceHandlers::UI::KeybindingLookup
//!
//! ## What this is
//!
//! Wire method `keybinding:lookup`: returns the binding for the command id in
//! argument 0.
//!
//! ## What it refuses
//!
//! - A missing or non-string command id: returns the error `"keybinding:lookup
//!   requires commandId"`; no binding yields `null`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let CommandID = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("keybinding:lookup requires commandId".to_string())?;

	let Binding = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Keybindings
		.LookupKeybinding(CommandID);

	Ok(Binding.map(|B| json!(B)).unwrap_or(Value::Null))
}
