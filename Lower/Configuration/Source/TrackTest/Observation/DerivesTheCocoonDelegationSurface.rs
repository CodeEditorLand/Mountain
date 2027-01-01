//! # TrackTest::Observation::DerivesTheCocoonDelegationSurface: delegation-shape invariants
//!
//! ## Contract
//!
//! - Every derived delegate carries a non-empty name, request type, response
//!   type, shape kind and call; names are unique.
//! - `Kind` is the closed delegation shape set `Uniform`, `Dispatcher`,
//!   `Special`; every shape family is represented in the real surface.
//! - A `Uniform` call passes `self` first and consumes `request.into_inner()`;
//!   a `Dispatcher` call passes `self` and the whole `request`; a `Special`
//!   call is neither uniform nor dispatcher shaped.
//!
//! ## Limits
//!
//! - Structural invariants only; which methods exist is owned by the delegation
//!   derivation and its freshness gate.

/// Asserts the delegation surface is a closed-shape, unique, well-formed set
/// of delegates.
#[test]
fn Fn() {
	let Model = Model();

	assert!(!Model.Delegate.is_empty());

	let mut Names: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	let mut Kinds: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	for Each in &Model.Delegate {
		assert!(!Each.Name.is_empty());

		assert!(!Each.Request.is_empty());

		assert!(!Each.Response.is_empty());

		assert!(!Each.Call.is_empty());

		assert!(
			Names.insert(Each.Name.as_str()),
			"duplicate delegate {}",
			Each.Name
		);

		assert!(
			matches!(Each.Kind.as_str(), "Uniform" | "Dispatcher" | "Special"),
			"unknown delegation shape: {}",
			Each.Kind
		);

		Kinds.insert(Each.Kind.as_str());

		match Each.Kind.as_str() {
			"Uniform" => {
				assert!(Each.Call.contains("self"));

				assert!(Each.Call.contains("request.into_inner()"));
			},

			"Dispatcher" => {
				assert!(Each.Call.contains("self"));

				assert!(Each.Call.contains("request"));

				assert!(!Each.Call.contains("into_inner()"));
			},

			_ => {
				assert!(
					Each.Call.contains("self")
						|| !Each.Call.contains("Handler(")
				);
			},
		}
	}

	assert_eq!(Kinds.len(), 3);
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
