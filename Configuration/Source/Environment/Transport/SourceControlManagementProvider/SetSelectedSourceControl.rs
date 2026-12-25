//! # LibraryMountain::Environment::Transport::SourceControlManagementProvider::SetSelectedSourceControl: fn

/// Records the workbench-selected source-control repository and notifies the
/// extension host.
///
/// State machine: `SelectedProvider` (the workbench reports the focused
/// repository handle, or `None` when the selection is cleared) -> `Selected`
/// (stored in `ActiveSourceControlManagementProvider`; a known handle also
/// emits `SCMProviderChanged` through `SetActiveProvider`) -> `Notified`
/// (`$setSelectedSourceControl` is sent to `cocoon-main`).
///
/// # Errors
///
/// Returns the IPC error when the `$setSelectedSourceControl` notification
/// cannot be sent to the extension host. An unknown provider handle is logged
/// and still notified so a stale Mountain mirror cannot desync the ext host.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ProviderHandle:Option<u32>,
) -> Result<Value, Error_Common::Enum> {
	match ProviderHandle {
		Some(Handle) => {
			match Environment.SetActiveProvider(Handle).await {
				Ok(()) => {},

				Err(Error) => {
					dev_log!(
						"extensions",
						"warn: [SourceControlManagementProvider] Selected \
						 unknown provider handle {}: {:?}",
						Handle,
						Error
					);
				},
			}
		},

		None => {
			#[cfg(not(feature = "ReactorDiagnostics"))]
			Environment
				.ApplicationState
				.Feature
				.Markers
				.ActiveSourceControlManagementProvider
				.store(0, AtomicOrdering::Relaxed);

			#[cfg(feature = "ReactorDiagnostics")]
			Environment
				.ApplicationState
				.Feature
				.Markers
				.Handle
				.SetActiveProvider(0)
				.await;
		},
	}

	{
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),
		"$setSelectedSourceControl".to_string(),
		json!([ProviderHandle]),
	)
	.await?;

	Ok(json!({
		"phase": "Notified",
		"selected": ProviderHandle,
	}))
}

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
