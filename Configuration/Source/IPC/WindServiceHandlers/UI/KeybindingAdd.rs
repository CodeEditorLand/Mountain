//! # Mountain::IPC::WindServiceHandlers::UI::KeybindingAdd
//!
//! ## What this is
//!
//! Wire method `keybinding:add`: registers a dynamic keybinding (command id,
//! key expression, optional when clause) on the keybindings feature state.
//!
//! ## What it refuses
//!
//! - A missing command id or key expression: `"keybinding:add requires
//!   commandId"` / `"keybinding:add requires keybinding"`.

use std::sync::Arc;

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let CommandID = M!(
		Arguments
			|> First
			|> Texted
			|> Require("keybinding:add requires commandId")
	)?
	.to_owned();

	let KeyExpression = M!(
		Arguments
			|> Key(1)
			|> Texted
			|> Require("keybinding:add requires keybinding")
	)?
	.to_owned();

	let When = M!(Arguments |> Key(2) |> Texted |> Map(str::to_owned));

	RunTime.Environment.ApplicationState.Feature.Keybindings.AddKeybinding(
		CommandID,

		KeyExpression,

		When,
	);

	Ok(Value::Null)
}
