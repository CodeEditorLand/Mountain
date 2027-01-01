//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::WorkspaceWire: WorkspaceWire

/// Builds the full vanilla `IWorkspaceData` shape for the current workspace
/// state: `{ id, name, configuration, folders, isUntitled, transient }`.
/// Mirrors `InitializationData::ExtensionHost::ConstructExtensionHostInitializationData::Fn`
/// (same identifier hash and folder wire shape) so the extension host's
/// workspace object stays stable across folder deltas.
pub(crate) fn Fn(
	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow,
) -> Value {

	let Folders = State.GetWorkSpaceFolders();

	if Folders.is_empty() {
		return Value::Null;
	}

	let ConfigurationPath = State.GetConfigurationPath();

	let HasConfiguration = ConfigurationPath.is_some();

	let Key = match ConfigurationPath.clone() {
		Some(Path) => Path.to_string_lossy().into_owned(),

		None => {
			Folders
				.first()
				.map(|Folder| Folder.URI.to_string())
				.unwrap_or_else(|| "NO_WORKSPACE".to_string())
		},
	};

	// Same stable identifier as `ApplicationState::GetWorkSpaceIdentifier`:
	// the configuration path when present, else the first folder URI.
	// Deliberately not `GetWorkspaceScope`: a multi-root window without a
	// workspace file has no scope there, while this identifier still falls
	// back to the first folder URI so it stays stable.
	let Identifier = {
		let mut Hasher = std::collections::hash_map::DefaultHasher::new();

		Key.hash(&mut Hasher);

		use std::hash::{Hash, Hasher};

		format!("{:016x}", Hasher.finish())
	};

	let FoldersWire:Vec<Value> = Folders.iter().map(FolderToWire).collect();

	json!({
		"configuration": ConfigurationPath.map(|Path| Path.to_string_lossy().into_owned()),
		"folders": FoldersWire,
		"id": Identifier,
		"isUntitled": !HasConfiguration,
		"name": Identifier,
		"transient": false,
	})
}

use Common::IPC::SkyEvent;

use serde_json::{Value, json};

use Vine::Client;

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::FolderToWire::Fn as FolderToWire,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
