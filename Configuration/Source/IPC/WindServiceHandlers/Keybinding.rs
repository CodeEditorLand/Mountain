//! # Mountain::IPC::WindServiceHandlers::Keybinding
//!
//! ## What this is
//!
//! Keybinding command router: dispatches `keybinding:add`, `:remove`,
//! `:lookup`, `:getAll`, `:resolve` and `:evaluateWhen` via
//! `Connective::Routes!` on the `"keybinding"` log channel.
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None`.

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

/// Routes keybinding commands. Returns Some(result) for handled commands,
/// None otherwise.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Connective::Routes! {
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
