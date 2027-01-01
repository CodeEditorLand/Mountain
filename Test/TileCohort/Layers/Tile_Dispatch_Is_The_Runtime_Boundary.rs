//! # LibraryMountain::Test::TileCohort::Layers::Tile_Dispatch_Is_The_Runtime_Boundary: Tile_Dispatch_Is_The_Runtime_Boundary

#[test]
fn Fn() {

	assert_eq!(
		LibraryMountain::Tile::Layer::Dispatch::Fn(
			"VSCodeAPI/workspace/openTextDocument",

			r#"["file:///a.ts"]"#
		)
		.expect("dispatch"),

		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"VSCodeAPI/workspace/openTextDocument",

			r#"["file:///a.ts"]"#,
		)
		.expect("registry")
	);

	let Relay = Parsed(
		&LibraryMountain::Tile::Layer::Dispatch::Fn("Node/fs", "[]")
			.expect("relay fallback"),
	);

	assert_eq!(Relay["provider"], json!("Cocoon"));

	assert_eq!(Relay["surface"], json!("Node/fs"));

	assert_eq!(
		Parsed(
			&LibraryMountain::Tile::Layer::Dispatch::Fn(
				"VSCodeAPI/workspace/applyEdit",

				r#"[{"uri":"file:///a.ts","edits":[]}]"#,
			)
			.expect("manual tile"),
		)["event"],

		json!("sky://editor/applyEdits")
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
