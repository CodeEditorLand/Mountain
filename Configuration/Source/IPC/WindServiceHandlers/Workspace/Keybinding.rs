//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Keybinding: dispatch keybinding wire methods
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

/// Routes keybinding commands, returning `Some(result)` for handled commands
/// and `None` otherwise.
///
/// # Errors
///
/// Returns `Some(Err)` when the matched handler returns an error string.
pub(crate) async fn route(
	RunTime: Arc<ApplicationRunTime>,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "keybinding",

		Rows: {
			Store::Foundation::Vocabulary::IPC::Keybinding::Add::Const => Some(KeybindingAdd(RunTime.clone(), Arguments).await),

			Store::Foundation::Vocabulary::IPC::Keybinding::Remove::Const => Some(KeybindingRemove(RunTime.clone(), Arguments).await),

			Store::Foundation::Vocabulary::IPC::Keybinding::Lookup::Const => Some(KeybindingLookup(RunTime.clone(), Arguments).await),

			Store::Foundation::Vocabulary::IPC::Keybinding::Get_All::Const => Some(KeybindingGetAll(RunTime.clone()).await),

			Store::Foundation::Vocabulary::IPC::Keybinding::Resolve::Const => Some(KeybindingResolve(RunTime.clone(), Arguments).await),

			Store::Foundation::Vocabulary::IPC::Keybinding::Evaluate_When::Const => Some(KeybindingEvaluateWhen(RunTime.clone(), Arguments).await),
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Editor::UI::Keybinding::{
		KeybindingAdd::Fn as KeybindingAdd,
		KeybindingEvaluateWhen::Fn as KeybindingEvaluateWhen,
		KeybindingGetAll::Fn as KeybindingGetAll,
		KeybindingLookup::Fn as KeybindingLookup,
		KeybindingRemove::Fn as KeybindingRemove,
		KeybindingResolve::Fn::Fn as KeybindingResolve,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
