//! # LibraryMountain::Test::TileCohort::Tiles::ShowInformationMessage_Resolves_Message_And_Items: ShowInformationMessage_Resolves_Message_And_Items

#[test]
fn Fn() {

	let Expected = json!({
		"items":["Open", "Close"],
		"message":"Saved",
		"provider":Info_Tile::Contract::PROVIDER::Const,
		"severity":Info_Tile::Contract::SEVERITY::Const,
		"success":true,
	});

	assert_eq!(
		Parsed(
			&Info_Tile::Effect::Resolve::Fn(r#"["Saved", "Open", "Close"]"#)
				.expect("array")
		),

		Expected
	);

	assert_eq!(
		Parsed(
			&Info_Tile::Effect::Resolve::Fn(
				r#"{"message":"Saved","items":["Open","Close"]}"#
			)
			.expect("object")
		),

		Expected
	);

	assert_eq!(
		Parsed(
			&Info_Tile::Effect::Resolve::Fn(r#"["Saved"]"#).expect("no items")
		),

		json!({
			"provider":Info_Tile::Contract::PROVIDER::Const,
			"severity":"info",
			"message":"Saved",
			"items":Value::Null,
			"success":true,
		})
	);

	assert_eq!(
		Parsed(
			&Info_Tile::Effect::Resolve::Fn(r#"[]"#).expect("empty message")
		),

		json!({
			"provider":Info_Tile::Contract::PROVIDER::Const,
			"severity":"info",
			"message":"",
			"items":Value::Null,
			"success":true,
		})
	);

	assert!(
		Info_Tile::Effect::Resolve::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		Info_Tile::Struct::SURFACE,

		"VSCodeAPI/window/showInformationMessage"
	);

	assert!(!Info_Tile::Contract::EVIDENCE::Const.is_empty());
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
