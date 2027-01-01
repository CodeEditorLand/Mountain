//! # LibraryMountain::Test::ProviderLookup::Resolution::Relay_Override_Dispatches_Through_Relay: Relay_Override_Dispatches_Through_Relay

/// Asserts a `Relay` override is classified as a manual tile with a Relay
/// effect and dispatches through that tile's Sky relay event.
#[cfg(feature = "Surface_Override")]
#[test]
fn Fn() {
	let Surface = "VSCodeAPI/workspace/saveAll";

	let Row = ProviderLookup::Resolution::ResolveRow::Fn(Surface)
		.expect("override row");

	assert_eq!(Row.Body.Provider, "Relay");

	assert_eq!(Row.Body.RowState, "Override");

	assert!(
		LibraryMountain::Tile::Registry::Known::Fn(Surface),
		"a Relay classification is bound to a manual tile"
	);

	let Body: Value = serde_json::from_str(
		&ProviderLookup::Native::Handle::Fn(
			Surface,
			r#"{"includeUntitled":true}"#,
		)
		.expect("relay tile"),
	)
	.expect("relay JSON");

	assert_eq!(Body["event"], json!("sky://editor/saveAll"));

	assert_eq!(Body["payload"], json!({ "includeUntitled":true }));
}

use serde_json::{Value, json};
use LibraryMountain::Environment::Language::LanguageFeatureProvider::ProviderLookup;
