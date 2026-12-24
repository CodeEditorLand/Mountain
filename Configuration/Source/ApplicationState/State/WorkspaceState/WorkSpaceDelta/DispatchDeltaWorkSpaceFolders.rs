//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::DispatchDeltaWorkSpaceFolders: DispatchDeltaWorkSpaceFolders

use Common::IPC::SkyEvent;
use serde_json::Value;
use serde_json::json;
use Vine::Client;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::IPC::SkyEmit::LogSkyEmit;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::FolderToWire::Fn as FolderToWire;

/// Dispatch `$deltaWorkSpaceFolders` to Cocoon. Returns immediately if both
/// arrays are empty - no point waking the sidecar for a no-op mutation.
/// Errors are logged and swallowed: the workspace state is already updated by
/// the caller, so a failed notification should not roll the mutation back. The
/// log tag `[LandFix:WsDelta]` keeps the event grep-able in dev logs and is
/// deliberately consistent with `[LandFix:WsNs]` on the Cocoon side.
pub async fn Fn(
	Added:Vec<WorkSpaceFolderStateDTO>,

	Removed:Vec<WorkSpaceFolderStateDTO>,

	Workspace:Value,
) {
	match Added.is_empty() && Removed.is_empty() {
		true => return,

		false => {},
	}

	let AddedWire:Vec<serde_json::Value> =
		Added.iter().map(FolderToWire).collect();

	let RemovedWire:Vec<serde_json::Value> =
		Removed.iter().map(FolderToWire).collect();

	dev_log!(
		"workspaces",
		"[LandFix:WsDelta] $deltaWorkSpaceFolders +{} -{} (first added={})",
		AddedWire.len(),
		RemovedWire.len(),
		Added.first().map(|F| F.URI.as_str()).unwrap_or("<none>")
	);

	match Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$deltaWorkSpaceFolders".to_string(),
		json!({
			"added": AddedWire,
			"removed": RemovedWire,
			"workspace": Workspace,
		}),
	)
	.await
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"workspaces",
				"warn: [LandFix:WsDelta] $deltaWorkSpaceFolders notification \
				 failed: {}",
				Error
			)
		},
	}
}
