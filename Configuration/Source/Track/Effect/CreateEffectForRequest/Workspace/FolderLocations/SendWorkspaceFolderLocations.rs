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

	let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		"ExtHostWorkspace$acceptWorkspaceFolderLocations".to_string(),

		json!([Data]),
	)
	.await;
}

use serde_json::{Value, json};
