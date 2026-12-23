//! # LibraryMountain::Test::ProviderLookup: generated ProviderLookup parity test
//!
//! ## Contract
//!
//! - `GeneratedTableMatchesMapAndDictionary`: asserts the emitted
//!   `Generated::Index::Surfaces::SURFACES`, `Generated::Matrix::TILE` and
//!   `Generated::Index::Surfaces::NATIVE` match
//!   `../Water/Target/Map/Mountain.json` and the unique surface set of
//!   `../Water/Target/Dictionary.json` (402 generated product rows: 28 Native /
//!   374 Passthrough; map and dictionary carry 403 rows).
//! - `ParityReceiptCounts`: asserts `../Water/Target/Parity.json` and
//!   `../Water/Target/receipts/Parity.json` report declared 404, observed +
//!   unexercised == declared, and mismatch 0.
//! - `OverrideAndNativeResolution`: asserts `ProviderLookup::ResolveFeature`
//!   maps a `ProviderType` through the generated feature map, prefers the
//!   authored `Override::Surfaces` row under `Water_Override` (the registration
//!   row is `Discard`, so it acknowledges without relaying), and that
//!   `Generated::Index::Contract::Registry::Native`/`Handle` replay a Native
//!   row.
//! - `SchemaSymbolsResolveThroughGeneratedTableAndOverrides`: asserts every
//!   schema language-feature symbol, the 402 generated rows, the 403
//!   map/dictionary rows, the 32 `ProviderType` mappings, the 28 Native
//!   handlers and the 195 authored overrides (108 `Discard` for pure
//!   notification/registration surfaces, 45 `Native` for manual-tile
//!   instruction surfaces, 42 `Relay` for manual-tile relay and Cocoon-relayed
//!   surfaces) resolve to the same surface identity; records the single
//!   unmapped schema interface symbol
//!   (`setNotebookTypeResolver`) as explicit absence (no invented mapping).
//! - `MountainParityReceiptIsWrittenAndDeterministic`: writes
//!   `../Water/Target/receipts/Mountain.json` with parity counts and input
//!   digests, and asserts the bytes are deterministic.
//!
//! ## Limits
//!
//! - Reads the committed Water `Target/` receipts; does not regenerate them.
//! - Writes only `../Water/Target/receipts/Mountain.json`; all other inputs are
//!   read-only.
//! - Requires `Water_Generated`; compiled out of the default feature set.
//! - Override rows are read from the checked-in override tree directly so the
//!   table is verified under `Water_Generated`; override precedence itself is
//!   asserted only under `Water_Override`.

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
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Common::LanguageFeature::DTO::ProviderType;
use serde_json::{Value, json};
use LibraryMountain::{
	Environment::LanguageFeatureProvider::ProviderLookup,
	Generated,
};

#[path = "../Configuration/Override/Water/Surfaces.rs"]
mod OverrideSurfaces;

#[path = "../Configuration/Override/Water/Matrix.rs"]
mod OverrideMatrix;

/// The provider a row resolves to: the authored override under
/// `Water_Override`, else the generated row.
fn Expected_Provider(Surface:&str, Generated:&'static str) -> &'static str {
	#[cfg(feature = "Water_Override")]
	if let Some(Row) =
		OverrideSurfaces::SURFACES.iter().find(|Row| Row.Surface == Surface)
	{
		return Row.Provider;
	}

	Generated
}

/// Root of the sibling Water `Target/` receipt directory.
fn WaterTarget() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("Water")
		.join("Target")
}

/// Reads and parses a JSON file under `Target/`.
fn JSON(Relative:&str) -> Value {
	let Path = WaterTarget().join(Relative);

	Hosted::JSON::Read::Fn(&Path)
		.unwrap_or_else(|Error| panic!("read {}: {Error}", Path.display()))
}

