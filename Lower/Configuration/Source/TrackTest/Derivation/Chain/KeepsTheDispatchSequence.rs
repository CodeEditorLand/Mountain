//! # TrackTest::Derivation::Chain::KeepsTheDispatchSequence: dispatch-sequence invariants
//!
//! ## Contract
//!
//! - The derived dispatch sequence is a total order: every domain appears once,
//!   `Order` equals its position, and positions are contiguous from zero.
//! - `Shim` is the first domain (it must decline before any other domain claims
//!   a wire) and `MainThread` is the last domain (the fallback owner).
//! - The sequence is non-empty and every domain has a non-empty name.
//!
//! ## Limits
//!
//! - Structural invariants only; the derived table content is owned by the
//!   derivation and covered by its freshness gate.

/// Asserts the dispatch sequence is a unique, contiguous, Shim-first and
/// MainThread-last order.
#[test]
fn Fn() {
	let Model = Model();

	assert!(!Model.Domain.is_empty());

	let mut Names: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	for (Position, Each) in Model.Domain.iter().enumerate() {
		assert!(!Each.Name.is_empty());

		assert!(
			Names.insert(Each.Name.as_str()),
			"duplicate domain {}",
			Each.Name
		);

		assert_eq!(
			Each.Order as usize, Position,
			"{} must sit at its declared order",
			Each.Name
		);
	}

	assert_eq!(
		Model.Domain.first().map(|Each| Each.Name.as_str()),
		Some("Shim")
	);

	assert_eq!(
		Model.Domain.last().map(|Each| Each.Name.as_str()),
		Some("MainThread")
	);
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
