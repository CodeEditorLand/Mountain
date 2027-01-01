//! # LibraryMountain::Test::TileCohort::Layers::Manual_Tile_Registry_Dispatches_Before_Generated_And_Unknown_Is_None: Manual_Tile_Registry_Dispatches_Before_Generated_And_Unknown_Is_None

#[test]
fn Fn() {

	let Tiles = LibraryMountain::Tile::Registry::Tiles::Const;

	assert!(!Tiles.is_empty());

	let mut Sorted = Tiles.to_vec();

	Sorted.sort_unstable();

	assert_eq!(Sorted, Tiles.to_vec(), "TILES must be sorted");

	let mut Unique = Tiles.to_vec();

	Unique.dedup();

	assert_eq!(Unique.len(), Tiles.len(), "TILES must be unique");

	for Surface in Tiles {
		assert!(
			LibraryMountain::Tile::Registry::Known::Fn(Surface),

			"{Surface}"
		);

		assert!(
			!LibraryMountain::Tile::Layer::Handle::Fn(Surface, r#"["x"]"#)
				.expect("manual tile")
				.expect("tile result")
				.is_empty(),

			"{Surface}"
		);
	}

	assert!(
		LibraryMountain::Tile::Layer::Handle::Fn("VSCodeAPI/unknown/x", "[]")
			.is_none()
	);

	let Out =
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"VSCodeAPI/workspace/openTextDocument",

			r#"["file:///a.ts"]"#,
		)
		.expect("manual tile dispatched");

	assert!(Out.contains("sky://window/showTextDocument"), "{Out}");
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
