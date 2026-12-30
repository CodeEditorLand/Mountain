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

		assert!(
			matches!(Row.Provider, "Native" | "Passthrough"),
			"provider for {} is {}",
			Row.Surface,
			Row.Provider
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

		#[cfg(feature = "Surface_Override")]
		let ExpectedState = if OverrideSurfaces::SURFACES
			.iter()
			.any(|Override| Override.Surface == Row.Surface)
		{
			"Override"
		} else {
			"ProductTile"
		};

		#[cfg(not(feature = "Surface_Override"))]
		let ExpectedState = "ProductTile";

		assert_eq!(
			Resolution.State, ExpectedState,
			"state for {}",
			Row.Surface
		);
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

				assert_eq!(Resolution.Surface, Surface);

				let Row = Surface::Projection::Contract::Registry::Find(Surface)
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

	for Handler in NativeHandlers {
		assert_eq!(
			Surface::Projection::Contract::Registry::Find(Handler.Surface)
				.unwrap_or_else(|| {
					panic!("Native handler surface missing {}", Handler.Surface)
				})
				.Provider,
			"Native",
			"Native handler provider for {}",
			Handler.Surface
		);

		assert_eq!(
			Surface::Projection::Contract::Registry::Native(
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
			Surface::Projection::Contract::Registry::Handle(
				Handler.Surface,
				Handler.Args
			),
			Ok(Handler.Result.to_string())
		);

		assert_eq!(
			ProviderLookup::Resolution::ResolveRow::Fn(Handler.Surface)
				.map(|Row| Row.Provider),
			Some("Native")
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

	// Authored overrides reuse the generated identity and win under
	// Surface_Override.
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

		let Row = Surface::Projection::Contract::Registry::Find(Override.Surface)
			.unwrap_or_else(|| {
				panic!(
					"override surface missing from generated table: {}",
					Override.Surface
				)
			});

		assert!(
			GeneratedSurfaces.contains(Override.Surface),
			"override surface missing from generated table: {}",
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

		assert_eq!(
			Resolution.Provider,
			Expected_Provider(Override.Surface, Row.Provider),
			"provider for {}",
			Override.Surface
		);

		#[cfg(feature = "Surface_Override")]
		assert_eq!(
			Resolution.State, "Override",
			"override wins for {}",
			Override.Surface
		);

		#[cfg(not(feature = "Surface_Override"))]
		assert_eq!(
			Resolution.State, "ProductTile",
			"generated row without override for {}",
			Override.Surface
		);
	}

	#[cfg(feature = "Surface_Override")]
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
