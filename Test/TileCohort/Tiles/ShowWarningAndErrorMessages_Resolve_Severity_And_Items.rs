//! # LibraryMountain::Test::TileCohort::Tiles::ShowWarningAndErrorMessages_Resolve_Severity_And_Items: ShowWarningAndErrorMessages_Resolve_Severity_And_Items

#[test]
fn Fn() {

	let ExpectedWarning = json!({
		"items":["Retry", "Cancel"],
		"message":"Unsaved changes",
		"provider":Warning_Tile::Contract::PROVIDER::Const,
		"severity":Warning_Tile::Contract::SEVERITY::Const,
		"success":true,
	});

	assert_eq!(
		Parsed(
			&Warning_Tile::Effect::Resolve::Fn(
				r#"["Unsaved changes", "Retry", "Cancel"]"#
			)
			.expect("warning array")
		),

		ExpectedWarning
	);

	assert_eq!(
		Parsed(
			&Warning_Tile::Effect::Resolve::Fn(
				r#"{"message":"Unsaved changes","items":["Retry","Cancel"]}"#
			)
			.expect("warning object")
		),

		ExpectedWarning
	);

	assert_eq!(Warning_Tile::Contract::SEVERITY::Const, "warning");

	assert_eq!(
		Parsed(
			&Error_Tile::Effect::Resolve::Fn(r#"["Boom"]"#)
				.expect("error array")
		),

		json!({
			"items":Value::Null,
			"message":"Boom",
			"provider":Error_Tile::Contract::PROVIDER::Const,
			"severity":"error",
			"success":true,
		})
	);

	assert_eq!(Error_Tile::Contract::SEVERITY::Const, "error");

	assert!(
		Warning_Tile::Effect::Resolve::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert!(
		Error_Tile::Effect::Resolve::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		Warning_Tile::Struct::SURFACE,

		"VSCodeAPI/window/showWarningMessage"
	);

	assert_eq!(
		Error_Tile::Struct::SURFACE,

		"VSCodeAPI/window/showErrorMessage"
	);

	assert!(!Warning_Tile::Contract::EVIDENCE::Const.is_empty());

	assert!(!Error_Tile::Contract::EVIDENCE::Const.is_empty());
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
