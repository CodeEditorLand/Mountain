//! # LibraryMountain::Test::TileCohort::Tiles::GetCommands_Resolves_Provider_Instruction: GetCommands_Resolves_Provider_Instruction

#[test]
fn Fn() {

	assert_eq!(
		Parsed(
			&GetCommands_Tile::Effect::Resolve::Fn("[]").expect("get commands")
		),

		json!({ "provider":GetCommands_Tile::Contract::PROVIDER::Const })
	);

	assert_eq!(
		Parsed(
			&GetCommands_Tile::Effect::Resolve::Fn(r#"["ignored"]"#)
				.expect("get commands ignores args")
		),

		json!({ "provider":GetCommands_Tile::Contract::PROVIDER::Const })
	);

	assert!(
		GetCommands_Tile::Effect::Resolve::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		GetCommands_Tile::Struct::SURFACE,

		"VSCodeAPI/commands/getCommands"
	);

	assert!(!GetCommands_Tile::Contract::EVIDENCE::Const.is_empty());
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
