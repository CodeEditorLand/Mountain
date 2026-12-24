//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::WorkspaceWire: WorkspaceWire

use Common::IPC::SkyEvent;
use serde_json::Value;
use serde_json::json;
use Vine::Client;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::IPC::SkyEmit::LogSkyEmit;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::FolderToWire::Fn as FolderToWire;

/// Builds the full vanilla `IWorkspaceData` shape for the current workspace
/// state: `{ id, name, configuration, folders, isUntitled, transient }`.
/// Mirrors `InitializationData::ExtensionHost::ConstructExtensionHostInitializationData::Fn`
/// (same identifier hash and folder wire shape) so the extension host's
/// workspace object stays stable across folder deltas.
pub(super) fn Fn(
	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct,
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
	let Identifier = {
		use std::hash::{Hash, Hasher};

		let mut Hasher = std::collections::hash_map::DefaultHasher::new();

		Key.hash(&mut Hasher);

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
