//! # LibraryMountain::Test::TileCohort::Layers::RPC_Family_Tile_Serves_Any_Shape_Method_Surface: RPC_Family_Tile_Serves_Any_Shape_Method_Surface

#[test]
fn Fn() {

	let Body = Parsed(
		&LibraryMountain::Tile::Layer::Handle::Fn(
			"ExtHostRPC/MainThreadWorkspaceShape/$checkExists",

			r#"["file:///a.ts"]"#,
		)
		.expect("family tile")
		.expect("family result"),
	);

	assert_eq!(Body["outcome"], json!("Handler"));

	assert_eq!(
		Body["surface"],

		json!("ExtHostRPC/MainThreadWorkspaceShape/$checkExists")
	);

	assert_eq!(
		Body["handlerSurface"],

		json!("ExtHostRPC/MainThreadWorkspaceShape")
	);

	assert_eq!(Body["shape"], json!("MainThreadWorkspaceShape"));

	assert_eq!(Body["method"], json!("$checkExists"));

	let Missing = Parsed(
		&LibraryMountain::Tile::Layer::Handle::Fn(
			"ExtHostRPC/MainThreadWorkspaceShape/$missing",

			"[]",
		)
		.expect("family tile")
		.expect("family result"),
	);

	assert_eq!(Missing["outcome"], json!("Discard"));

	assert_eq!(Missing["reason"], json!("Unknown_Method"));

	let Gap = Parsed(
		&LibraryMountain::Tile::Layer::Handle::Fn(
			"ExtHostRPC/MainThreadThemingShape/$anything",

			"[]",
		)
		.expect("family tile")
		.expect("family result"),
	);

	assert_eq!(Gap["outcome"], json!("Gap"));

	assert_eq!(Gap["shape"], json!("MainThreadThemingShape"));

	let Unknown = Parsed(
		&LibraryMountain::Tile::Layer::Handle::Fn("ExtHostRPC/NotAShape", "[]")
			.expect("rpc family")
			.expect("rpc result"),
	);

	assert_eq!(Unknown["outcome"], json!("Discard"));

	assert_eq!(Unknown["reason"], json!("Unknown_Surface"));

	assert!(
		LibraryMountain::Tile::Layer::Handle::Fn("VSCodeAPI/unknown/x", "[]")
			.is_none()
	);

	let Error = LibraryMountain::Tile::Layer::Handle::Fn(
		"ExtHostRPC/MainThreadWorkspaceShape/$checkExists",

		"not json",
	)
	.expect("family tile")
	.expect_err("invalid args must refuse");

	assert!(Error.starts_with("Invalid_Args:"), "{Error}");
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
