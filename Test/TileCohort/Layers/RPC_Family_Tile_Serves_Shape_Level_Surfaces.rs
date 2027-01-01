//! # LibraryMountain::Test::TileCohort::Layers::RPC_Family_Tile_Serves_Shape_Level_Surfaces: RPC_Family_Tile_Serves_Shape_Level_Surfaces

#[test]
fn Fn() {

	let Body = Parsed(
		&LibraryMountain::Tile::Layer::Handle::Fn(
			"ExtHostRPC/MainThreadCommandsShape",

			"[]",
		)
		.expect("rpc family")
		.expect("rpc result"),
	);

	assert_eq!(Body["outcome"], json!("Handler"));

	assert_eq!(Body["surface"], json!("ExtHostRPC/MainThreadCommandsShape"));

	assert_eq!(
		Body["handlerSurface"],

		json!("ExtHostRPC/MainThreadCommandsShape")
	);

	assert_eq!(Body["shape"], json!("MainThreadCommandsShape"));

	assert_eq!(Body["provider"], json!("Passthrough"));

	let Gap = Parsed(
		&LibraryMountain::Tile::Layer::Handle::Fn(
			"ExtHostRPC/MainThreadThemingShape",

			"[]",
		)
		.expect("rpc family")
		.expect("rpc result"),
	);

	assert_eq!(Gap["outcome"], json!("Gap"));

	assert_eq!(Gap["shape"], json!("MainThreadThemingShape"));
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
