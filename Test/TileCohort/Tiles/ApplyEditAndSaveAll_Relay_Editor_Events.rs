//! # LibraryMountain::Test::TileCohort::Tiles::ApplyEditAndSaveAll_Relay_Editor_Events: ApplyEditAndSaveAll_Relay_Editor_Events

#[test]
fn Fn() {

	let Applied = Parsed(
		&ApplyEdit_Tile::Effect::Relay::Fn(
			r#"[{"uri":"file:///a.ts","edits":[{"newText":"x"}]}]"#,
		)
		.expect("apply edit"),
	);

	assert_eq!(Applied["event"], json!("sky://editor/applyEdits"));

	assert_eq!(Applied["payload"]["uri"], json!("file:///a.ts"));

	assert_eq!(Applied["payload"]["edits"], json!([{ "newText":"x" }]));

	assert_eq!(
		Parsed(
			&ApplyEdit_Tile::Effect::Relay::Fn("[]").expect("empty apply edit")
		)["payload"],

		json!({ "edits":[], "uri":"" })
	);

	assert_eq!(
		Parsed(
			&ApplyEdit_Tile::Effect::Relay::Fn(
				r#"[{"uri":{"value":"file:///b.ts"},"edits":[]}]"#
			)
			.expect("nested uri")
		)["payload"]["uri"],

		json!("file:///b.ts")
	);

	let Saved = Parsed(
		&SaveAll_Tile::Effect::Relay::Fn(r#"{"includeUntitled":true}"#)
			.expect("save all"),
	);

	assert_eq!(Saved["event"], json!("sky://editor/saveAll"));

	assert_eq!(Saved["payload"], json!({ "includeUntitled":true }));

	assert_eq!(
		Parsed(
			&SaveAll_Tile::Effect::Relay::Fn("[]").expect("save all default")
		)["payload"],

		json!({ "includeUntitled":false })
	);

	assert_eq!(
		Parsed(
			&SaveAll_Tile::Effect::Relay::Fn(r#"[true]"#)
				.expect("save all positional")
		)["payload"],

		json!({ "includeUntitled":true })
	);

	assert!(
		ApplyEdit_Tile::Effect::Relay::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert!(
		SaveAll_Tile::Effect::Relay::Fn("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		ApplyEdit_Tile::Struct::SURFACE,

		"VSCodeAPI/workspace/applyEdit"
	);

	assert_eq!(SaveAll_Tile::Struct::SURFACE, "VSCodeAPI/workspace/saveAll");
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
