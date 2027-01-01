//! # LibraryMountain::Test::TileCohort::Layers::Tile_Path_Scheme_Round_Trips_Manual_Files: Tile_Path_Scheme_Round_Trips_Manual_Files

#[test]
fn Fn() {

	let Errors = LibraryMountain::Tile::Path_Errors::Fn(std::path::Path::new(
		env!("CARGO_MANIFEST_DIR"),
	));

	assert!(Errors.is_empty(), "{Errors:?}");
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
