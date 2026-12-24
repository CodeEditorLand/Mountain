//! # TrackTest::Observation::PublishesTheObservation: Asserts the observation JSON schema, input digests, domain and binding counts, demand count and IStat fields.

use crate::TrackTest::Support::Model::Model::Fn as Model;
use crate::TrackTest::Support::Model::Root::Fn as Root;

/// Asserts the observation JSON schema, input digests, domain and binding
/// counts, demand count and IStat fields.
#[test]
fn Fn() {
	let Model = Model();

	let Text = crate::Track::Pipeline::Observation::Fn::Fn(&Root(), &Model, None)
		.expect("the observation must serialise");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the observation must be JSON");

	assert_eq!(Value["Schema"], "TrackObservation/v1");

	assert_eq!(Value["Input"].as_array().unwrap().len(), Model.Input.len());

	assert_eq!(Value["Domain"].as_array().unwrap().len(), 29);

	assert_eq!(Value["Binding"].as_array().unwrap().len(), 37 + 4);

	// Every input carries a content digest, so a consumer can tell whether the
	// observation still describes the tree it was taken from.
	for Each in Value["Input"].as_array().unwrap() {
		assert_eq!(Each["Digest"].as_str().unwrap().len(), 64);
	}

	// Two unchecked stat atoms, the single "no upstream supplied" demand, and
	// the three unreconciled families that need no upstream at all.
	assert_eq!(Value["Demand"].as_array().unwrap().len(), 6);

	// The IStat key set is derived from the encoder, so a consumer can tell a
	// key mismatch from a value mismatch.
	assert_eq!(
		Value["Representation"]["IStat"]["Field"],
		serde_json::json!(["type", "size", "mtime", "ctime"])
	);
}
