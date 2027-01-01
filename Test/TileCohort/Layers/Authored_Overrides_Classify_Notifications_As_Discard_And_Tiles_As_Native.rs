//! # LibraryMountain::Test::TileCohort::Layers::Authored_Overrides_Classify_Notifications_As_Discard_And_Tiles_As_Native: Authored_Overrides_Classify_Notifications_As_Discard_And_Tiles_As_Native

#[test]
fn Fn() {
	let Rows = OverrideSurfaces::Rows();

	assert!(!Rows.is_empty(), "override rows must not be empty");

	let mut Previous: Option<&str> = None;

	for &Row in Rows {
		assert!(
			Previous.map_or(true, |Prev| Prev < Row.Body.Member.as_str()),
			"override rows sorted at {}",
			Row.Body.Member.as_str()
		);

		Previous = Some(Row.Body.Member.as_str());

		assert_eq!(
			Row.Body.RowState.as_str(),
			"Override",
			"state for {}",
			Row.Body.Member.as_str()
		);

		assert_eq!(
			Row.Body.Tile.as_str(),
			format!("Mountain/{}", Row.Body.Member.as_str()),
			"tile for {}",
			Row.Body.Member.as_str()
		);

		assert_eq!(
			Row.Body.Match.as_str(),
			"exact",
			"match for {}",
			Row.Body.Member.as_str()
		);

		assert!(
			matches!(
				Row.Body.Provider.as_str(),
				"Discard" | "Native" | "Relay" | "Passthrough"
			),
			"provider for {} is {}",
			Row.Body.Member.as_str(),
			Row.Body.Provider.as_str()
		);
	}

	for Surface in [
		"VSCodeAPI/authentication/onDidChangeSessions",
		"VSCodeAPI/commands/registerCommand",
		"VSCodeAPI/languages/registerDefinitionProvider",
		"VSCodeAPI/languages/registerHoverProvider",
		"VSCodeAPI/tasks/onDidStartTask",
		"VSCodeAPI/window/onDidChangeActiveTextEditor",
		"VSCodeAPI/workspace/onWillSaveTextDocument",
	] {
		assert_eq!(
			Rows.iter()
				.find(|Row| Row.Body.Member.as_str() == Surface)
				.unwrap_or_else(|| panic!("missing override row for {Surface}"))
				.Body
				.Provider
				.as_str(),
			"Discard",
			"provider for {Surface}"
		);
	}

	for Surface in [
		"VSCodeAPI/commands/executeCommand",
		"VSCodeAPI/commands/getCommands",
		"VSCodeAPI/env/isNewAppInstall",
		"VSCodeAPI/window/showErrorMessage",
		"VSCodeAPI/window/showInformationMessage",
		"VSCodeAPI/window/showWarningMessage",
	] {
		assert_eq!(
			Rows.iter()
				.find(|Row| Row.Body.Member.as_str() == Surface)
				.unwrap_or_else(|| panic!("missing override row for {Surface}"))
				.Body
				.Provider
				.as_str(),
			"Native",
			"provider for {Surface}"
		);

		assert!(
			LibraryMountain::Tile::Registry::Known::Fn(Surface),
			"manual tile for {Surface}"
		);
	}

	for Surface in [
		"VSCodeAPI/workspace/applyEdit",
		"VSCodeAPI/workspace/openTextDocument",
		"VSCodeAPI/workspace/saveAll",
	] {
		assert_eq!(
			Rows.iter()
				.find(|Row| Row.Body.Member.as_str() == Surface)
				.unwrap_or_else(|| panic!("missing override row for {Surface}"))
				.Body
				.Provider
				.as_str(),
			"Relay",
			"provider for {Surface}"
		);

		assert!(
			LibraryMountain::Tile::Registry::Known::Fn(Surface),
			"manual tile for {Surface}"
		);
	}

	// The provider families partition the override table: every classified
	// row carries one typed provider, and no row falls through.
	let Discard = Rows
		.iter()
		.filter(|Row| Row.Body.Provider.as_str() == "Discard")
		.count();

	let Native = Rows
		.iter()
		.filter(|Row| Row.Body.Provider.as_str() == "Native")
		.count();

	let Relay =
		Rows.iter().filter(|Row| Row.Body.Provider.as_str() == "Relay").count();

	let Passthrough = Rows
		.iter()
		.filter(|Row| Row.Body.Provider.as_str() == "Passthrough")
		.count();

	assert!(Discard > 0 && Native > 0 && Relay > 0);

	assert_eq!(Discard, 170, "typed StockExtHost Discard rows");

	assert_eq!(Native + Relay, 51, "manual tile bindings");

	assert_eq!(Passthrough, 1, "one explicit host-boundary Passthrough row");

	assert_eq!(Discard + Native + Relay + Passthrough, Rows.len());

	#[cfg(feature = "Surface_Override")]
	assert_eq!(
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"VSCodeAPI/languages/registerHoverProvider",

			"[]",
		)
		.expect("discard"),

		"",

		"Discard override must acknowledge without relaying"
	);

	#[cfg(feature = "Surface_Override")]
	assert!(
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"VSCodeAPI/workspace/applyEdit",

			r#"[{"uri":"file:///a.ts","edits":[]}]"#,
		)
		.expect("manual tile")
		.contains("sky://editor/applyEdits"),

		"manual tile must win over the override table"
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
