//! # Mountain::IPC::WindServiceHandlers::Keybinding::Router
//!
//! ## What this is
//!
//! Keybinding command router: dispatches `keybinding:add`, `:remove`, `:lookup`,
//! `:getAll`, `:resolve` and `:evaluateWhen` via `Backplane::Routes!` on the
//! `"keybinding"` log channel.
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
	Backplane::Routes! {
		Match: command,

		Log: dev_log,

		Channel: "keybinding",

		Rows: {
			"keybinding:add" => Some(KeybindingAdd(RunTime.clone(), Arguments).await),

			"keybinding:remove" => Some(KeybindingRemove(RunTime.clone(), Arguments).await),

			"keybinding:lookup" => Some(KeybindingLookup(RunTime.clone(), Arguments).await),

			"keybinding:getAll" => Some(KeybindingGetAll(RunTime.clone()).await),

			"keybinding:resolve" => Some(KeybindingResolve(RunTime.clone(), Arguments).await),

			"keybinding:evaluateWhen" => Some(KeybindingEvaluateWhen(RunTime.clone(), Arguments).await),
		},

		Fallback: None,
	}
}
