//! # LibraryMountain::Environment::Transport::SourceControlManagementProvider::ExecuteResourceCommand: fn

use std::sync::{Arc, atomic::Ordering as AtomicOrdering};
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
	SourceControlManagement,
	SourceControlManagement::{
		DTO::{
			Create,
			Group,
			GroupUpdate,
			InputBox,
			Provider,
			QuickDiff,
			Resource,
			Update,
		},
		Provider::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::dev_log;

/// Dispatches a workbench resource-command execution to the extension host and
/// returns the command's result.
///
/// State machine: `Requested` (the workbench resource was opened) ->
/// `Dispatched` (`$executeResourceCommand` was sent to `cocoon-main`) ->
/// `Replied` (the ext host's command result is returned to the caller).
///
/// # Errors
///
/// Returns the IPC error when the `$executeResourceCommand` request fails or
/// times out.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:u32,

	GroupHandle:u32,

	ResourceHandle:u32,

	PreserveFocus:bool,
) -> Result<Value, Error_Common::Enum> {
	let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	let Reply = Provider
		.SendRequestToSideCar(
			"cocoon-main".to_string(),
			"$executeResourceCommand".to_string(),
			json!([ProviderHandle, GroupHandle, ResourceHandle, PreserveFocus]),
			30_000,
		)
		.await?;

	Ok(Reply)
}
