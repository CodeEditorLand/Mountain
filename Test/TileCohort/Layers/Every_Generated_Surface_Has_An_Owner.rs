//! # LibraryMountain::Test::TileCohort::Layers::Every_Generated_Surface_Has_An_Owner: Every_Generated_Surface_Has_An_Owner

#[test]
fn Fn() {

	let mut Count = 0usize;

	for &Row in LibraryMountain::Surface::Projection::Surfaces::Rows() {
		let Surface = Row.Body.Member.as_str();

		// Every row has an owner: a manual tile (Native / Relay), the RPC
		// family, the Relay passthrough fallback, or a typed Disabled decision
		// (`Discard` with a `StockExtHost:*` reason).
		let Owned = match Row.Body.Provider.as_str() {
			"Native" | "Relay" => {
				assert!(
					LibraryMountain::Tile::Registry::Known::Fn(Surface),

					"{} ({}) has a manual tile owner",

					Surface,

					Row.Body.Provider
				);

				true
			},

			"Discard" => true,

			_ => {
				LibraryMountain::Tile::Registry::Known::Fn(Surface)

					|| Surface
						.starts_with(LibraryMountain::RPC::Family::PREFIX::Const)

					|| LibraryMountain::Relay::Handle::Fn(Surface, "[]")
						.is_some()
			},
		};

		assert!(Owned, "{} ({}) has no tile owner", Surface, Row.Body.Provider);

		if let Err(Error) = LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			Surface,

			"[]",
		) {
			assert!(
				!Error.starts_with("Passthrough:"),

				"{} still answers Passthrough: {Error}",

				Surface
			);
		}

		Count += 1;
	}

	assert!(Count > 0, "generated surface rows must not be empty");

	assert_eq!(
		Count,

		LibraryMountain::Surface::Projection::Surfaces::Rows().len(),

		"every generated surface row must be visited"
	);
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