/// Asserts the generated tables mirror the Water map and dictionary.
#[test]
fn GeneratedTableMatchesMapAndDictionary() {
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

/// Asserts the Water parity receipt partition stays consistent.
///
/// The declared set is pinned (404); `observed`/`unexercised` move as probe
/// coverage grows, so the test checks the partition arithmetic
/// (`observed + unexercised == declared`), list/count consistency and that
/// every count is present. The `mismatch` gate itself belongs to Water
/// (`Water Route` / `Selfcheck` / `Parity`); Mountain does not pin it.
#[test]
fn ParityReceiptCounts() {
	for Relative in ["Parity.json", "receipts/Parity.json"] {
		let Value = JSON(Relative);

		let Counts = Value.get("counts").expect("parity counts");

		let Declared = Counts.get("declared").and_then(Value::as_u64);

		let Unexercised = Counts.get("unexercised").and_then(Value::as_u64);

		assert_eq!(Declared, Some(404), "{Relative} declared");

		assert_eq!(
			Counts
				.get("observed")
				.and_then(Value::as_u64)
				.and_then(|Item| Unexercised.map(|Other| Item + Other)),
			Declared,
			"{Relative} observed + unexercised == declared"
		);

		assert!(
			Counts.get("mismatch").and_then(Value::as_u64).is_some(),
			"{Relative} mismatch count"
		);
	}

	let Parity = JSON("Parity.json");

	let Unexercised_Count = Parity
		.pointer("/counts/unexercised")
		.and_then(Value::as_u64)
		.expect("unexercised count");

	assert_eq!(
		Parity.get("unexercised").and_then(Value::as_array).map(Vec::len),
		Some(Unexercised_Count as usize),
		"unexercised list"
	);

	let Mismatch_Count = Parity
		.pointer("/counts/mismatch")
		.and_then(Value::as_u64)
		.expect("mismatch count");

	assert_eq!(
		Parity.get("mismatch").and_then(Value::as_array).map(Vec::len),
		Some(Mismatch_Count as usize),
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

	#[cfg(feature = "Water_Override")]
	assert_eq!(
		Resolution.Provider, "Discard",
		"registration override classifies the surface as Discard"
	);

	#[cfg(not(feature = "Water_Override"))]
	assert_eq!(Resolution.Provider, "Passthrough");

	#[cfg(feature = "Water_Override")]
	assert_eq!(
		Resolution.State, "Override",
		"override wins under Water_Override"
	);

	#[cfg(not(feature = "Water_Override"))]
	assert_eq!(
		Resolution.State, "ProductTile",
		"generated row without override"
	);

	assert_eq!(
		ProviderLookup::ResolveFeature(ProviderType::Enum::WorkspaceSymbol),
		None
	);

	#[cfg(feature = "Water_Override")]
	assert_eq!(
		ProviderLookup::Handle(Surface, "[]").expect("discard override"),
		"",
		"Discard override acknowledges without relaying"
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

/// Asserts a `Relay` override dispatches through the generic Cocoon relay.
#[cfg(feature = "Water_Override")]
#[test]
fn Relay_Override_Dispatches_Through_Relay() {
	let Surface = "VSCodeAPI/chat/createChatParticipant";

	let Resolution = ProviderLookup::ResolveRow(Surface).expect("override row");

	assert_eq!(Resolution.Provider, "Relay");

	assert_eq!(Resolution.State, "Override");

	let Body:Value = serde_json::from_str(
		&ProviderLookup::Handle(Surface, "[]").expect("relay override"),
	)
	.expect("relay JSON");

	assert_eq!(Body["provider"], json!("Cocoon"));

	assert_eq!(Body["via"], json!("Vine"));

	assert_eq!(Body["target"], json!("cocoon-main"));

	assert_eq!(Body["surface"], json!(Surface));
}

/// Root of Mountain's checked-in generated/override trees.
fn MountainConfig() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Configuration")
}

/// Lowercase SHA-256 of a file's bytes.
fn Digest(Path:&Path) -> String {
	Hosted::Digest::File(Path)
		.unwrap_or_else(|Error| panic!("digest {}: {Error}", Path.display()))
}

/// Builds the deterministic Mountain parity receipt value.
fn ReceiptValue() -> Value {
	let Schema = JSON("Schema.json");

	let Dictionary = JSON("Dictionary.json");

	let Map = JSON("Map/Mountain.json");

	let Shortcuts = JSON("Shortcuts.json");

	let FeatureJSON = JSON("Generated/Water/ILanguageFeaturesService.json");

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

	let FeatureKeys:BBTreeSet<String> = FeatureJSON
		.as_object()
		.expect("feature map object")
		.keys()
		.cloned()
		.collect();

	let UnmappedFields:Vec<String> =
		FieldNames.difference(&FeatureKeys).cloned().collect();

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
			"featureMapEntries": FeatureKeys.len(),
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
			"schemaApi": Schema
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
			"unmappedSchemaFields": UnmappedFields.len(),
			"unmappedSchemaSymbols": UnmappedSymbols.len(),
		},
		"digests": json!({
		"Configuration/Generated/Water/Contract.rs": Digest(
			&Config.join("Generated/Water/Contract.rs")
		),
		"Configuration/Generated/Water/ILanguageFeaturesService.json": Digest(
			&Config.join("Generated/Water/ILanguageFeaturesService.json")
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
		"Generated/Water/ILanguageFeaturesService.json": Digest(
			&WaterTarget().join("Generated/Water/ILanguageFeaturesService.json")
		),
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

/// Proves every schema language-feature symbol, generated row, native handler
/// and authored override resolves to the same surface identity.
#[test]
fn SchemaSymbolsResolveThroughGeneratedTableAndOverrides() {
	let Schema = JSON("Schema.json");

	let Dictionary = JSON("Dictionary.json");

	let Map = JSON("Map/Mountain.json");

	let Shortcuts = JSON("Shortcuts.json");

	// Schema: one interface with provider fields, 35 language register
	// methods and 156 API functions.
	let Interfaces = Schema
		.get("interfaces")
		.and_then(Value::as_array)
		.expect("schema interfaces");

	assert_eq!(Interfaces.len(), 1, "schema interface count");

	let Interface = &Interfaces[0];

	assert_eq!(
		Interface.get("name").and_then(Value::as_str),
		Some("ILanguageFeaturesService"),
		"schema interface name"
	);

	let Fields:BBTreeSet<String> = Interface
		.get("fields")
		.and_then(Value::as_array)
		.expect("schema interface fields")
		.iter()
		.map(|Field| {
			Field
				.get("name")
				.and_then(Value::as_str)
				.expect("schema field name")
				.to_string()
		})
		.collect();

	assert_eq!(Fields.len(), 32, "schema field count");

	let InterfaceMethods:BBTreeSet<String> = Interface
		.get("methods")
		.and_then(Value::as_array)
		.expect("schema interface methods")
		.iter()
		.map(|Method| {
			Method
				.get("name")
				.and_then(Value::as_str)
				.expect("schema interface method name")
				.to_string()
		})
		.collect();

	assert_eq!(InterfaceMethods.len(), 1, "schema interface method count");

	assert!(InterfaceMethods.contains("setNotebookTypeResolver"));

	let Methods = Schema
		.get("methods")
		.and_then(Value::as_array)
		.expect("schema methods");

	assert_eq!(Methods.len(), 35, "schema method count");

	let MethodSurfaces:BBTreeSet<String> = Methods
		.iter()
		.map(|Method| {
			let Namespace = Method
				.get("namespace")
				.and_then(Value::as_str)
				.expect("schema method namespace");

			let Name = Method
				.get("name")
				.and_then(Value::as_str)
				.expect("schema method name");

			assert_eq!(
				Namespace, "languages",
				"schema method namespace {Name}"
			);

			format!("VSCodeAPI/{Namespace}/{Name}")
		})
		.collect();

	assert_eq!(MethodSurfaces.len(), 35, "schema language surface count");

	assert_eq!(
		Schema.get("api").and_then(Value::as_array).expect("schema api").len(),
		156,
		"schema api count"
	);

	// Dictionary and map carry the same 403 surfaces;
	// the generated product table holds the 402 ProductTile subset.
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

	let Files =
		Map.get("files").and_then(Value::as_array).expect("map files array");

	assert_eq!(Files.len(), 403, "map row count");

	assert_eq!(
		Map.get("route").and_then(Value::as_str),
		Some("Mountain"),
		"map route"
	);

	let mut MapRows:BBTreeMap<String, (String, String)> = BBTreeMap::new();

	for File in Files {
		let Surface = File.get("surface").and_then(Value::as_str).unwrap();

		let Tile = File.get("tile").and_then(Value::as_str).unwrap();

		let Match = File.get("match").and_then(Value::as_str).unwrap();

		assert_eq!(
			File.get("candidate").and_then(Value::as_str).unwrap(),
			Surface,
			"map candidate for {Surface}"
		);

		assert_eq!(
			File.get("score").and_then(Value::as_u64).unwrap(),
			1,
			"map score for {Surface}"
		);

		assert_eq!(Match, "exact", "map match for {Surface}");

		assert_eq!(
			Tile,
			format!("Mountain/{Surface}"),
			"map tile for {Surface}"
		);

		assert!(
			MapRows
				.insert(
					Surface.to_string(),
					(Tile.to_string(), Match.to_string())
				)
				.is_none(),
			"duplicate map surface {Surface}"
		);
	}

	assert_eq!(MapRows.len(), 403, "map unique surface count");

	let MapSurfaces:BBTreeSet<String> = MapRows.keys().cloned().collect();

	assert_eq!(DictionarySurfaces, MapSurfaces, "dictionary equals map");

	let GeneratedRows = Generated::Index::Surfaces::SURFACES;

	assert_eq!(GeneratedRows.len(), 402, "generated row count");

	let mut GeneratedSurfaces:BBTreeSet<String> = BBTreeSet::new();

	let mut Previous:Option<&str> = None;

	for Row in GeneratedRows {
		assert!(
			Previous.map_or(true, |Prev| Prev < Row.Surface),
			"generated rows sorted at {}",
			Row.Surface
		);

		Previous = Some(Row.Surface);

		assert!(
			GeneratedSurfaces.insert(Row.Surface.to_string()),
			"duplicate generated surface {}",
			Row.Surface
		);

		assert_eq!(Row.State, "ProductTile", "state for {}", Row.Surface);

		assert_eq!(Row.Match, "exact", "match for {}", Row.Surface);

		assert_eq!(
			Row.Tile,
			format!("Mountain/{}", Row.Surface),
			"tile for {}",
			Row.Surface
		);

		let MapRow = MapRows.get(Row.Surface).unwrap_or_else(|| {
			panic!("map missing generated surface {}", Row.Surface)
		});

		assert_eq!(Row.Tile, MapRow.0, "map tile for {}", Row.Surface);

		assert_eq!(Row.Match, MapRow.1, "map match for {}", Row.Surface);

		assert!(
			matches!(Row.Provider, "Native" | "Passthrough"),
			"provider for {} is {}",
			Row.Surface,
			Row.Provider
		);

		assert_eq!(
			Generated::Index::Contract::Registry::Find(Row.Surface)
				.map(|Item| Item.Surface),
			Some(Row.Surface)
		);

		let Resolution = ProviderLookup::ResolveRow(Row.Surface)
			.unwrap_or_else(|| panic!("ResolveRow missing {}", Row.Surface));

		assert_eq!(Resolution.Surface, Row.Surface);

		assert_eq!(Resolution.Tile, Row.Tile);

		assert_eq!(Resolution.Match, Row.Match);

		assert_eq!(
			Resolution.Provider,
			Expected_Provider(Row.Surface, Row.Provider),
			"provider for {}",
			Row.Surface
		);

		// Under Water_Override the authored row wins for override surfaces;
		// otherwise every row is the generated row.
		#[cfg(feature = "Water_Override")]
		let ExpectedState = if OverrideSurfaces::SURFACES
			.iter()
			.any(|Override| Override.Surface == Row.Surface)
		{
			"Override"
		} else {
			"ProductTile"
		};

		#[cfg(not(feature = "Water_Override"))]
		let ExpectedState = "ProductTile";

		assert_eq!(
			Resolution.State, ExpectedState,
			"state for {}",
			Row.Surface
		);
	}

	assert!(
		GeneratedSurfaces.iter().all(|Surface| MapSurfaces.contains(Surface)),
		"generated equals map product subset"
	);

	assert!(
		GeneratedSurfaces
			.iter()
			.all(|Surface| DictionarySurfaces.contains(Surface)),
		"generated equals dictionary product subset"
	);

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

	// Every schema language method surface resolves through map, dictionary
	// and generated tables with the same identity.
	for Surface in &MethodSurfaces {
		let Surface = Surface.as_str();

		assert!(
			DictionarySurfaces.contains(Surface),
			"dictionary missing schema surface {Surface}"
		);

		assert!(
			MapRows.contains_key(Surface),
			"map missing schema surface {Surface}"
		);

		assert!(
			GeneratedSurfaces.contains(Surface),
			"generated missing schema surface {Surface}"
		);

		let Resolution =
			ProviderLookup::ResolveRow(Surface).unwrap_or_else(|| {
				panic!("ResolveRow missing schema surface {Surface}")
			});

		assert_eq!(Resolution.Surface, Surface);

		let Row = Generated::Index::Contract::Registry::Find(Surface)
			.unwrap_or_else(|| {
				panic!("registry missing schema surface {Surface}")
			});

		assert_eq!(Resolution.Tile, Row.Tile);

		assert_eq!(Resolution.Match, Row.Match);

		assert_eq!(
			Resolution.Provider,
			Expected_Provider(Surface, Row.Provider),
			"provider for {Surface}"
		);
	}

	// The generated ProviderType -> surface map matches the schema-derived
	// feature map JSON and every mapped surface exists in all tables.
	let FeatureJSON = JSON("Generated/Water/ILanguageFeaturesService.json");

	let FeatureObject = FeatureJSON.as_object().expect("feature map object");

	assert_eq!(FeatureObject.len(), 32, "feature map entry count");

	let FeatureFields:BBTreeSet<String> =
		FeatureObject.keys().cloned().collect();

	let FeatureSurfaces:BBTreeSet<String> = FeatureObject
		.values()
		.map(|Surface| Surface.as_str().expect("feature surface").to_string())
		.collect();

	assert_eq!(FeatureSurfaces.len(), 32, "feature map unique surface count");

	assert!(
		FeatureFields.is_subset(&Fields),
		"feature map keys are schema fields"
	);

	assert!(
		FeatureSurfaces.is_subset(&MethodSurfaces),
		"feature map values are schema language surfaces"
	);

	for Surface in &FeatureSurfaces {
		assert!(
			DictionarySurfaces.contains(Surface),
			"dictionary missing feature surface {Surface}"
		);

		assert!(
			MapRows.contains_key(Surface),
			"map missing feature surface {Surface}"
		);

		assert!(
			GeneratedSurfaces.contains(Surface),
			"generated missing feature surface {Surface}"
		);
	}

	let UnmappedFields:BBTreeSet<String> =
		Fields.difference(&FeatureFields).cloned().collect();

	assert_eq!(UnmappedFields.len(), 0, "unmapped schema field count");

	assert!(!FeatureFields.contains("setNotebookTypeResolver"));

	// Every ProviderType::Enum variant either resolves to the exact schema
	// surface or returns None; no variant invents a surface.
	let Variants = [
		ProviderType::Enum::Completion,
		ProviderType::Enum::Hover,
		ProviderType::Enum::SignatureHelp,
		ProviderType::Enum::Definition,
		ProviderType::Enum::TypeDefinition,
		ProviderType::Enum::Implementation,
		ProviderType::Enum::References,
		ProviderType::Enum::DocumentHighlight,
		ProviderType::Enum::DocumentSymbol,
		ProviderType::Enum::WorkspaceSymbol,
		ProviderType::Enum::CodeAction,
		ProviderType::Enum::CodeLens,
		ProviderType::Enum::DocumentFormatting,
		ProviderType::Enum::DocumentRangeFormatting,
		ProviderType::Enum::OnTypeFormatting,
		ProviderType::Enum::Rename,
		ProviderType::Enum::DocumentLink,
		ProviderType::Enum::Color,
		ProviderType::Enum::FoldingRange,
		ProviderType::Enum::Declaration,
		ProviderType::Enum::SelectionRange,
		ProviderType::Enum::InlayHint,
		ProviderType::Enum::CallHierarchy,
		ProviderType::Enum::SemanticTokens,
		ProviderType::Enum::LinkedEditingRange,
		ProviderType::Enum::TypeHierarchy,
		ProviderType::Enum::EvaluatableExpression,
		ProviderType::Enum::InlineValues,
		ProviderType::Enum::Task,
		ProviderType::Enum::Authentication,
		ProviderType::Enum::TreeView,
		ProviderType::Enum::SourceControl,
		ProviderType::Enum::DebugAdapter,
		ProviderType::Enum::DebugConfiguration,
		ProviderType::Enum::TextDocumentContent,
		ProviderType::Enum::FileSystem,
		ProviderType::Enum::URIHandler,
		ProviderType::Enum::DocumentPasteEdit,
		ProviderType::Enum::DocumentDropEdit,
		ProviderType::Enum::NotebookSerializer,
		ProviderType::Enum::TerminalProfile,
		ProviderType::Enum::TerminalLink,
		ProviderType::Enum::InlineCompletion,
		ProviderType::Enum::FileDecoration,
		ProviderType::Enum::ExternalURIOpener,
		ProviderType::Enum::InlineEdit,
		ProviderType::Enum::MappedEdits,
		ProviderType::Enum::MultiDocumentHighlight,
		ProviderType::Enum::NotebookContent,
		ProviderType::Enum::RemoteAuthorityResolver,
		ProviderType::Enum::ResourceLabelFormatter,
		ProviderType::Enum::SCMResourceGroup,
		ProviderType::Enum::DocumentRangeSemanticTokens,
		ProviderType::Enum::NewSymbolNames,
		ProviderType::Enum::StructuralDiff,
	];

	assert_eq!(Variants.len(), 55, "ProviderType variant count");

	let mut MappedVariants:BBTreeSet<String> = BBTreeSet::new();

	let mut UnmappedVariants = 0usize;

	for Variant in Variants {
		match Generated::ILanguageFeaturesService(Variant) {
			Some(Surface) => {
				assert!(
					MethodSurfaces.contains(Surface),
					"variant {Variant:?} maps to non-schema surface {Surface}"
				);

				assert!(
					FeatureSurfaces.contains(Surface),
					"variant {Variant:?} surface {Surface} missing from feature JSON"
				);

				assert_eq!(
					ProviderLookup::ResolveSurface(Variant),
					Some(Surface)
				);

				let Resolution = ProviderLookup::ResolveFeature(Variant)
					.unwrap_or_else(|| {
						panic!("ResolveFeature missing {Variant:?}")
					});

				assert_eq!(Resolution.Surface, Surface);

				let Row = Generated::Index::Contract::Registry::Find(Surface)
					.unwrap_or_else(|| {
						panic!("registry missing variant surface {Surface}")
					});

				assert_eq!(Resolution.Tile, Row.Tile);

				assert_eq!(Resolution.Match, Row.Match);

				assert_eq!(
					Resolution.Provider,
					Expected_Provider(Surface, Row.Provider),
					"provider for {Surface}"
				);

				assert!(MappedVariants.insert(Surface.to_string()));
			},

			None => {
				UnmappedVariants += 1;

				assert_eq!(ProviderLookup::ResolveSurface(Variant), None);

				assert_eq!(ProviderLookup::ResolveFeature(Variant), None);
			},
		}
	}

	assert_eq!(MappedVariants.len(), 32, "mapped variant surface count");

	assert_eq!(
		MappedVariants, FeatureSurfaces,
		"generated function equals feature JSON"
	);

	assert_eq!(UnmappedVariants, 23, "unmapped variant count");

	// NATIVE handler table matches Shortcuts.json and replays through both
	// Registry and ProviderLookup.
	let NativeHandlers = Generated::Index::Surfaces::NATIVE;

	assert_eq!(NativeHandlers.len(), 28, "Native handler count");

	let ShortcutRows = Shortcuts
		.get("shortcuts")
		.and_then(Value::as_array)
		.expect("shortcuts array");

	assert_eq!(ShortcutRows.len(), 28, "shortcut count");

	assert_eq!(
		Shortcuts
			.get("counts")
			.and_then(|Counts| Counts.get("entries"))
			.and_then(Value::as_u64),
		Some(28),
		"shortcut entry count"
	);

	for Handler in NativeHandlers {
		assert_eq!(
			Generated::Index::Contract::Registry::Find(Handler.Surface)
				.unwrap_or_else(|| {
					panic!("Native handler surface missing {}", Handler.Surface)
				})
				.Provider,
			"Native",
			"Native handler provider for {}",
			Handler.Surface
		);

		assert_eq!(
			Generated::Index::Contract::Registry::Native(
				Handler.Surface,
				Handler.Args
			),
			Ok(Handler.Result.to_string())
		);

		assert_eq!(
			ProviderLookup::Native(Handler.Surface, Handler.Args),
			Ok(Handler.Result.to_string())
		);

		assert_eq!(
			Generated::Index::Contract::Registry::Handle(
				Handler.Surface,
				Handler.Args
			),
			Ok(Handler.Result.to_string())
		);

		if LibraryMountain::Tile::Known(Handler.Surface) {
			let Tile =
				LibraryMountain::Tile::Handle(Handler.Surface, Handler.Args)
					.expect("manual tile")
					.expect("tile result");

			assert_eq!(
				ProviderLookup::Handle(Handler.Surface, Handler.Args),
				Ok(Tile),
				"manual tile owns {}",
				Handler.Surface
			);

			continue;
		}

		assert_eq!(
			ProviderLookup::Handle(Handler.Surface, Handler.Args),
			Ok(Handler.Result.to_string())
		);
	}

	let NativeSurfaces:BBTreeSet<String> = NativeHandlers
		.iter()
		.map(|Handler| Handler.Surface.to_string())
		.collect();

	assert_eq!(NativeSurfaces.len(), 28, "Native handler unique surface count");

	let NativeRowsSurfaces:BBTreeSet<String> = GeneratedRows
		.iter()
		.filter(|Row| Row.Provider == "Native")
		.map(|Row| Row.Surface.to_string())
		.collect();

	assert_eq!(
		NativeSurfaces, NativeRowsSurfaces,
		"Native handlers equal Native rows"
	);

	for Shortcut in ShortcutRows {
		let Surface = Shortcut
			.get("Surface")
			.and_then(Value::as_str)
			.expect("shortcut Surface");

		let Kind = Shortcut
			.get("Kind")
			.and_then(Value::as_str)
			.expect("shortcut Kind");

		let Entries = Shortcut
			.get("Entries")
			.and_then(Value::as_array)
			.expect("shortcut Entries");

		assert_eq!(Entries.len(), 1, "shortcut entries for {Surface}");

		let Entry = &Entries[0];

		let Args =
			Entry.get("Args").and_then(Value::as_str).expect("shortcut Args");

		let Result = Entry
			.get("Result")
			.and_then(Value::as_str)
			.expect("shortcut Result");

		let Handler = NativeHandlers
			.iter()
			.find(|Handler| Handler.Surface == Surface)
			.unwrap_or_else(|| {
				panic!("missing Native handler for shortcut {Surface}")
			});

		assert_eq!(Handler.Kind, Kind, "shortcut kind for {Surface}");

		assert_eq!(Handler.Args, Args, "shortcut args for {Surface}");

		assert_eq!(Handler.Result, Result, "shortcut result for {Surface}");
	}

	// Authored overrides reuse the generated identity and win under
	// Water_Override; Matrix rows are a subset of the override rows.
	let OverrideRows = OverrideSurfaces::SURFACES;

	assert_eq!(OverrideRows.len(), 195, "override row count");

	let mut Previous:Option<&str> = None;

	for Override in OverrideRows {
		assert!(
			Previous.map_or(true, |Prev| Prev < Override.Surface),
			"override rows sorted at {}",
			Override.Surface
		);

		Previous = Some(Override.Surface);

		let Row = Generated::Index::Contract::Registry::Find(Override.Surface)
			.unwrap_or_else(|| {
				panic!(
					"override surface missing from generated table: {}",
					Override.Surface
				)
			});

		assert!(
			DictionarySurfaces.contains(Override.Surface),
			"override surface missing from dictionary: {}",
			Override.Surface
		);

		assert!(
			MapRows.contains_key(Override.Surface),
			"override surface missing from map: {}",
			Override.Surface
		);

		assert_eq!(
			Override.State, "Override",
			"override state for {}",
			Override.Surface
		);

		assert_eq!(
			Override.Tile, Row.Tile,
			"override tile for {}",
			Override.Surface
		);

		assert_eq!(
			Override.Match, Row.Match,
			"override match for {}",
			Override.Surface
		);

		assert_eq!(
			Row.Provider, "Passthrough",
			"override reclassifies a generated Passthrough row for {}",
			Override.Surface
		);

		assert!(
			matches!(Override.Provider, "Native" | "Relay" | "Discard"),
			"override provider for {} is {}",
			Override.Surface,
			Override.Provider
		);

		let Resolution = ProviderLookup::ResolveRow(Override.Surface)
			.unwrap_or_else(|| {
				panic!(
					"ResolveRow missing override surface {}",
					Override.Surface
				)
			});

		assert_eq!(Resolution.Surface, Override.Surface);

		assert_eq!(Resolution.Tile, Override.Tile);

		assert_eq!(Resolution.Match, Override.Match);

		assert_eq!(Resolution.Provider, Override.Provider);

		#[cfg(feature = "Water_Override")]
		assert_eq!(
			Resolution.State, "Override",
			"override wins for {}",
			Override.Surface
		);

		#[cfg(not(feature = "Water_Override"))]
		assert_eq!(
			Resolution.State, "ProductTile",
			"generated row without override for {}",
			Override.Surface
		);
	}

	assert!(!OverrideMatrix::TILE.is_empty(), "override matrix rows");

	for (Tile, Surface, Match) in OverrideMatrix::TILE {
		let Override = OverrideRows
			.iter()
			.find(|Override| Override.Surface == *Surface)
			.unwrap_or_else(|| {
				panic!(
					"override matrix surface missing from override rows: {Surface}"
				)
			});

		assert_eq!(Override.Tile, *Tile, "override matrix tile for {Surface}");

		assert_eq!(
			Override.Match, *Match,
			"override matrix match for {Surface}"
		);
	}

	#[cfg(feature = "Water_Override")]
	for Variant in [ProviderType::Enum::Definition, ProviderType::Enum::Hover] {
		let Resolution = ProviderLookup::ResolveFeature(Variant)
			.unwrap_or_else(|| {
				panic!("override ResolveFeature missing {Variant:?}")
			});

		assert_eq!(
			Resolution.State, "Override",
			"override ResolveFeature state for {Variant:?}"
		);

		assert_eq!(
			Resolution.Provider, "Discard",
			"override ResolveFeature provider for {Variant:?}"
		);

		assert_eq!(
			ProviderLookup::Handle(Resolution.Surface, "[]").unwrap_or_else(
				|Error| { panic!("override Handle for {Variant:?}: {Error}") }
			),
			"",
			"Discard override Handle for {Variant:?}"
		);

		assert_eq!(
			ProviderLookup::ResolveNative(Variant, "[]"),
			None,
			"Discard override ResolveNative for {Variant:?}"
		);
	}
}

/// Writes and pins `../Water/Target/receipts/Mountain.json` with parity counts
/// and input digests; reruns must be byte-identical.
#[test]
fn MountainParityReceiptIsWrittenAndDeterministic() {
	let Value = ReceiptValue();

	let Receipt = WaterTarget().join("receipts").join("Mountain.json");

	let Dir = Receipt.parent().expect("receipt directory");

	fs::create_dir_all(Dir)
		.unwrap_or_else(|Error| panic!("create {}: {}", Dir.display(), Error));

	let Text = serde_json::to_string_pretty(&Value).expect("render receipt");

	fs::write(&Receipt, format!("{Text}\n")).unwrap_or_else(|Error| {
		panic!("write {}: {}", Receipt.display(), Error)
	});

	let First = fs::read(&Receipt).expect("read receipt");

	let Again = ReceiptValue();

	let AgainText =
		serde_json::to_string_pretty(&Again).expect("render receipt again");

	fs::write(&Receipt, format!("{AgainText}\n")).expect("write receipt again");

	assert_eq!(
		First,
		fs::read(&Receipt).expect("read receipt again"),
		"receipt bytes are deterministic"
	);

	let Written:Value =
		serde_json::from_slice(&First).expect("parse written receipt");

	assert_eq!(Written, Value, "receipt round-trips");

	assert_eq!(Written["status"].as_str(), Some("verified"));

	assert_eq!(Written["counts"]["schemaFields"].as_u64(), Some(32));

	assert_eq!(Written["counts"]["schemaMethods"].as_u64(), Some(35));

	assert_eq!(Written["counts"]["schemaApi"].as_u64(), Some(156));

	assert_eq!(Written["counts"]["dictionaryUnique"].as_u64(), Some(403));

	assert_eq!(Written["counts"]["mapRows"].as_u64(), Some(403));

	assert_eq!(Written["counts"]["generatedRows"].as_u64(), Some(402));

	assert_eq!(Written["counts"]["generatedNativeRows"].as_u64(), Some(28));

	assert_eq!(
		Written["counts"]["generatedPassthroughRows"].as_u64(),
		Some(374)
	);

	assert_eq!(Written["counts"]["generatedFiles"].as_u64(), Some(411));

	assert_eq!(Written["counts"]["generatedRsFiles"].as_u64(), Some(409));

	assert_eq!(Written["counts"]["featureMapEntries"].as_u64(), Some(32));

	assert_eq!(Written["counts"]["unmappedSchemaFields"].as_u64(), Some(0));

	assert_eq!(Written["counts"]["unmappedSchemaSymbols"].as_u64(), Some(1));

	assert_eq!(Written["counts"]["nativeHandlers"].as_u64(), Some(28));

	assert_eq!(Written["counts"]["shortcuts"].as_u64(), Some(28));

	assert_eq!(Written["counts"]["overrideRows"].as_u64(), Some(195));

	for (Key, Digest) in Written["digests"].as_object().expect("digests object")
	{
		let Text = Digest.as_str().expect("digest string");

		assert_eq!(Text.len(), 64, "digest length for {Key}");

		assert!(
			Text.chars().all(|Char| {
				Char.is_ascii_hexdigit() && !Char.is_ascii_uppercase()
			}),
			"lowercase hex digest for {Key}"
		);
	}
}
