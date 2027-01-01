//! # TrackTest::Derivation::Registration::ReadsTheRegistrationTableAsTheDeclaredOperations: declared operation invariants
//!
//! ## Contract
//!
//! - `LanguageFeatures` is a derived domain whose `Operation` list is the
//!   declared operation table: non-empty, unique, non-empty names.
//! - The table is the declaration: an absent match is not a missing
//!   implementation, so `Unclaimed` is empty for the domain.
//!
//! ## Limits
//!
//! - Structural invariants only; the operation count and exact list are owned
//!   by the derivation and covered by its freshness gate.

/// Asserts `LanguageFeatures` declares a unique non-empty operation table and
/// no unclaimed handler.
#[test]
fn Fn() {
	let Model = Model();

	let LanguageFeatures = Model
		.Domain
		.iter()
		.find(|Each| Each.Name == "LanguageFeatures")
		.expect("LanguageFeatures must be a domain");

	assert!(!LanguageFeatures.Operation.is_empty());

	let mut Operations: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	for Operation in &LanguageFeatures.Operation {
		assert!(!Operation.is_empty());

		assert!(
			Operations.insert(Operation.as_str()),
			"duplicate operation {Operation}"
		);
	}

	assert!(LanguageFeatures.Unclaimed.is_empty());
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
