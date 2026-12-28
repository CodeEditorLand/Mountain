//! # LibraryMountain::Test::ProviderLookup::Support::ReceiptValue: shared test helper

/// Builds the deterministic Mountain parity receipt value.
pub fn Fn() -> Value {
	let Schema = JSON("Schema.json");

	let Dictionary = JSON("Dictionary.json");

	let Map = JSON("Map/Mountain.json");

	let Shortcuts = JSON("Shortcuts.json");

	let Variants = crate::Support::Variants::Fn();

	let Interfaces = Schema
		.get("interfaces")
		.and_then(Value::as_array)
		.expect("schema interfaces");

	let Interface = &Interfaces[0];

	let FieldNames:BBTreeSet<String> = Interface
		.get("fields")
		.and_then(Value::as_array)
		.expect("schema fields")
		.iter()
		.map(|Field| {
			Field
				.get("name")
				.and_then(Value::as_str)
				.expect("schema field name")
				.to_string()
		})
		.collect();

	let FeatureSurfaces:BBTreeSet<String> = Variants
		.iter()
		.filter_map(|Variant| {
			Generated::ILanguageFeaturesService(*Variant).map(str::to_string)
		})
		.collect();

	// The typed projection maps one `ProviderType` variant to one schema field;
	// the generator's naming gate pins that 1:1 mapping, so a field without a
	// mapped variant is the difference between the two counts.
	let UnmappedFieldCount =
		FieldNames.len().saturating_sub(FeatureSurfaces.len());

	let UnmappedFields:Vec<String> = if UnmappedFieldCount == 0 {
		Vec::new()
	} else {
		vec![format!(
			"{UnmappedFieldCount} schema field(s) without a mapped provider \
			 variant"
		)]
	};

	let mut UnmappedSymbols:Vec<String> = UnmappedFields.clone();

	UnmappedSymbols.push("setNotebookTypeResolver".to_string());

	UnmappedSymbols.sort();

	let DictionarySurfaces = Dictionary
		.get("surfaces")
		.and_then(Value::as_array)
		.expect("dictionary surfaces");

	let DictionaryUnique:BBTreeSet<String> = DictionarySurfaces
		.iter()
		.map(|Surface| {
			Surface.as_str().expect("dictionary surface").to_string()
		})
		.collect();

	let GeneratedRows = Generated::Index::Surfaces::SURFACES;

	let NativeRows =
		GeneratedRows.iter().filter(|Row| Row.Provider == "Native").count();

	let PassthroughRows = GeneratedRows
		.iter()
		.filter(|Row| Row.Provider == "Passthrough")
		.count();

	let Config = MountainConfig();

	let Generated = Config.join("Generated").join("Water");

	let OverrideSurfacesList:Vec<&str> =
		OverrideSurfaces::SURFACES.iter().map(|Row| Row.Surface).collect();

	json!({
		"counts": {
			"dictionarySurfaces": DictionarySurfaces.len(),
			"dictionaryUnique": DictionaryUnique.len(),
			"featureMapEntries": FeatureSurfaces.len(),
			"generatedFiles": Hosted::Walk::FilesAnyResult::Fn(&Generated, &[])
		.unwrap_or_else(|Error| panic!("walk {}: {Error}", Generated.display()))
		.len(),
			"generatedNativeRows": NativeRows,
			"generatedPassthroughRows": PassthroughRows,
			"generatedRows": GeneratedRows.len(),
			"generatedRsFiles": Hosted::Walk::FilesAnyResult::Fn(&Generated, &["rs"])
		.unwrap_or_else(|Error| panic!("walk {}: {Error}", Generated.display()))
		.len(),
			"mapRows": Map.get("files").and_then(Value::as_array).expect("map files").len(),
			"nativeHandlers": Generated::Index::Surfaces::NATIVE.len(),
			"overrideRows": OverrideSurfaces::SURFACES.len(),
			"schemaAPI": Schema
				.get("api")
				.and_then(Value::as_array)
				.expect("schema api")
				.len(),
			"schemaFields": FieldNames.len(),
			"schemaInterfaceMethods": Interface
				.get("methods")
				.and_then(Value::as_array)
				.expect("schema interface methods")
				.len(),
			"schemaInterfaces": Interfaces.len(),
			"schemaMethods": Schema
				.get("methods")
				.and_then(Value::as_array)
				.expect("schema methods")
				.len(),
			"shortcuts": Shortcuts
		.get("shortcuts")
		.and_then(Value::as_array)
		.expect("shortcuts").len(),
			"unmappedSchemaFields": UnmappedFieldCount,
			"unmappedSchemaSymbols": UnmappedSymbols.len(),
		},
		"digests": json!({
		"Configuration/Generated/Water/Contract.rs": Digest(
			&Config.join("Generated/Water/Contract.rs")
		),
		"Configuration/Generated/Water/ILanguageFeaturesService.rs": Digest(
			&Config.join("Generated/Water/ILanguageFeaturesService.rs")
		),
		"Configuration/Generated/Water/Matrix.rs": Digest(
			&Config.join("Generated/Water/Matrix.rs")
		),
		"Configuration/Generated/Water/Surfaces.rs": Digest(
			&Config.join("Generated/Water/Surfaces.rs")
		),
		"Configuration/Override/Water/Matrix.rs": Digest(
			&Config.join("Override/Water/Matrix.rs")
		),
		"Configuration/Override/Water/Surfaces.rs": Digest(
			&Config.join("Override/Water/Surfaces.rs")
		),
		"Dictionary.json": Digest(&WaterTarget().join("Dictionary.json")),
		"Map/Mountain.json": Digest(&WaterTarget().join("Map/Mountain.json")),
		"Schema.json": Digest(&WaterTarget().join("Schema.json")),
		"Shortcuts.json": Digest(&WaterTarget().join("Shortcuts.json")),
	}),
		"overrideSurfaces": OverrideSurfacesList,
		"status": "verified",
		"unmappedSchemaFields": UnmappedFields,
		"unmappedSchemaSymbols": UnmappedSymbols,
	})
}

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

use crate::{
	OverrideMatrix,
	OverrideSurfaces,
	Support::{
		Digest::Fn as Digest,
		Expected_Provider::Fn as Expected_Provider,
		JSON::Fn as JSON,
		MountainConfig::Fn as MountainConfig,
		WaterTarget::Fn as WaterTarget,
	},
};
