//! # LibraryMountain::Test::ProviderLookup::Resolution::SchemaSymbolsResolveThroughGeneratedTableAndOverrides: SchemaSymbolsResolveThroughGeneratedTableAndOverrides

/// Proves every generated surface row, `ProviderType` variant, Native handler
/// and authored override resolves to the same generated identity through
/// `ProviderLookup`, with authored overrides winning under `Surface_Override`
/// and manual tiles winning over generated dispatch.
#[test]
fn Fn() {
	let GeneratedRows = Surface::Projection::Surfaces::Rows();

	assert_eq!(GeneratedRows.len(), 403, "generated row count");

	let mut GeneratedSurfaces:BBTreeSet<String> = BBTreeSet::new();

	let mut Previous:Option<&str> = None;

	for &Row in GeneratedRows {
		assert!(
			Previous.map_or(true, |Prev| Prev < Row.Body.Member.as_str()),
			"generated rows sorted at {}",
			Row.Body.Member.as_str()
		);

		Previous = Some(Row.Body.Member.as_str());

		assert!(
			GeneratedSurfaces.insert(Row.Body.Member.as_str().to_string()),
			"duplicate generated surface {}",
			Row.Body.Member.as_str()
		);

		assert!(
			matches!(Row.Body.Provider.as_str(), "Native" | "Passthrough"),
			"provider for {} is {}",
			Row.Body.Member.as_str(),
			Row.Body.Provider.as_str()
		);

		let Resolution =
			ProviderLookup::Resolution::ResolveRow::Fn(Row.Body.Member.as_str())
				.unwrap_or_else(|| {
					panic!("ResolveRow missing {}", Row.Body.Member.as_str())
				});

		assert_eq!(Resolution.Body.Member.as_str(), Row.Body.Member.as_str());

		assert_eq!(Resolution.Body.Tile.as_str(), Row.Body.Tile.as_str());

		assert_eq!(Resolution.Body.Match.as_str(), Row.Body.Match.as_str());

		assert_eq!(
			Resolution.Body.Provider.as_str(),
			Expected_Provider(Row.Body.Member.as_str(), Row.Body.Provider.as_str()),
			"provider for {}",
			Row.Body.Member.as_str()
		);

		#[cfg(feature = "Surface_Override")]
		let ExpectedState = if OverrideSurfaces::Rows()
			.iter()
			.any(|Override| Override.Body.Member.as_str() == Row.Body.Member.as_str())
		{
			"Override"
		} else {
			"ProductTile"
		};

		#[cfg(not(feature = "Surface_Override"))]
		let ExpectedState = "ProductTile";

		assert_eq!(
			Resolution.Body.RowState.as_str(), ExpectedState,
			"state for {}",
			Row.Body.Member.as_str()
		);
	}

	assert_eq!(
		GeneratedRows.iter().filter(|Row| Row.Body.Provider.as_str() == "Native").count(),
		28,
		"Native row count"
	);

	assert_eq!(
		GeneratedRows
			.iter()
			.filter(|Row| Row.Body.Provider.as_str() == "Passthrough")
			.count(),
		375,
		"Passthrough row count"
	);

	// Every ProviderType::Enum variant either resolves to an existing
	// generated language surface or returns None; no variant invents a
	// surface.
	let Variants = crate::Support::Variants::Fn();

	assert_eq!(Variants.len(), 55, "ProviderType variant count");

	let mut MappedVariants:BBTreeSet<String> = BBTreeSet::new();

	let mut UnmappedVariants = 0usize;

	for Variant in Variants.iter().copied() {
		match Generated::ILanguageFeaturesService(Variant) {
			Some(Surface) => {
				assert!(
					Surface.starts_with("VSCodeAPI/languages/"),
					"variant {Variant:?} maps to non-language surface {Surface}"
				);

				assert!(
					GeneratedSurfaces.contains(Surface),
					"variant {Variant:?} maps to missing generated surface {Surface}"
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

				assert_eq!(Resolution.Body.Member.as_str(), Surface);

				let Row = Surface::Projection::Contract::Registry::Find(Surface)
					.unwrap_or_else(|| {
						panic!("registry missing variant surface {Surface}")
					});

				assert_eq!(Resolution.Body.Tile.as_str(), Row.Body.Tile.as_str());

				assert_eq!(Resolution.Body.Match.as_str(), Row.Body.Match.as_str());

				assert_eq!(
					Resolution.Body.Provider.as_str(),
					Expected_Provider(Surface, Row.Body.Provider.as_str()),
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

				assert_eq!(
					ProviderLookup::Native::ResolveNative::Fn(Variant, "[]"),
					None
				);
			},
		}
	}

	assert_eq!(MappedVariants.len(), 32, "mapped variant surface count");

	assert_eq!(UnmappedVariants, 23, "unmapped variant count");

	assert!(
		!MappedVariants
			.iter()
			.any(|Surface| Surface.contains("setNotebookTypeResolver")),
		"setNotebookTypeResolver is an interface method, not a mapped provider"
	);

	// NATIVE handler table replays through both Registry and ProviderLookup;
	// a manual tile owns its surface before the generated handler.
	let NativeHandlers = Surface::Projection::Surfaces::Native();

	assert_eq!(NativeHandlers.len(), 28, "Native handler count");

	for &Handler in NativeHandlers {
		let Handler_Surface =
			Surface::Projection::Surfaces::Surface_Name(Handler);

		let Handler_Args = Handler.Body.Event.as_str();

		let Handler_Result = Handler.Body.Response.as_str();
		assert_eq!(
			Surface::Projection::Contract::Registry::Find(Handler_Surface)
				.unwrap_or_else(|| {
					panic!("Native handler surface missing {}", Handler_Surface)
				})
				.Body
				.Provider
				.as_str(),
			"Native",
			"Native handler provider for {}",
			Handler_Surface
		);

		assert_eq!(
			Surface::Projection::Contract::Registry::Native(
				Handler_Surface,
				Handler_Args
			),
			Ok(Handler_Result.to_string())
		);

		assert_eq!(
			ProviderLookup::Native::Native::Fn(Handler_Surface, Handler_Args),
			Ok(Handler_Result.to_string())
		);

		assert_eq!(
			Surface::Projection::Contract::Registry::Handle(
				Handler_Surface,
				Handler_Args
			),
			Ok(Handler_Result.to_string())
		);

		assert_eq!(
			ProviderLookup::Resolution::ResolveRow::Fn(Handler_Surface)
				.map(|Row| Row.Body.Provider.as_str()),
			Some("Native")
		);

		if LibraryMountain::Tile::Registry::Known::Fn(Handler_Surface) {
			let Tile = LibraryMountain::Tile::Layer::Handle::Fn(
				Handler_Surface,
				Handler_Args,
			)
			.expect("manual tile")
			.expect("tile result");

			assert_eq!(
				ProviderLookup::Native::Handle::Fn(
					Handler_Surface,
					Handler_Args
				),
				Ok(Tile),
				"manual tile owns {}",
				Handler_Surface
			);

			continue;
		}

		assert_eq!(
			ProviderLookup::Native::Handle::Fn(Handler_Surface, Handler_Args),
			Ok(Handler_Result.to_string())
		);
	}

	// Authored overrides reuse the generated identity and win under
	// Surface_Override.
	let OverrideRows = OverrideSurfaces::Rows();

	assert_eq!(OverrideRows.len(), 195, "override row count");

	let mut Previous:Option<&str> = None;

	for &Override in OverrideRows {
		assert!(
			Previous.map_or(true, |Prev| Prev < Override.Body.Member.as_str()),
			"override rows sorted at {}",
			Override.Body.Member.as_str()
		);

		Previous = Some(Override.Body.Member.as_str());

		let Row = Surface::Projection::Contract::Registry::Find(Override.Body.Member.as_str())
			.unwrap_or_else(|| {
				panic!(
					"override surface missing from generated table: {}",
					Override.Body.Member.as_str()
				)
			});

		assert!(
			GeneratedSurfaces.contains(Override.Body.Member.as_str()),
			"override surface missing from generated table: {}",
			Override.Body.Member.as_str()
		);

		assert_eq!(
			Override.Body.RowState.as_str(), "Override",
			"override state for {}",
			Override.Body.Member.as_str()
		);

		assert_eq!(
			Override.Body.Tile.as_str(), Row.Body.Tile.as_str(),
			"override tile for {}",
			Override.Body.Member.as_str()
		);

		assert_eq!(
			Override.Body.Match.as_str(), Row.Body.Match.as_str(),
			"override match for {}",
			Override.Body.Member.as_str()
		);

		assert_eq!(
			Row.Body.Provider.as_str(), "Passthrough",
			"override reclassifies a generated Passthrough row for {}",
			Override.Body.Member.as_str()
		);

		assert!(
			matches!(Override.Body.Provider.as_str(), "Native" | "Relay" | "Discard"),
			"override provider for {} is {}",
			Override.Body.Member.as_str(),
			Override.Body.Provider.as_str()
		);

		let Resolution =
			ProviderLookup::Resolution::ResolveRow::Fn(Override.Body.Member.as_str())
				.unwrap_or_else(|| {
					panic!(
						"ResolveRow missing override surface {}",
						Override.Body.Member.as_str()
					)
				});

		assert_eq!(Resolution.Body.Member.as_str(), Override.Body.Member.as_str());

		assert_eq!(Resolution.Body.Tile.as_str(), Override.Body.Tile.as_str());

		assert_eq!(Resolution.Body.Match.as_str(), Override.Body.Match.as_str());

		assert_eq!(
			Resolution.Body.Provider.as_str(),
			Expected_Provider(Override.Body.Member.as_str(), Row.Body.Provider.as_str()),
			"provider for {}",
			Override.Body.Member.as_str()
		);

		#[cfg(feature = "Surface_Override")]
		assert_eq!(
			Resolution.Body.RowState.as_str(), "Override",
			"override wins for {}",
			Override.Body.Member.as_str()
		);

		#[cfg(not(feature = "Surface_Override"))]
		assert_eq!(
			Resolution.Body.RowState.as_str(), "ProductTile",
			"generated row without override for {}",
			Override.Body.Member.as_str()
		);
	}

	#[cfg(feature = "Surface_Override")]
	for Variant in [ProviderType::DTOProviderType::Definition, ProviderType::DTOProviderType::Hover] {
		let Resolution =
			ProviderLookup::Resolution::ResolveFeature::Fn(Variant)
				.unwrap_or_else(|| {
					panic!("override ResolveFeature missing {Variant:?}")
				});

		assert_eq!(
			Resolution.Body.RowState.as_str(), "Override",
			"override ResolveFeature state for {Variant:?}"
		);

		assert_eq!(
			Resolution.Body.Provider.as_str(), "Discard",
			"override ResolveFeature provider for {Variant:?}"
		);

		assert_eq!(
			ProviderLookup::Native::Handle::Fn(Resolution.Body.Member.as_str(), "[]")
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

use bbtree::unsync::BBTreeSet;
use Common::LanguageFeature::Contract::DTO::ProviderType;
use LibraryMountain::{
	Environment::Language::LanguageFeatureProvider::ProviderLookup,
	Generated,
};

use crate::{
	OverrideSurfaces,
	Support::Expected_Provider::Fn as Expected_Provider,
};
