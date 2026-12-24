//! # LibraryMountain::Test::ProviderLookup::Resolution::OverrideAndNativeResolution: OverrideAndNativeResolution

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

/// Asserts ProviderType resolution, override-first precedence and Native
/// replay.
#[test]
fn Fn() {
	let Surface =
		ProviderLookup::Resolution::ResolveSurface::Fn(ProviderType::Enum::Definition)
			.expect("Definition surface");

	assert_eq!(Surface, "VSCodeAPI/languages/registerDefinitionProvider");

	let Resolution =
		ProviderLookup::Resolution::ResolveFeature::Fn(ProviderType::Enum::Definition)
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
		ProviderLookup::Resolution::ResolveFeature::Fn(ProviderType::Enum::WorkspaceSymbol),
		None
	);

	#[cfg(feature = "Water_Override")]
	assert_eq!(
		ProviderLookup::Native::Handle::Fn(Surface, "[]").expect("discard override"),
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
		ProviderLookup::Native::Native::Fn(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		Generated::Index::Contract::Registry::Handle(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		ProviderLookup::Native::Handle::Fn(NativeSurface, NativeArgs),
		Ok(NativeResult.to_string())
	);

	assert_eq!(
		ProviderLookup::Resolution::ResolveRow::Fn(NativeSurface).map(|Row| Row.Provider),
		Some("Native")
	);

	// A feature-mapped language surface is not Native, so feature-level
	// Native resolution refuses without panicking.
	assert_eq!(
		ProviderLookup::Native::ResolveNative::Fn(ProviderType::Enum::Hover, "[]"),
		None
	);
}
