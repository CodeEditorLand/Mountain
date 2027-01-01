//! # LibraryMountain::Test::TileCohort::Layers::Tile_Evidence_Rows_Resolve_To_Real_Files_And_Lines: Tile_Evidence_Rows_Resolve_To_Real_Files_And_Lines

#[test]
fn Fn() {

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	for Surface in LibraryMountain::Tile::Registry::Tiles::Const {
		assert!(
			!LibraryMountain::Tile::Evidence::Evidence_Of::Fn(Surface)
				.is_empty(),

			"{Surface}"
		);
	}

	assert!(
		LibraryMountain::Tile::Evidence::Evidence_Of::Fn("VSCodeAPI/unknown/x")
			.is_empty()
	);

	let Errors = LibraryMountain::Tile::Evidence::Evidence_Errors::Fn(Root);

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
