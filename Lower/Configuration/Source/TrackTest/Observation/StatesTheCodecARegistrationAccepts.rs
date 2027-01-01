//! # TrackTest::Observation::StatesTheCodecARegistrationAccepts: codec and handler-source invariants
//!
//! ## Contract
//!
//! - The derived codec key list is non-empty and unique: it names the keys the
//!   handler itself reads, not a guess from the wire name.
//! - The observation serialises as JSON; every binding row carries a non-empty
//!   wire, a non-empty codec key list and a handler source with a `.rs` path
//!   and a content digest, so a moved tree is a mismatch rather than a silent
//!   claim.
//! - No domain claims a provider unregistration, so every binding lifetime is
//!   process-scoped.
//!
//! ## Limits
//!
//! - The exact codec key spelling is owned by the handler source read by the
//!   derivation; not pinned here.

/// Asserts the codec keys and observation bindings are well-formed and
/// process-lifetimed.
#[test]
fn Fn() {
	let Keys = M!(Take_Ok(
		crate::Protocol::Wire::Codec::Fn::Fn(&Root()),
		Each,
		Each,
		panic!("the codec must be readable:\n{}", Each.join("\n"))
	));

	assert!(!Keys.is_empty());

	let mut Seen: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	for Each in &Keys {
		assert!(!Each.is_empty());

		assert!(Seen.insert(Each.as_str()), "duplicate codec key {Each}");
	}

	let Text =
		crate::Track::Pipeline::Observation::Fn::Fn(&Root(), &Model(), None)
			.expect("the observation must serialise");

	let Value: serde_json::Value =
		serde_json::from_str(&Text).expect("the observation must be JSON");

	let Bindings = Value["Binding"]
		.as_array()
		.expect("the observation must carry bindings");

	assert!(!Bindings.is_empty());

	for Row in Bindings {
		assert!(
			Row["Wire"].as_str().is_some_and(|Wire| !Wire.is_empty()),
			"binding without a wire: {Row}"
		);

		let Codec =
			Row["Codec"].as_array().expect("binding codec must be a key list");

		assert!(!Codec.is_empty());

		assert!(
			Codec
				.iter()
				.all(|Key| Key.as_str().is_some_and(|Key| !Key.is_empty()))
		);

		let Path = Row["HandlerSource"]["Path"]
			.as_str()
			.expect("binding handler source must name a path");

		assert!(Path.ends_with(".rs"), "handler source path: {Path}");

		let Digest = Row["HandlerSource"]["Digest"]
			.as_str()
			.expect("binding handler source must carry a digest");

		assert!(!Digest.is_empty());

		assert!(
			Digest.chars().all(|Each| Each.is_ascii_hexdigit()),
			"handler source digest must be hexadecimal: {Digest}"
		);
	}

	// No domain claims a provider unregistration, so the lifetime is the
	// process, not the registration.
	assert_eq!(Value["Lifetime"]["Disposal"], "Process");
}

use crate::TrackTest::Support::Model::{Model::Fn as Model, Root::Fn as Root};
