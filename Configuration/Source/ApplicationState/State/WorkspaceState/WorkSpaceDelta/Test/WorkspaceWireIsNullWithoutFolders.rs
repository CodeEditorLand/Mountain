//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::Test::WorkspaceWireIsNullWithoutFolders: WorkspaceWireIsNullWithoutFolders

/// No open folder sends a `null` workspace so the ext host drops its
/// workspace object.
#[test]
fn WorkspaceWireIsNullWithoutFolders() {

	assert_eq!(WorkspaceWire(&crate::ApplicationState::State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow::default()), Value::Null);
}

use Common::IPC::SkyEvent;

use serde_json::{Value, json};

use Vine::Client;

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::WorkspaceWire::Fn as WorkspaceWire,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
