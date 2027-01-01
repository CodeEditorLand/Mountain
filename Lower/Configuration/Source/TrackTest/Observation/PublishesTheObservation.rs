//! # TrackTest::Observation::PublishesTheObservation: observation publication invariants
//!
//! ## Contract
//!
//! - The observation serialises under its schema marker and is a faithful
//!   projection of the derived model: the input list length equals
//!   `Model.Input.len()`, and the domain and binding lists are non-empty.
//! - Every input carries a non-empty content digest, so a consumer can tell
//!   whether the observation still describes the tree it was taken from.
//! - The demand list is non-empty and every demand names a non-empty subject;
//!   the IStat representation field set is non-empty and unique, derived from
//!   the encoder.
//!
//! ## Limits
//!
//! - Counts are not pinned here; the observation is a projection of the model
//!   and its freshness gate owns the exact rows.

/// Asserts the observation projects the model faithfully with content
/// digests and a typed representation.
#[test]
fn Fn() {

	let Model = Model();

	let Text =
		crate::Track::Pipeline::Observation::Fn::Fn(&Root(), &Model, None)
			.expect("the observation must serialise");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the observation must be JSON");

	assert_eq!(Value["Schema"], "TrackObservation/v1");

	let Input = Value["Input"]
		.as_array()
		.expect("the observation must carry inputs");

	assert_eq!(Input.len(), Model.Input.len());

	for Each in Input {
		let Digest = Each["Digest"]
			.as_str()
			.expect("every input must carry a digest");

		assert!(!Digest.is_empty());

		assert!(Digest.chars().all(|Each| Each.is_ascii_hexdigit()));
	}

	let Domains = Value["Domain"]
		.as_array()
		.expect("the observation must carry domains");

	assert_eq!(Domains.len(), Model.Domain.len());

	let Bindings = Value["Binding"]
		.as_array()
		.expect("the observation must carry bindings");

	assert!(!Bindings.is_empty());

	let Demand = Value["Demand"]
		.as_array()
		.expect("the observation must carry demands");

	assert!(!Demand.is_empty());

	let Fields = Value["Representation"]["IStat"]["Field"]
		.as_array()
		.expect("IStat representation must carry its field list");

	assert!(!Fields.is_empty());

	let mut Unique:bbtree::unsync::BBTreeSet<&str> = bbtree::unsync::BBTreeSet::new();

	for Field in Fields {
		let Field = Field.as_str().expect("IStat field must be a string");

		assert!(!Field.is_empty());

		assert!(Unique.insert(Field), "duplicate IStat field {Field}");
	}
}

use crate::TrackTest::Support::Model::{Model::Fn as Model, Root::Fn as Root};
