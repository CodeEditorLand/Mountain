//! # LibraryMountain::IPC::WindServiceHandlers::Keybinding: dispatch keybinding wire methods
//!
//! ## Contract
//!
//! - `route(RunTime, command, Arguments) -> Option<Result<Value, String>>`:
//!   dispatches `keybinding:add`, `keybinding:remove`, `keybinding:lookup`,
//!   `keybinding:getAll`, `keybinding:resolve` and `keybinding:evaluateWhen`
//!   via `Compositional::Routes!` on the `"keybinding"` log channel.
//! - Refuses any other command by returning `None` so the caller's chain
//!   continues (mechanism: macro `Fallback`).
//!
//! ## Limits
//!
//! - `keybinding:getAll` receives the run time only; the other handlers also
//!   receive `Arguments`.
//! - Dispatch matches the exact wire string; there is no prefix or alias
//!   matching.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::UI::{
		KeybindingAdd::Fn as KeybindingAdd,
		KeybindingEvaluateWhen::Fn as KeybindingEvaluateWhen,
		KeybindingGetAll::Fn as KeybindingGetAll,
		KeybindingLookup::Fn as KeybindingLookup,
		KeybindingRemove::Fn as KeybindingRemove,
		KeybindingResolve::Fn as KeybindingResolve,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes keybinding commands, returning `Some(result)` for handled commands
/// and `None` otherwise.
///
/// # Errors
///
/// Returns `Some(Err)` when the matched handler returns an error string.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {

	Compositional::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "keybinding",

		Rows: {
			Store::Vocabulary::IPC::Keybinding_Add => Some(KeybindingAdd(RunTime.clone(), Arguments).await),

			Store::Vocabulary::IPC::Keybinding_Remove => Some(KeybindingRemove(RunTime.clone(), Arguments).await),

			Store::Vocabulary::IPC::Keybinding_Lookup => Some(KeybindingLookup(RunTime.clone(), Arguments).await),

			Store::Vocabulary::IPC::Keybinding_Get_All => Some(KeybindingGetAll(RunTime.clone()).await),

			Store::Vocabulary::IPC::Keybinding_Resolve => Some(KeybindingResolve(RunTime.clone(), Arguments).await),

			Store::Vocabulary::IPC::Keybinding_Evaluate_When => Some(KeybindingEvaluateWhen(RunTime.clone(), Arguments).await),
		},

		Fallback: None,
	}
}
