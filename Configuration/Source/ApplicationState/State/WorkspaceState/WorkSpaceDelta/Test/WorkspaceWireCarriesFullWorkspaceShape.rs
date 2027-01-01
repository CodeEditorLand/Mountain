//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::Test::WorkspaceWireCarriesFullWorkspaceShape: WorkspaceWireCarriesFullWorkspaceShape

/// With folders, `WorkspaceWire` emits the full `IWorkspaceData` shape and
/// the same stable identifier hash as `ApplicationState`.
#[test]
fn WorkspaceWireCarriesFullWorkspaceShape() {

	let State = crate::ApplicationState::State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow::default();

	let Folders = vec![
		WorkSpaceFolderStateDTO::New(
			url::Url::parse("file:///work/a").unwrap(),

			"a".to_string(),

			0,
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

	assert_eq!(Wire["folders"][0]["index"], json!(0));

	assert_eq!(Wire["folders"][0]["name"], json!("a"));

	assert_eq!(Wire["folders"][0]["uri"], json!("file:///work/a"));

	assert_eq!(Wire["isUntitled"], json!(true));

	assert_eq!(Wire["transient"], json!(false));

	assert_eq!(Wire["configuration"], Value::Null);

	let Identifier = Wire["id"].as_str().unwrap();

	assert_eq!(Identifier.len(), 16);

	assert!(Identifier.chars().all(|Each| Each.is_ascii_hexdigit()));

	assert_eq!(Wire["name"], json!(Identifier));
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
