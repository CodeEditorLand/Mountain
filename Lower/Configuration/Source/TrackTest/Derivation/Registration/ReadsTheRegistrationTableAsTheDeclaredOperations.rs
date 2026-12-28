//! # TrackTest::Derivation::Registration::ReadsTheRegistrationTableAsTheDeclaredOperations: Asserts `LanguageFeatures` lists 37 operations and no unclaimed handler.

/// Asserts `LanguageFeatures` lists 37 operations and no unclaimed handler.
#[test]
fn Fn() {

	let Model = Model();

	let LanguageFeatures = Model
		.Domain
		.iter()
		.find(|Each| Each.Name == "LanguageFeatures")
		.expect("LanguageFeatures must be a domain");

	// The table is the declaration; an absent match is not a missing
	// implementation.
	assert_eq!(LanguageFeatures.Operation.len(), 37);

	assert!(LanguageFeatures.Unclaimed.is_empty());
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
