//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Lifecycle::Router: dispatch lifecycle wire methods
//!
//! ## Contract
//!
//! - `route(RunTime, ApplicationHandle, command, Arguments) ->
//!   Option<Result<Value, String>>`: dispatches `lifecycle:getPhase`,
//!   `lifecycle:whenPhase`, `lifecycle:requestShutdown`,
//!   `lifecycle:advancePhase` and `lifecycle:setPhase` via
//!   `Compositional::Lookup!`.
//! - Refuses any other command by returning `None` so the caller's chain
//!   continues (mechanism: macro `Fallback`).
//!
//! ## Limits
//!
//! - `lifecycle:getPhase` is not logged; the other arms log the command.
//! - Dispatch matches the exact wire string; there is no prefix or alias
//!   matching.

/// Routes lifecycle commands, returning `Some(result)` for handled commands
/// and `None` otherwise.
///
/// # Errors
///
/// Returns `Some(Err)` when the matched handler returns an error string.
pub(crate) async fn route(
	RunTime: Arc<ApplicationRunTime>,

	ApplicationHandle: tauri::AppHandle,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			Store::Foundation::Vocabulary::IPC::Lifecycle::Get_Phase::Const => {
				Some(LifecycleGetPhase(RunTime).await)
			},

			Store::Foundation::Vocabulary::IPC::Lifecycle::When_Phase::Const => {
				dev_log!("lifecycle", "{}", command);

				Some(LifecycleWhenPhase(RunTime, Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Lifecycle::Request_Shutdown::Const => {
				dev_log!("lifecycle", "{}", command);

				Some(LifecycleRequestShutdown(ApplicationHandle).await)
			},

			Store::Foundation::Vocabulary::IPC::Lifecycle::Advance_Phase::Const
			| Store::Foundation::Vocabulary::IPC::Lifecycle::Set_Phase::Const => {
				dev_log!("lifecycle", "{}", command);

				Some(
					LifecycleAdvancePhase(RunTime, ApplicationHandle, Arguments)
						.await,
				)
			},
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::{
		Editor::UI::Lifecycle::{
			LifecycleGetPhase::Fn as LifecycleGetPhase,
			LifecycleRequestShutdown::Fn as LifecycleRequestShutdown,
			LifecycleWhenPhase::Fn as LifecycleWhenPhase,
		},
		Workspace::Lifecycle::LifecycleAdvancePhase::Fn as LifecycleAdvancePhase,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
