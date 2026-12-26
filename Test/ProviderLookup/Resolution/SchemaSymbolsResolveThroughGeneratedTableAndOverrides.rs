//! # LibraryMountain::Test::ProviderLookup::Resolution::SchemaSymbolsResolveThroughGeneratedTableAndOverrides: SchemaSymbolsResolveThroughGeneratedTableAndOverrides

/// Proves every schema language-feature symbol, generated row, native handler
/// and authored override resolves to the same surface identity.
#[test]
fn Fn() {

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

		let Resolution =
			ProviderLookup::Resolution::ResolveRow::Fn(Row.Surface)
				.unwrap_or_else(|| {
					panic!("ResolveRow missing {}", Row.Surface)
				});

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

		let Resolution = ProviderLookup::Resolution::ResolveRow::Fn(Surface)
			.unwrap_or_else(|| {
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
					ProviderLookup::Resolution::ResolveSurface::Fn(Variant),

					Some(Surface)
				);

				let Resolution =
					ProviderLookup::Resolution::ResolveFeature::Fn(Variant)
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

				assert_eq!(
					ProviderLookup::Resolution::ResolveSurface::Fn(Variant),

					None
				);

				assert_eq!(
					ProviderLookup::Resolution::ResolveFeature::Fn(Variant),

					None
				);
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
			ProviderLookup::Native::Native::Fn(Handler.Surface, Handler.Args),

			Ok(Handler.Result.to_string())
		);

		assert_eq!(
			Generated::Index::Contract::Registry::Handle(
				Handler.Surface,

				Handler.Args
			),

			Ok(Handler.Result.to_string())
		);

		if LibraryMountain::Tile::Registry::Known::Fn(Handler.Surface) {
			let Tile = LibraryMountain::Tile::Layer::Handle::Fn(
				Handler.Surface,

				Handler.Args,
			)
			.expect("manual tile")
			.expect("tile result");

			assert_eq!(
				ProviderLookup::Native::Handle::Fn(
					Handler.Surface,

					Handler.Args
				),

				Ok(Tile),

				"manual tile owns {}",

				Handler.Surface
			);

			continue;
		}

		assert_eq!(
			ProviderLookup::Native::Handle::Fn(Handler.Surface, Handler.Args),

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

		let Resolution =
			ProviderLookup::Resolution::ResolveRow::Fn(Override.Surface)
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
		let Resolution =
			ProviderLookup::Resolution::ResolveFeature::Fn(Variant)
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
			ProviderLookup::Native::Handle::Fn(Resolution.Surface, "[]")
				.unwrap_or_else(|Error| {
					panic!("override Handle for {Variant:?}: {Error}")
				}),

			"",

			"Discard override Handle for {Variant:?}"
		);

		assert_eq!(
			ProviderLookup::Native::ResolveNative::Fn(Variant, "[]"),

			None,

			"Discard override ResolveNative for {Variant:?}"
		);
	}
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
		ReceiptValue::Fn as ReceiptValue,
		WaterTarget::Fn as WaterTarget,
	},
};
