//! # Mountain::Test::ProviderLookup: generated ProviderLookup parity test
//!
//! ## Contract
//!
//! - `GeneratedTableMatchesMapAndDictionary`: asserts the emitted
//!   `Generated::Index::Surfaces::SURFACES`, `Generated::Matrix::TILE` and
//!   `Generated::Index::Surfaces::NATIVE` match
//!   `../Water/Target/Map/Mountain.json` and the unique surface set of
//!   `../Water/Target/Dictionary.json` (401 rows, 28 Native).
//! - `ParityReceiptCounts`: asserts `../Water/Target/Parity.json` and
//!   `../Water/Target/receipts/Parity.json` report declared 402, observed 398,
//!   unexercised 4 and mismatch 0.
//! - `OverrideAndNativeResolution`: asserts `ProviderLookup::ResolveFeature`
//!   maps a `ProviderType` through the generated feature map, prefers the
//!   authored `Override::Surfaces` row under `Water_Override`, and that
//!   `Generated::Index::Contract::Registry::Native`/`Handle` replay a Native
//!   row.
//!
//! ## Limits
//!
//! - Reads the committed Water `Target/` receipts; does not regenerate them.
//! - Requires `Water_Generated`; compiled out of the default feature set.

#![cfg(feature = "Water_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::{
	collections::BTreeSet,
	fs,
	path::{Path, PathBuf},
};

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use Mountain::{
	Environment::LanguageFeatureProvider::ProviderLookup,
	Generated,
};

/// Root of the sibling Water `Target/` receipt directory.
fn WaterTarget() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("Water")
		.join("Target")
}

/// Reads and parses a JSON file under `Target/`.
fn Json(Relative:&str) -> Value {
	let Path = WaterTarget().join(Relative);

	let Text = fs::read_to_string(&Path)
		.unwrap_or_else(|Error| panic!("read {}: {}", Path.display(), Error));

	serde_json::from_str(&Text)
		.unwrap_or_else(|Error| panic!("parse {}: {}", Path.display(), Error))
}

/// Asserts the generated tables mirror the Water map and dictionary.
#[test]
fn GeneratedTableMatchesMapAndDictionary() {
	let Map = Json("Map/Mountain.json");

	let Files = Map
		.get("files")
		.and_then(Value::as_array)
		.expect("Map/Mountain.json files array");

	assert_eq!(Files.len(), 401, "map row count");

	let MapSurfaces:BTreeSet<String> = Files
		.iter()
		.map(|Row| {
			Row.get("surface")
				.and_then(Value::as_str)
				.expect("map surface")
				.to_string()
		})
		.collect();

	assert_eq!(MapSurfaces.len(), 401, "map unique surface count");

	let Dictionary = Json("Dictionary.json");

	let DictionarySurfaces:BTreeSet<String> = Dictionary
		.get("surfaces")
		.and_then(Value::as_array)
		.expect("dictionary surfaces array")
		.iter()
		.map(|Surface| {
			Surface.as_str().expect("dictionary surface").to_string()
		})
		.collect();

	assert_eq!(DictionarySurfaces.len(), 401, "dictionary unique count");
	assert_eq!(MapSurfaces, DictionarySurfaces, "map equals dictionary");

	let GeneratedRows = Generated::Index::Surfaces::SURFACES;

	assert_eq!(GeneratedRows.len(), 401, "generated row count");

	let GeneratedSurfaces:BTreeSet<&str> =
		GeneratedRows.iter().map(|Row| Row.Surface).collect();

	assert_eq!(GeneratedSurfaces.len(), 401, "generated unique count");
	assert_eq!(
		GeneratedSurfaces,
		MapSurfaces.iter().map(String::as_str).collect::<BTreeSet<_>>(),
		"generated equals map"
	);

	for File in Files {
		let Surface = File.get("surface").and_then(Value::as_str).unwrap();
		let Tile = File.get("tile").and_then(Value::as_str).unwrap();
		let Match = File.get("match").and_then(Value::as_str).unwrap();

		let Row = Generated::Index::Contract::Registry::Find(Surface)
			.unwrap_or_else(|| panic!("missing generated row for {Surface}"));

		assert_eq!(Row.Tile, Tile, "tile for {Surface}");
		assert_eq!(Row.Match, Match, "match for {Surface}");
		assert_eq!(Row.State, "Generated", "state for {Surface}");
	}

	assert_eq!(Generated::Matrix::TILE.len(), 401, "matrix row count");

	for (Tile, Surface, Match) in Generated::Matrix::TILE.iter() {
		let Row = Generated::Index::Contract::Registry::Find(Surface)
			.unwrap_or_else(|| panic!("matrix surface missing: {Surface}"));

		assert_eq!(Row.Tile, *Tile, "matrix tile for {Surface}");
		assert_eq!(Row.Match, *Match, "matrix match for {Surface}");
	}

	let NativeRows =
		GeneratedRows.iter().filter(|Row| Row.Provider == "Native").count();

	let PassthroughRows = GeneratedRows
		.iter()
		.filter(|Row| Row.Provider == "Passthrough")
		.count();

	assert_eq!(NativeRows, 28, "Native row count");
	assert_eq!(PassthroughRows, 373, "Passthrough row count");
	assert_eq!(
		Generated::Index::Surfaces::NATIVE.len(),
		28,
		"Native handler count"
	);

	// The FeatureSurface map resolves ProviderType variants to generated
	// surfaces present in the emitted table.
	assert_eq!(
		Generated::ILanguageFeaturesService(ProviderType::Enum::Completion),
		Some("VSCodeAPI/languages/registerCompletionItemProvider")
	);
	assert_eq!(
		Generated::ILanguageFeaturesService(ProviderType::Enum::Hover),
		Some("VSCodeAPI/languages/registerHoverProvider")
	);
	assert_eq!(
		Generated::ILanguageFeaturesService(
			ProviderType::Enum::WorkspaceSymbol
		),
		None
	);

	for Variant in [
		ProviderType::Enum::Completion,
		ProviderType::Enum::Hover,
		ProviderType::Enum::Definition,
		ProviderType::Enum::CodeAction,
		ProviderType::Enum::MultiDocumentHighlight,
	] {
		let Surface = Generated::ILanguageFeaturesService(Variant)
			.unwrap_or_else(|| panic!("unmapped variant {Variant:?}"));

		assert!(
			Generated::Index::Contract::Registry::Find(Surface).is_some(),
			"surface {Surface} missing from generated table"
		);
	}
}

