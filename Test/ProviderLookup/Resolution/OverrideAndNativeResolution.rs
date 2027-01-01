//! # LibraryMountain::Test::ProviderLookup::Resolution::OverrideAndNativeResolution: OverrideAndNativeResolution

/// Asserts ProviderType resolution, override-first precedence and the Native
/// effective classification of a manual-tile surface.
#[test]
fn Fn() {
	let Surface = ProviderLookup::Resolution::ResolveSurface::Fn(
		ProviderType::DTOProviderType::Definition,
	)
	.expect("Definition surface");

	assert_eq!(Surface, "VSCodeAPI/languages/registerDefinitionProvider");

	let Resolution = ProviderLookup::Resolution::ResolveFeature::Fn(
		ProviderType::DTOProviderType::Definition,
	)
	.expect("Definition resolution");

	assert_eq!(Resolution.Body.Member.as_str(), Surface);

	assert_eq!(
		Resolution.Body.Tile.as_str(),
		"Mountain/VSCodeAPI/languages/registerDefinitionProvider"
	);

	#[cfg(feature = "Surface_Override")]
	assert_eq!(
		Resolution.Body.Provider.as_str(),
		"Discard",
		"registration override classifies the surface as Discard"
	);

	#[cfg(not(feature = "Surface_Override"))]
	assert_eq!(Resolution.Body.Provider.as_str(), "Passthrough");

	#[cfg(feature = "Surface_Override")]
	assert_eq!(
		Resolution.Body.RowState.as_str(),
		"Override",
		"override wins under Surface_Override"
	);

	#[cfg(not(feature = "Surface_Override"))]
	assert_eq!(
		Resolution.Body.RowState.as_str(),
		"ProductTile",
		"generated row without override"
	);

	assert_eq!(
		ProviderLookup::Resolution::ResolveFeature::Fn(
			ProviderType::DTOProviderType::WorkspaceSymbol
		),
		None
	);

	// A Native effective classification is a manual Mountain tile with a
	// Resolve effect bound to the VSCodeAPI member; no SurfaceNative replay
	// row is fabricated.
	#[cfg(feature = "Surface_Override")]
	{
		let NativeSurface = "VSCodeAPI/commands/executeCommand";

		assert_eq!(
			ProviderLookup::Resolution::ResolveRow::Fn(NativeSurface)
				.map(|Row| Row.Body.Provider.as_str()),
			Some("Native")
		);

		assert!(
			LibraryMountain::Tile::Registry::Known::Fn(NativeSurface),
			"Native classification is bound to a manual tile"
		);

		assert_eq!(
			Surface::Projection::Surfaces::Native().len(),
			0,
			"no SurfaceNative replay rows are fabricated"
		);

		let Handled = ProviderLookup::Native::Handle::Fn(NativeSurface, "[]")
			.expect("manual tile handles a Native surface");

		assert!(
			!Handled.is_empty(),
			"a manual tile answers the Native surface"
		);
	}

	#[cfg(feature = "Surface_Override")]
	assert_eq!(
		ProviderLookup::Native::Handle::Fn(Surface, "[]")
			.expect("discard override"),
		"",
		"Discard override acknowledges without relaying"
	);

	// A feature-mapped language surface is not Native, so feature-level
	// Native resolution refuses without panicking.
	assert_eq!(
		ProviderLookup::Native::ResolveNative::Fn(
			ProviderType::DTOProviderType::Hover,
			"[]"
		),
		None
	);
}

use Common::LanguageFeature::Contract::DTO::ProviderType;
use LibraryMountain::{
	Environment::Language::LanguageFeatureProvider::ProviderLookup,
	Generated,
};
