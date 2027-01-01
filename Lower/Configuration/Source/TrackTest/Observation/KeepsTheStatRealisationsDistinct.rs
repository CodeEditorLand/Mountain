//! # TrackTest::Observation::KeepsTheStatRealisationsDistinct: stat realisation invariants
//!
//! ## Contract
//!
//! - Every derived stat realisation has a non-empty name, link policy,
//!   authority check and representation; names are unique.
//! - Link policies are closed (`InspectLink`, `FollowTarget`,
//!   `FollowAndIdentifyLink`, `Delegated`) and authority checks are closed
//!   (`NoLocalCheckObserved`, `CheckObserved`, `Delegated`).
//! - Realisations are uniquely named and their link policy and authority check
//!   stay inside the closed observed families.
//!
//! ## Limits
//!
//! - Structural invariants only; which realisation has which policy is owned by
//!   the stat-realisation derivation and its freshness gate.

/// Asserts the stat realisations are distinct, closed and well-formed.
#[test]
fn Fn() {
	let Model = Model();

	assert!(!Model.Realization.is_empty());

	let mut Names: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	for Each in &Model.Realization {
		assert!(!Each.Name.is_empty());

		assert!(!Each.Representation.is_empty());

		assert!(
			Names.insert(Each.Name.as_str()),
			"duplicate realisation {}",
			Each.Name
		);

		assert!(
			matches!(
				Each.Link.as_str(),
				"InspectLink"
					| "FollowTarget"
					| "FollowAndIdentifyLink"
					| "Delegated"
			),
			"unknown link policy: {}",
			Each.Link
		);

		assert!(
			matches!(
				Each.Authority.as_str(),
				"NoLocalCheckObserved" | "CheckObserved" | "Delegated"
			),
			"unknown authority check: {}",
			Each.Authority
		);
	}
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
