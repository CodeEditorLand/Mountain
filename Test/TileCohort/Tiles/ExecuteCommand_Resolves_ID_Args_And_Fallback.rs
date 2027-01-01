//! # LibraryMountain::Test::TileCohort::Tiles::ExecuteCommand_Resolves_ID_Args_And_Fallback: ExecuteCommand_Resolves_ID_Args_And_Fallback

#[test]
fn Fn() {

	let Expected = json!({
		"args":{"path":"a.ts"},
		"command":"workbench.action.files.save",
		"fallback":{
			"method":Command_Tile::Contract::FALLBACK_METHOD::Const,
			"params":["workbench.action.files.save", {"path":"a.ts"}],
			"target":Command_Tile::Contract::FALLBACK_TARGET::Const,
			"timeoutMs":Command_Tile::Contract::FALLBACK_TIMEOUT_MS::Const,
		},
		"provider":Command_Tile::Contract::PROVIDER::Const,
	});

	assert_eq!(
		Parsed(
			&Command_Tile::Effect::Resolve::Fn(
				r#"{"command":"workbench.action.files.save","args":{"path":"a.ts"}}"#
			)
			.expect("object command")
		),

		Expected
	);

	assert_eq!(
		Parsed(
			&Command_Tile::Effect::Resolve::Fn(
				r#"{"commandID":"workbench.action.files.save","arguments":{"path":"a.ts"}}"#
			)
			.expect("object commandID")
		),

		Expected
	);

	assert_eq!(
		Parsed(
			&Command_Tile::Effect::Resolve::Fn(
				r#"["workbench.action.files.save", {"path":"a.ts"}]"#
			)
			.expect("array")
		),

		Expected
	);

	assert!(
		Command_Tile::Effect::Resolve::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		Command_Tile::Struct::SURFACE,

		"VSCodeAPI/commands/executeCommand"
	);

	assert!(!Command_Tile::Contract::EVIDENCE::Const.is_empty());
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
