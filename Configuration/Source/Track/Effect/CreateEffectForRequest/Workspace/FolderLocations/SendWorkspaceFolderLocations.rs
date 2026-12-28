//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Workspace::FolderLocations::SendWorkspaceFolderLocations: workspace folder-location notification

/// Builds the `IWorkspaceFolderLocationsDTO[]` payload for every workspace
/// folder and sends it to the extension host; best-effort.
pub(in super::super) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) {

	let Folders = Environment.ApplicationState.Workspace.GetWorkSpaceFolders();

	let Data:Vec<Value> = Folders
		.iter()
		.map(|Folder| {
			let URI = Folder.URI.to_string();

			json!({
				"folder": URI,
				"locations": [{ "name": Folder.Name, "uri": URI }],
			})
		})
		.collect();

	#[cfg(feature = "ReactorBestEffort")]
	{
		crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
			"cocoon-main",

			&("ExtHostWorkspace$acceptWorkspaceFolderLocations".to_string()),

			json!([Data]),
		);
	}

	#[cfg(not(feature = "ReactorBestEffort"))]
	{
		match crate::Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"ExtHostWorkspace$acceptWorkspaceFolderLocations".to_string(),

			json!([Data]),
		)
		.await
		{
			Ok(()) => {},

			Err(Error) => {
				crate::dev_log!(
					"ipc",

					"warn: [SkyEmit] Cocoon notification failed: {:?}",

					Error
				);
			},
		}
	}
}

use serde_json::{Value, json};
