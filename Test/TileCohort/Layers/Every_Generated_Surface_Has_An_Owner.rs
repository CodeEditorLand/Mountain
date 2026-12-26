//! # LibraryMountain::Test::TileCohort::Layers::Every_Generated_Surface_Has_An_Owner: Every_Generated_Surface_Has_An_Owner

#[test]
fn Fn() {

	let mut Count = 0usize;

	for Row in LibraryMountain::Generated::Index::Surfaces::SURFACES {
		assert!(
			(LibraryMountain::Tile::Registry::Known::Fn(Row.Surface)
				|| Row
					.Surface
					.starts_with(LibraryMountain::RPC::Family::PREFIX::Const)
				|| LibraryMountain::Relay::Handle::Fn(Row.Surface, "[]")
					.is_some())
				|| Row.Provider == "Native",

			"{} ({}) has no tile owner",

			Row.Surface,

			Row.Provider
		);

		if let Err(Error) = LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			Row.Surface,

			"[]",
		) {
			assert!(
				!Error.starts_with("Passthrough:"),

				"{} still answers Passthrough: {Error}",

				Row.Surface
			);
		}

		Count += 1;
	}

	assert_eq!(Count, 402, "generated surface rows");
}

use serde_json::{Value, json};

use LibraryMountain::{
	ExtHostRPC::MainThreadCommandsShape::executeCommand as RPC_Tile,
	Generated::Index::Contract::Surface,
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
