//! # LibraryMountain::Test::TileCohort::Tiles::GetConfiguration_Resolves_Key_Or_Refuses: GetConfiguration_Resolves_Key_Or_Refuses

#[test]
fn Fn() {

	let Expected = json!({
		"key":"editor.fontSize",
		"overrides":{},
		"provider":Config_Tile::Contract::PROVIDER::Const,
	});

	assert_eq!(
		Parsed(
			&Config_Tile::Effect::Resolve::Fn(r#"["editor.fontSize"]"#)
				.expect("array")
		),

		Expected
	);

	assert_eq!(
		Parsed(
			&Config_Tile::Effect::Resolve::Fn(r#"{"key":"editor.fontSize"}"#)
				.expect("object key")
		),

		Expected
	);

	assert_eq!(
		Parsed(
			&Config_Tile::Effect::Resolve::Fn(r#"{"0":"editor.fontSize"}"#)
				.expect("object index")
		),

		Expected
	);

	assert_eq!(
		Parsed(
			&Config_Tile::Effect::Resolve::Fn(r#"[]"#)
				.expect("whole configuration")
		),

		json!({
			"provider":Config_Tile::Contract::PROVIDER::Const,
			"key":Value::Null,
			"overrides":{},
		})
	);

	assert_eq!(
		Parsed(
			&Config_Tile::Effect::Resolve::Fn(r#"{}"#).expect("empty object")
		),

		json!({
			"provider":Config_Tile::Contract::PROVIDER::Const,
			"key":Value::Null,
			"overrides":{},
		})
	);

	assert_eq!(
		Config_Tile::Effect::Resolve::Fn(r#"[42]"#)
			.expect_err("non-string key"),

		"Configuration key must be a string"
	);

	assert!(
		Config_Tile::Effect::Resolve::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		Config_Tile::Struct::SURFACE,

		"VSCodeAPI/workspace/getConfiguration"
	);

	assert!(!Config_Tile::Contract::EVIDENCE::Const.is_empty());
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
