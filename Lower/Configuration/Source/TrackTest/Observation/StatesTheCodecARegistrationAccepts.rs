//! # TrackTest::Observation::StatesTheCodecARegistrationAccepts: Asserts the codec keys, the hover binding codec and handler source, and process lifetime.

/// Asserts the codec keys, the hover binding codec and handler source, and
/// process lifetime.
#[test]
fn Fn() {
	let Keys = M!(Take_Ok(
		crate::Protocol::Wire::Codec::Fn::Fn(&Root()),
		Each,
		Each,
		panic!("the codec must be readable:\n{}", Each.join("\n"))
	));

	// The handler's own reads, not a guess from the wire name.
	for Each in ["handle", "language_selector", "extension_id", "options"] {
		assert!(Keys.iter().any(|One| One == Each), "the codec omits `{Each}`");
	}

	let Text = crate::Track::Pipeline::Observation::Fn::Fn(&Root(), &Model(), None)
		.expect("the observation must serialise");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the observation must be JSON");

	let Row = Value["Binding"]
		.as_array()
		.unwrap()
		.iter()
		.find(|Each| Each["Wire"] == "register_hover_provider")
		.expect("the hover registration must be exported");

	assert_eq!(
		Row["Codec"],
		serde_json::json!([
			"handle",
			"language_selector",
			"extension_id",
			"options"
		])
	);

	// The handler is named by symbol *and* by the file revision it was read
	// from, so a moved tree is a mismatch rather than a silent claim.
	assert!(
		Row["HandlerSource"]["Path"]
			.as_str()
			.unwrap()
			.ends_with("CreateEffect.rs")
	);

	assert_eq!(Row["HandlerSource"]["Digest"].as_str().unwrap().len(), 64);

	// No domain claims a provider unregistration, so the lifetime is the
	// process, not the registration.
	assert_eq!(Value["Lifetime"]["Disposal"], "Process");
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
use crate::TrackTest::Support::Model::Root::Fn as Root;
