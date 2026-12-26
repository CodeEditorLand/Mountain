//! # LibraryMountain::Test::TileCohort::Layers::Authored_Overrides_Classify_Notifications_As_Discard_And_Tiles_As_Native: Authored_Overrides_Classify_Notifications_As_Discard_And_Tiles_As_Native

#[test]
fn Fn() {

	let Rows = OverrideSurfaces::SURFACES;

	assert_eq!(Rows.len(), 195, "override row count");

	let mut Previous:Option<&str> = None;

	for Row in Rows {
		assert!(
			Previous.map_or(true, |Prev| Prev < Row.Surface),

			"override rows sorted at {}",

			Row.Surface
		);

		Previous = Some(Row.Surface);

		assert_eq!(Row.State, "Override", "state for {}", Row.Surface);

		assert_eq!(
			Row.Tile,

			format!("Mountain/{}", Row.Surface),

			"tile for {}",

			Row.Surface
		);

		assert_eq!(Row.Match, "exact", "match for {}", Row.Surface);

		assert!(
			matches!(Row.Provider, "Discard" | "Native" | "Relay"),

			"provider for {} is {}",

			Row.Surface,

			Row.Provider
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
				.find(|Row| Row.Surface == Surface)
				.unwrap_or_else(|| panic!("missing override row for {Surface}"))
				.Provider,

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
				.find(|Row| Row.Surface == Surface)
				.unwrap_or_else(|| panic!("missing override row for {Surface}"))
				.Provider,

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
				.find(|Row| Row.Surface == Surface)
				.unwrap_or_else(|| panic!("missing override row for {Surface}"))
				.Provider,

			"Relay",

			"provider for {Surface}"
		);

		assert!(
			LibraryMountain::Tile::Registry::Known::Fn(Surface),

			"manual tile for {Surface}"
		);
	}

	assert_eq!(
		Rows.iter().filter(|Row| Row.Provider == "Discard").count(),

		108
	);

	assert_eq!(Rows.iter().filter(|Row| Row.Provider == "Native").count(), 46);

	assert_eq!(Rows.iter().filter(|Row| Row.Provider == "Relay").count(), 41);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Provider == "Passthrough").count(),

		0
	);

	#[cfg(feature = "Water_Override")]
	assert_eq!(
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Native::Handle::Fn(
			"VSCodeAPI/languages/registerHoverProvider",

			"[]",
		)
		.expect("discard"),

		"",

		"Discard override must acknowledge without relaying"
	);

	#[cfg(feature = "Water_Override")]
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
