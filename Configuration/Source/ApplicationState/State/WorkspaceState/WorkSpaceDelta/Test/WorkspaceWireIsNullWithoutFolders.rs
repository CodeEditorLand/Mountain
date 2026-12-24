//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::Test::WorkspaceWireIsNullWithoutFolders: WorkspaceWireIsNullWithoutFolders

use Common::IPC::SkyEvent;
use serde_json::Value;
use serde_json::json;
use Vine::Client;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::IPC::SkyEmit::LogSkyEmit;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::WorkspaceWire::Fn as WorkspaceWire;

/// No open folder sends a `null` workspace so the ext host drops its
/// workspace object.
#[test]
fn WorkspaceWireIsNullWithoutFolders() {
	let State = crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct::default();

	assert_eq!(WorkspaceWire(&State), Value::Null);
}
