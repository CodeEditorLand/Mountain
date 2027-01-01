//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::Test::WorkspaceWireIdentifierPrefersConfigurationPath: WorkspaceWireIdentifierPrefersConfigurationPath

/// A workspace configuration path wins the identifier key over any number of
/// folders: `id` and `name` hash the configuration path string, `configuration`
/// carries it and `isUntitled` is false.
#[test]
fn WorkspaceWireIdentifierPrefersConfigurationPath() {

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

	let ConfigPath = std::path::PathBuf::from("/work/demo.code-workspace");

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	{
		State.SetConfigurationPath(Some(ConfigPath.clone()));

		State.SetWorkSpaceFolders(Folders);
	}

	#[cfg(feature = "ReactorWorkspaceState")]
	{
		let Runtime = tokio::runtime::Builder::new_current_thread()
			.enable_all()
			.build()
			.expect("tokio runtime");

		Runtime.block_on(async {
			State.SetConfigurationPath(Some(ConfigPath.clone())).await;

			State.SetWorkSpaceFolders(Folders).await;
		});
	}

	let Wire = WorkspaceWire(&State);

	assert_eq!(Wire["configuration"], json!("/work/demo.code-workspace"));

	assert_eq!(Wire["isUntitled"], json!(false));

	assert_eq!(Wire["folders"].as_array().unwrap().len(), 2);

	let Expected = Identifier(&ConfigPath.to_string_lossy());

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
