//! # LibraryMountain::Test::TileCohort::Layers::Relay_Tile_Serves_Passthrough_Rows_And_Leaves_Owned_Rows_Alone: Relay_Tile_Serves_Passthrough_Rows_And_Leaves_Owned_Rows_Alone

#[test]
fn Fn() {
	let Body = Parsed(
		&LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"Node/fs",

			r#"[{"a":1}]"#,
		)
		.expect("relay fallback"),
	);

	assert_eq!(Body["provider"], json!("Cocoon"));

	assert_eq!(Body["via"], json!("Vine"));

	assert_eq!(Body["target"], json!("cocoon-main"));

	assert_eq!(Body["surface"], json!("Node/fs"));

	assert_eq!(Body["args"], json!([{ "a":1 }]));

	let Applied = Parsed(
		&LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"VSCodeAPI/workspace/applyEdit",

			r#"[{"uri":"file:///a.ts","edits":[{"newText":"x"}]}]"#,
		)
		.expect("manual tile"),
	);

	assert_eq!(Applied["event"], json!("sky://editor/applyEdits"));

	assert_eq!(Applied["payload"]["uri"], json!("file:///a.ts"));

	let Node = Parsed(
		&LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"Node/fs",

			"[]",
		)
		.expect("relay fallback"),
	);

	assert_eq!(Node["surface"], json!("Node/fs"));

	assert_eq!(Node["provider"], json!("Cocoon"));

	assert!(
		LibraryMountain::Relay::Handle::Fn(
			"VSCodeAPI/debug/addBreakpoints",
			"[]"
		)
		.is_none()
	);

	// A Native effective classification is a manual tile with a Resolve
	// effect; the ProviderLookup dispatch prefers the manual tile over the
	// generic Relay fallback.
	#[cfg(feature = "Surface_Override")]
	{
		let NativeSurface = "VSCodeAPI/debug/breakpoints";

		assert_eq!(
			LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Resolution::ResolveRow::Fn(
				NativeSurface
			)
			.map(|Row| Row.Body.Provider.as_str()),

			Some("Native")
		);

		let Tile =
			LibraryMountain::Tile::Layer::Handle::Fn(NativeSurface, "[]")
				.expect("manual tile")
				.expect("tile result");

		assert_eq!(
			LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
				NativeSurface,

				"[]"
			)
			.expect("manual tile handles the Native surface"),

			Tile,

			"the manual tile keeps precedence over Relay"
		);
	}

	let Error =
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"Node/fs", "not json",
		)
		.expect_err("invalid args must refuse");

	assert!(Error.starts_with("Invalid_Args:"), "{Error}");

	let Unknown =
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"VSCodeAPI/unknown/x",

			"[]",
		)
		.expect_err("unknown surface must refuse");

	assert!(Unknown.starts_with("Unknown_Surface:"), "{Unknown}");

	assert!(!LibraryMountain::Relay::Evidence::Const.is_empty());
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
