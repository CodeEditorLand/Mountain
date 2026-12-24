//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::Test::WorkspaceWireCarriesFullWorkspaceShape: WorkspaceWireCarriesFullWorkspaceShape

/// With folders, `WorkspaceWire` emits the full `IWorkspaceData` shape and
/// the same stable identifier hash as `ApplicationState`.
#[test]
fn WorkspaceWireCarriesFullWorkspaceShape() {
	let State = crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct::default();

	let Folder = WorkSpaceFolderStateDTO::New(
		url::Url::parse("file:///work/a").unwrap(),
		"a".to_string(),
		0,
	)
	.unwrap();

	State.SetWorkSpaceFolders(vec![Folder]);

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
use serde_json::Value;
use serde_json::json;
use Vine::Client;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::IPC::SkyEmit::LogSkyEmit;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::WorkspaceWire::Fn as WorkspaceWire;
