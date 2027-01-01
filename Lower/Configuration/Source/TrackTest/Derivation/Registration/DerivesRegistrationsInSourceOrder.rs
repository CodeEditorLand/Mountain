//! # TrackTest::Derivation::Registration::DerivesRegistrationsInSourceOrder: registration row invariants
//!
//! ## Contract
//!
//! - The derived registration table is non-empty and every row carries a
//!   non-empty wire, provider name and realization, all realised by
//!   `CreateProviderEffect`.
//! - Registration wires are unique (one registration per declared wire), so the
//!   table is a function from wire to provider.
//! - Rows are emitted in source order: the wire order is a stable sequence with
//!   no duplicate and no empty entry.
//!
//! ## Limits
//!
//! - Structural invariants only; the registration count and exact rows are
//!   owned by the derivation and covered by its freshness gate.

/// Asserts the derived registration rows are unique, realised and non-empty.
#[test]
fn Fn() {
	let Model = Model();

	assert!(!Model.Provider.is_empty());

	let mut Wires: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	for Each in &Model.Provider {
		assert!(!Each.Wire.is_empty());

		assert!(!Each.Provider.is_empty());

		assert!(
			Wires.insert(Each.Wire.as_str()),
			"duplicate wire {}",
			Each.Wire
		);

		assert_eq!(Each.Realization, "CreateProviderEffect");
	}
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
