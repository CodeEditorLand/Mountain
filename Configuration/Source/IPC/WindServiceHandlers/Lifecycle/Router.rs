//! # Mountain::IPC::WindServiceHandlers::Lifecycle::Router
//!
//! ## What this is
//!
//! Lifecycle command router: dispatches `lifecycle:getPhase`, `:whenPhase`,
//! `:requestShutdown` and `:advancePhase`/`:setPhase` via
//! `Connective::Lookup!`.
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None`.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::{
		Lifecycle::LifecycleAdvancePhase::Fn as LifecycleAdvancePhase,
		UI::{
			LifecycleGetPhase::Fn as LifecycleGetPhase,
			LifecycleRequestShutdown::Fn as LifecycleRequestShutdown,
			LifecycleWhenPhase::Fn as LifecycleWhenPhase,
		},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes lifecycle commands. Returns Some(result) for handled commands,
/// None otherwise.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	ApplicationHandle:tauri::AppHandle,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Connective::Lookup! {
		Match: command,

		Rows: {
			Store::Vocabulary::IPC::Lifecycle_Get_Phase => {
				Some(LifecycleGetPhase(RunTime).await)
			},

			Store::Vocabulary::IPC::Lifecycle_When_Phase => {
				dev_log!("lifecycle", "{}", command);

				Some(LifecycleWhenPhase(RunTime, Arguments).await)
			},

			Store::Vocabulary::IPC::Lifecycle_Request_Shutdown => {
				dev_log!("lifecycle", "{}", command);

				Some(LifecycleRequestShutdown(ApplicationHandle).await)
			},

			Store::Vocabulary::IPC::Lifecycle_Advance_Phase
			| Store::Vocabulary::IPC::Lifecycle_Set_Phase => {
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
