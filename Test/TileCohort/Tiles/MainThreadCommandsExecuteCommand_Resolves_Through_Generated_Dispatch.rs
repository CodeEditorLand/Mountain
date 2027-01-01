//! # LibraryMountain::Test::TileCohort::Tiles::MainThreadCommandsExecuteCommand_Resolves_Through_Generated_Dispatch: MainThreadCommandsExecuteCommand_Resolves_Through_Generated_Dispatch

#[test]
fn Fn() {

	let Body = Parsed(&RPC_Tile::Resolve::Fn(r#"[]"#).expect("resolve"));

	assert_eq!(Body["outcome"], json!("Handler"));

	assert_eq!(
		Body["surface"],

		json!("ExtHostRPC/MainThreadCommandsShape/$executeCommand")
	);

	assert_eq!(
		Body["handlerSurface"],

		json!("ExtHostRPC/MainThreadCommandsShape")
	);

	assert_eq!(Body["shape"], json!("MainThreadCommandsShape"));

	assert_eq!(Body["method"], json!("$executeCommand"));

	assert_eq!(Body["dispatch"], json!(true));

	assert_eq!(
		Body["dispatchSurface"],

		json!("ExtHostRPC/MainThreadCommandsShape/$executeCommand")
	);

	assert_eq!(Body["provider"], json!("Passthrough"));

	assert!(
		RPC_Tile::Resolve::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		RPC_Tile::Struct::SURFACE,

		"ExtHostRPC/MainThreadCommandsShape/$executeCommand"
	);

	assert_eq!(
		RPC_Tile::Contract::TILE::Const,

		"Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand"
	);

	assert!(!RPC_Tile::Contract::EVIDENCE::Const.is_empty());
}

use serde_json::{Value, json};

use LibraryMountain::{
	ExtHostRPC::MainThreadCommandsShape::executeCommand as RPC_Tile,
	Surface::Projection::Contract::Surface,
	VSCodeAPI::{
		commands::{
			executeCommand as Command_Tile,
			getCommands as GetCommands_Tile,
		},
		env::isNewAppInstall as NewInstall_Tile,
		window::{
			showErrorMessage as Error_Tile,
			showInformationMessage as Info_Tile,
			showWarningMessage as Warning_Tile,
		},
		workspace::{
			applyEdit as ApplyEdit_Tile,
			getConfiguration as Config_Tile,
			saveAll as SaveAll_Tile,
		},
	},
};

use crate::{OverrideSurfaces, Support::Parsed::Fn as Parsed};
