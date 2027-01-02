//! # LibraryMountain::ProcessManagement::InitializationData::Test::OverrideIdentifiersMatchesVanillaPattern: the override-key recognizer mirrors vanilla `OVERRIDE_PROPERTY_REGEX` + `overrideIdentifiersFromKey`
//!
//! ## Contract
//!
//! - Proves the override-key recognizer mirrors vanilla
//!   `OVERRIDE_PROPERTY_REGEX` + `overrideIdentifiersFromKey`.
//!
//! ## Limits
//!
//! - Test-only leaf.

/// The override-key recognizer mirrors vanilla
/// `OVERRIDE_PROPERTY_REGEX` + `overrideIdentifiersFromKey`.
#[test]
fn OverrideIdentifiersMatchesVanillaPattern() {
	assert_eq!(
		OverrideIdentifiers::Fn("[typescript]"),
		Some(vec!["typescript".to_string()])
	);

	assert_eq!(
		OverrideIdentifiers::Fn("[javascript][typescript]"),
		Some(vec!["javascript".to_string(), "typescript".to_string()])
	);

	assert_eq!(OverrideIdentifiers::Fn("editor.tabSize"), None);

	assert_eq!(OverrideIdentifiers::Fn("[typescript"), None);

	assert_eq!(OverrideIdentifiers::Fn("[]"), None);

	assert_eq!(OverrideIdentifiers::Fn(""), None);
}

use crate::Environment::ConfigurationProvider::Runtime::OverrideIdentifiers;
