//! # LibraryMountain::Test::ProviderLookup::Resolution::SchemaSymbolsResolveThroughGeneratedTableAndOverrides: SchemaSymbolsResolveThroughGeneratedTableAndOverrides

/// Proves every canonical `SurfaceDescriptor` `Surface` row, `ProviderType`
/// variant and `Override` row resolves to the same generated identity through
/// `ProviderLookup`, with authored overrides winning under `Surface_Override`
/// and manual tiles winning over generated dispatch.
#[test]
fn Fn() {
	let GeneratedRows = Surface::Projection::Surfaces::Rows();

	assert!(!GeneratedRows.is_empty(), "generated surface rows");

	let mut GeneratedSurfaces: BBTreeSet<String> = BBTreeSet::new();

	let mut Previous: Option<&str> = None;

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
			matches!(
				Row.Body.Provider.as_str(),
				"Native" | "Relay" | "Discard" | "Passthrough"
			),
			"provider for {} is {}",
			Row.Body.Member.as_str(),
			Row.Body.Provider.as_str()
		);

		let Resolution = ProviderLookup::Resolution::ResolveRow::Fn(
			Row.Body.Member.as_str(),
		)
		.unwrap_or_else(|| {
			panic!("ResolveRow missing {}", Row.Body.Member.as_str())
		});

		assert_eq!(Resolution.Body.Member.as_str(), Row.Body.Member.as_str());

		assert_eq!(Resolution.Body.Tile.as_str(), Row.Body.Tile.as_str());

		assert_eq!(Resolution.Body.Match.as_str(), Row.Body.Match.as_str());

		assert_eq!(
			Resolution.Body.Provider.as_str(),
			Expected_Provider(
				Row.Body.Member.as_str(),
				Row.Body.Provider.as_str()
			),
			"provider for {}",
			Row.Body.Member.as_str()
		);

		#[cfg(feature = "Surface_Override")]
		let ExpectedState = if OverrideSurfaces::Rows().iter().any(|Override| {
			Override.Body.Member.as_str() == Row.Body.Member.as_str()
		}) {
			"Override"
		} else {
			"ProductTile"
		};

		#[cfg(not(feature = "Surface_Override"))]
		let ExpectedState = "ProductTile";

		assert_eq!(
			Resolution.Body.RowState.as_str(),
			ExpectedState,
			"state for {}",
			Row.Body.Member.as_str()
		);
	}

	// Every ProviderType::DTOProviderType variant either resolves to an
	// existing generated language surface or returns None; no variant invents a
	// surface.
	let Variants = crate::Support::Variants::Fn();

	assert!(!Variants.is_empty(), "DTOProviderType variants");

	let mut MappedVariants: BBTreeSet<String> = BBTreeSet::new();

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

				let Row =
					Surface::Projection::Contract::Registry::Find(Surface)
						.unwrap_or_else(|| {
							panic!("registry missing variant surface {Surface}")
						});

				assert_eq!(
					Resolution.Body.Tile.as_str(),
					Row.Body.Tile.as_str()
				);

				assert_eq!(
					Resolution.Body.Match.as_str(),
					Row.Body.Match.as_str()
				);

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

	assert!(!MappedVariants.is_empty(), "mapped variant surfaces");

	assert_eq!(
		UnmappedVariants,
		Variants.len() - MappedVariants.len(),
		"unmapped variant count"
	);

	assert!(
		!MappedVariants
			.iter()
			.any(|Surface| Surface.contains("setNotebookTypeResolver")),
		"setNotebookTypeResolver is an interface method, not a mapped provider"
	);

	// No SurfaceNative replay rows are fabricated: the SurfaceNative family
	// stays empty until a typed recorded-handler producer exists, and no
	// Surface row claims Provider Native without a manual tile binding it.
	assert_eq!(
		Surface::Projection::Surfaces::Native().len(),
		0,
		"no SurfaceNative replay rows are fabricated"
	);

	for &Row in GeneratedRows {
		if Row.Body.Provider.as_str() != "Native" {
			continue;
		}

		assert!(
			LibraryMountain::Tile::Registry::Known::Fn(
				Row.Body.Member.as_str()
			),
			"Native classification {} binds a manual tile",
			Row.Body.Member.as_str()
		);
	}

	// Authored overrides reuse the generated identity and win under
	// Surface_Override.
	let OverrideRows = OverrideSurfaces::Rows();

	assert!(!OverrideRows.is_empty(), "override rows");

	let mut Previous: Option<&str> = None;

	for &Override in OverrideRows {
		assert!(
			Previous.map_or(true, |Prev| Prev < Override.Body.Member.as_str()),
			"override rows sorted at {}",
			Override.Body.Member.as_str()
		);

		Previous = Some(Override.Body.Member.as_str());

		let Row = Surface::Projection::Contract::Registry::Find(
			Override.Body.Member.as_str(),
		)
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
			Override.Body.RowState.as_str(),
			"Override",
			"override state for {}",
			Override.Body.Member.as_str()
		);

		assert_eq!(
			Override.Body.Tile.as_str(),
			Row.Body.Tile.as_str(),
			"override tile for {}",
			Override.Body.Member.as_str()
		);

		assert_eq!(
			Override.Body.Match.as_str(),
			Row.Body.Match.as_str(),
			"override match for {}",
			Override.Body.Member.as_str()
		);

		assert_eq!(
			Row.Body.Provider.as_str(),
			"Passthrough",
			"override reclassifies a generated Passthrough row for {}",
			Override.Body.Member.as_str()
		);

		assert!(
			matches!(
				Override.Body.Provider.as_str(),
				"Native" | "Relay" | "Discard" | "Passthrough"
			),
			"override provider for {} is {}",
			Override.Body.Member.as_str(),
			Override.Body.Provider.as_str()
		);

		let Resolution = ProviderLookup::Resolution::ResolveRow::Fn(
			Override.Body.Member.as_str(),
		)
		.unwrap_or_else(|| {
			panic!(
				"ResolveRow missing override surface {}",
				Override.Body.Member.as_str()
			)
		});

		assert_eq!(
			Resolution.Body.Member.as_str(),
			Override.Body.Member.as_str()
		);

		assert_eq!(Resolution.Body.Tile.as_str(), Override.Body.Tile.as_str());

		assert_eq!(
			Resolution.Body.Match.as_str(),
			Override.Body.Match.as_str()
		);

		assert_eq!(
			Resolution.Body.Provider.as_str(),
			Expected_Provider(
				Override.Body.Member.as_str(),
				Row.Body.Provider.as_str()
			),
			"provider for {}",
			Override.Body.Member.as_str()
		);

		#[cfg(feature = "Surface_Override")]
		assert_eq!(
			Resolution.Body.RowState.as_str(),
			"Override",
			"override wins for {}",
			Override.Body.Member.as_str()
		);

		#[cfg(not(feature = "Surface_Override"))]
		assert_eq!(
			Resolution.Body.RowState.as_str(),
			"ProductTile",
			"generated row without override for {}",
			Override.Body.Member.as_str()
		);
	}

	// The override partition is derived: Native = manual tiles with a Resolve
	// effect, Relay = manual tiles with a Relay effect, Discard = typed
	// StockExtHost reasons, Passthrough = the one explicit host boundary.
	let (
		mut Native_Tiles,
		mut Relay_Tiles,
		mut Discard_Rows,
		mut Passthrough_Rows,
	) = (0usize, 0usize, 0usize, 0usize);

	for &Override in OverrideRows {
		match Override.Body.Provider.as_str() {
			"Native" => {
				Native_Tiles += 1;

				assert!(
					LibraryMountain::Tile::Registry::Known::Fn(
						Override.Body.Member.as_str()
					),
					"Native override {} binds a manual tile",
					Override.Body.Member.as_str()
				);
			},

			"Relay" => {
				Relay_Tiles += 1;

				assert!(
					LibraryMountain::Tile::Registry::Known::Fn(
						Override.Body.Member.as_str()
					),
					"Relay override {} binds a manual tile",
					Override.Body.Member.as_str()
				);
			},

			"Discard" => {
				Discard_Rows += 1;
			},

			"Passthrough" => {
				Passthrough_Rows += 1;
			},

			Other => panic!("unexpected override provider {Other}"),
		}
	}

	assert_eq!(Passthrough_Rows, 1, "one explicit Passthrough row");

	assert_eq!(Native_Tiles + Relay_Tiles, 51, "manual tile bindings");

	assert_eq!(Discard_Rows, 170, "typed StockExtHost Discard rows");

	assert!(Native_Tiles > 0 && Relay_Tiles > 0);

	#[cfg(feature = "Surface_Override")]
	for Variant in [
		ProviderType::DTOProviderType::Definition,
		ProviderType::DTOProviderType::Hover,
	] {
		let Resolution =
			ProviderLookup::Resolution::ResolveFeature::Fn(Variant)
				.unwrap_or_else(|| {
					panic!("override ResolveFeature missing {Variant:?}")
				});

		assert_eq!(
			Resolution.Body.RowState.as_str(),
			"Override",
			"override ResolveFeature state for {Variant:?}"
		);

		assert_eq!(
			Resolution.Body.Provider.as_str(),
			"Discard",
			"override ResolveFeature provider for {Variant:?}"
		);

		assert_eq!(
			ProviderLookup::Native::Handle::Fn(
				Resolution.Body.Member.as_str(),
				"[]"
			)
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
