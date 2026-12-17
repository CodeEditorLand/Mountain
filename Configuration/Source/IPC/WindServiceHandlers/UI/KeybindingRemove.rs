//! # Mountain::IPC::WindServiceHandlers::UI::KeybindingRemove
//!
//! ## What this is
//!
//! Wire method `keybinding:remove`: removes the binding for the command id in
//! argument 0.
//!
//! ## What it refuses
//!
//! - A missing or non-string command id: returns the error `"keybinding:remove
//!   requires commandId"`.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let CommandID = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("keybinding:remove requires commandId".to_string())?;

	RunTime
		.Environment
		.ApplicationState
		.Feature
		.Keybindings
		.RemoveKeybinding(CommandID);

	Ok(Value::Null)
}