/// Asserts the Water parity receipt counts stay pinned.
#[test]
fn ParityReceiptCounts() {
	for Relative in ["Parity.json", "receipts/Parity.json"] {
		let Value = Json(Relative);

		let Counts = Value.get("counts").expect("parity counts");

		assert_eq!(
			Counts.get("declared").and_then(Value::as_u64),
			Some(402),
			"{Relative} declared"
		);

		assert_eq!(
			Counts.get("observed").and_then(Value::as_u64),
			Some(398),
			"{Relative} observed"
		);

		assert_eq!(
			Counts.get("unexercised").and_then(Value::as_u64),
			Some(4),
			"{Relative} unexercised"
		);

		assert_eq!(
			Counts.get("mismatch").and_then(Value::as_u64),
			Some(0),
			"{Relative} mismatch"
		);
	}

	let Parity = Json("Parity.json");

	assert_eq!(
		Parity.get("unexercised").and_then(Value::as_array).map(Vec::len),
		Some(4),
		"unexercised list"
	);

	assert_eq!(
		Parity.get("mismatch").and_then(Value::as_array).map(Vec::len),
		Some(0),
		"mismatch list"
	);
}

/// Asserts ProviderType resolution, override-first precedence and Native
/// replay.
#[test]
fn OverrideAndNativeResolution() {
	let Surface =
		ProviderLookup::ResolveSurface(ProviderType::Enum::Definition)
			.expect("Definition surface");

	assert_eq!(Surface, "VSCodeAPI/languages/registerDefinitionProvider");

	let Resolution =
		ProviderLookup::ResolveFeature(ProviderType::Enum::Definition)
			.expect("Definition resolution");

	assert_eq!(Resolution.Surface, Surface);

	assert_eq!(
		Resolution.Tile,
		"Mountain/VSCodeAPI/languages/registerDefinitionProvider"
	);

	assert_eq!(Resolution.Provider, "Passthrough");

	#[cfg(feature = "Water_Override")]
	assert_eq!(
		Resolution.State, "Override",
		"override wins under Water_Override"
	);

	#[cfg(not(feature = "Water_Override"))]
	assert_eq!(Resolution.State, "Generated", "generated row without override");

	assert_eq!(
		ProviderLookup::ResolveFeature(ProviderType::Enum::WorkspaceSymbol),
		None
	);

	// Native rows replay their recorded handler through both the generated
	// registry and the ProviderLookup wrappers.
	let (NativeSurface, NativeArgs, NativeResult) =
		Generated::Index::Surfaces::SURFACES
			.iter()
			.find(|Row| Row.Provider == "Native")
			.and_then(|Row| {
				Generated::Index::Surfaces::NATIVE
					.iter()
					.find(|Handler| Handler.Surface == Row.Surface)
					.map(|Handler| (Row.Surface, Handler.Args, Handler.Result))
			})
			.expect("a Native row with a recorded handler");

	assert_eq!(
		Generated::Index::Contract::Registry::Native(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		ProviderLookup::Native(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		Generated::Index::Contract::Registry::Handle(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		ProviderLookup::Handle(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		ProviderLookup::ResolveRow(NativeSurface).map(|Row| Row.Provider),
		Some("Native")
	);

	// A feature-mapped language surface is not Native, so feature-level
	// Native resolution refuses without panicking.
	assert_eq!(
		ProviderLookup::ResolveNative(ProviderType::Enum::Hover, "[]"),
		None
	);
}
