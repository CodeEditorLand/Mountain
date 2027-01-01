//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::Test::WorkspaceWireIdentifierFallsBackToFirstFolderWithoutConfiguration: WorkspaceWireIdentifierFallsBackToFirstFolderWithoutConfiguration

/// Without a configuration path the identifier key is the first folder URI,
/// including a multi-root window. `GetWorkspaceScope` would be `None` there,
/// which is why `WorkspaceWire` keeps its own key selection.
#[test]
fn WorkspaceWireIdentifierFallsBackToFirstFolderWithoutConfiguration() {

	let State = crate::ApplicationState::State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow::default();

	let Folders = vec![
		WorkSpaceFolderStateDTO::New(
			url::Url::parse("file:///work/a").unwrap(),

			"a".to_string(),

			0,
		)
		.unwrap(),

		WorkSpaceFolderStateDTO::New(
			url::Url::parse("file:///work/b").unwrap(),

			"b".to_string(),

			1,
		)
		.unwrap(),
	];

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	State.SetWorkSpaceFolders(Folders);

	#[cfg(feature = "ReactorWorkspaceState")]
	{
		let Runtime = tokio::runtime::Builder::new_current_thread()
			.enable_all()
			.build()
			.expect("tokio runtime");

		Runtime.block_on(async {
			State.SetWorkSpaceFolders(Folders).await;
		});
	}

	let Wire = WorkspaceWire(&State);

	assert_eq!(Wire["configuration"], Value::Null);

	assert_eq!(Wire["isUntitled"], json!(true));

	assert_eq!(Wire["folders"].as_array().unwrap().len(), 2);

	let Expected = Identifier("file:///work/a");

	assert_eq!(Wire["id"], json!(Expected));

	assert_eq!(Wire["name"], json!(Expected));
}

fn Identifier(Key:&str) -> String {

	let mut Hasher = std::collections::hash_map::DefaultHasher::new();

	Key.hash(&mut Hasher);

	format!("{:016x}", Hasher.finish())
}

use std::hash::{Hash, Hasher};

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
