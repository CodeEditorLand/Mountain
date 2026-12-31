//! # LibraryMountain::Test::ProviderLookup::Resolution::OverrideAndNativeResolution: OverrideAndNativeResolution

/// Asserts ProviderType resolution, override-first precedence and Native
/// replay.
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
		Resolution.Body.Provider.as_str(), "Discard",
		"registration override classifies the surface as Discard"
	);

	#[cfg(not(feature = "Surface_Override"))]
	assert_eq!(Resolution.Body.Provider.as_str(), "Passthrough");

	#[cfg(feature = "Surface_Override")]
	assert_eq!(
		Resolution.Body.RowState.as_str(), "Override",
		"override wins under Surface_Override"
	);

	#[cfg(not(feature = "Surface_Override"))]
	assert_eq!(
		Resolution.Body.RowState.as_str(), "ProductTile",
		"generated row without override"
	);

	assert_eq!(
		ProviderLookup::Resolution::ResolveFeature::Fn(
			ProviderType::DTOProviderType::WorkspaceSymbol
		),
		None
	);

	#[cfg(feature = "Surface_Override")]
	assert_eq!(
		ProviderLookup::Native::Handle::Fn(Surface, "[]")
			.expect("discard override"),
		"",
		"Discard override acknowledges without relaying"
	);

	// Native rows replay their recorded handler through both the generated
	// registry and the ProviderLookup wrappers.
	let (NativeSurface, NativeArgs, NativeResult) =
		Surface::Projection::Surfaces::Rows()
			.iter()
			.copied()
			.find(|Row| Row.Body.Provider == "Native")
			.and_then(|Row| {
				Surface::Projection::Surfaces::Native()
					.iter()
					.copied()
					.find(|Handler| {
						Surface::Projection::Surfaces::Surface_Name(Handler)
							== Row.Body.Member.as_str()
					})
					.map(|Handler| {
						(
							Row.Body.Member.as_str(),
							Handler.Body.Event.as_str(),
							Handler.Body.Response.as_str(),
						)
					})
			})
			.expect("a Native row with a recorded handler");

	assert_eq!(
		Surface::Projection::Contract::Registry::Native(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		ProviderLookup::Native::Native::Fn(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		Surface::Projection::Contract::Registry::Handle(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		ProviderLookup::Native::Handle::Fn(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		ProviderLookup::Resolution::ResolveRow::Fn(NativeSurface)
			.map(|Row| Row.Body.Provider.as_str()),
		Some("Native")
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
