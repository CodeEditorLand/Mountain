//! # LibraryMountain::Test::ProviderLookup::Generated::GeneratedTableMatchesMapAndDictionary: GeneratedTableMatchesMapAndDictionary

use std::{
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Common::LanguageFeature::Contract::DTO::ProviderType;
use serde_json::{Value, json};
use LibraryMountain::{
	Environment::Language::LanguageFeatureProvider::ProviderLookup,
	Generated,
};
use crate::{OverrideMatrix, OverrideSurfaces};
use crate::Support::Digest::Fn as Digest;
use crate::Support::Expected_Provider::Fn as Expected_Provider;
use crate::Support::JSON::Fn as JSON;
use crate::Support::MountainConfig::Fn as MountainConfig;
use crate::Support::ReceiptValue::Fn as ReceiptValue;
use crate::Support::WaterTarget::Fn as WaterTarget;

/// Asserts the generated tables mirror the Water map and dictionary.
#[test]
fn Fn() {
	let Map = JSON("Map/Mountain.json");

	let Files = Map
		.get("files")
		.and_then(Value::as_array)
		.expect("Map/Mountain.json files array");

	assert_eq!(Files.len(), 403, "map row count");

	let MapSurfaces:BBTreeSet<String> = Files
		.iter()
		.map(|Row| {
			Row.get("surface")
				.and_then(Value::as_str)
				.expect("map surface")
				.to_string()
		})
		.collect();

	assert_eq!(MapSurfaces.len(), 403, "map unique surface count");

	let Dictionary = JSON("Dictionary.json");

	let DictionarySurfaces:BBTreeSet<String> = Dictionary
		.get("surfaces")
		.and_then(Value::as_array)
		.expect("dictionary surfaces array")
		.iter()
		.map(|Surface| {
			Surface.as_str().expect("dictionary surface").to_string()
		})
		.collect();

	assert_eq!(DictionarySurfaces.len(), 403, "dictionary unique count");
	assert_eq!(MapSurfaces, DictionarySurfaces, "map equals dictionary");

	let GeneratedRows = Generated::Index::Surfaces::SURFACES;

	assert_eq!(GeneratedRows.len(), 402, "generated row count");

	let GeneratedSurfaces:BBTreeSet<&str> =
		GeneratedRows.iter().map(|Row| Row.Surface).collect();

	assert_eq!(GeneratedSurfaces.len(), 402, "generated unique count");
	assert!(
		GeneratedSurfaces.iter().all(|Surface| MapSurfaces.contains(*Surface)),
		"generated product rows are a subset of the augmented map candidates"
	);

	for Row in GeneratedRows {
		let File = Files
			.iter()
			.find(|File| {
				File.get("surface").and_then(Value::as_str) == Some(Row.Surface)
			})
			.unwrap_or_else(|| panic!("missing map row for {}", Row.Surface));

		let Tile = File.get("tile").and_then(Value::as_str).unwrap();
		let Match = File.get("match").and_then(Value::as_str).unwrap();

		let RegistryRow =
			Generated::Index::Contract::Registry::Find(Row.Surface)
				.unwrap_or_else(|| {
					panic!("missing generated row for {}", Row.Surface)
				});

		assert_eq!(RegistryRow.Tile, Tile, "tile for {}", Row.Surface);
		assert_eq!(RegistryRow.Match, Match, "match for {}", Row.Surface);
		assert_eq!(
			RegistryRow.State, "ProductTile",
			"state for {}",
			Row.Surface
		);
	}

	assert_eq!(Generated::Matrix::TILE.len(), 402, "matrix row count");

	for (Tile, Surface, Match) in Generated::Matrix::TILE.iter() {
		let Row = Generated::Index::Contract::Registry::Find(Surface)
			.unwrap_or_else(|| panic!("matrix surface missing: {Surface}"));

		assert_eq!(Row.Tile, *Tile, "matrix tile for {Surface}");
		assert_eq!(Row.Match, *Match, "matrix match for {Surface}");
	}

	assert_eq!(
		GeneratedRows.iter().filter(|Row| Row.Provider == "Native").count(),
		28,
		"Native row count"
	);
	assert_eq!(
		GeneratedRows
			.iter()
			.filter(|Row| Row.Provider == "Passthrough")
			.count(),
		374,
		"Passthrough row count"
	);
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
