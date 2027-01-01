//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::FolderToWire: FolderToWire

/// Serialisation shape matching the Cocoon-side Workspace shim. Mirrors the
/// camelCase DTO Sky already serialises for `workspaces:getFolders`, so the
/// Cocoon handler can pass the payload through to extension listeners without
/// renaming fields.
pub(crate) fn Fn(Folder:&WorkSpaceFolderStateDTO) -> serde_json::Value {

	json!({
		"index": Folder.Index,
		"name": Folder.GetDisplayName(),
		"uri": Folder.URI.to_string(),
	})
}

use Common::IPC::SkyEvent;

use serde_json::{Value, json};

use Vine::Client;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
