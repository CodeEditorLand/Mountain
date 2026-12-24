//! # TrackTest::Observation::PublishesTheSemanticIdentityWhenTheUpstreamIsSupplied: Asserts the observation carries semantic identity, evidence, a lookup miss and a capability demand.

use crate::TrackTest::Support::Model::Model::Fn as Model;
use crate::TrackTest::Support::Model::Root::Fn as Root;

/// Asserts the observation carries semantic identity, evidence, a lookup miss
/// and a capability demand without the upstream.
#[test]
fn Fn() {
	let Editor = Root().join("../../../Dependency/Microsoft/Dependency/Editor");

	if !Editor.join(crate::Protocol::Wire::Capability::Surface::Const).exists() {
		return;
	}

	let Text = crate::Track::Pipeline::Observation::Fn::Fn(&Root(), &Model(), Some(&Editor))
		.expect("the observation must serialise");

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("the observation must be JSON");

	let Hover = Value["Binding"]
		.as_array()
		.unwrap()
		.iter()
		.find(|Each| Each["Wire"] == "register_hover_provider")
		.expect("the hover registration must be exported");

	assert_eq!(Hover["Semantic"], "registerHoverProvider");

	// What was searched for and not found is stated, not left as an absence.
	let Lookup = Value["Lookup"].as_array().unwrap();

	assert_eq!(Lookup.len(), 1);

	assert!(
		Lookup[0]["Query"]
			.as_array()
			.unwrap()
			.iter()
			.any(|Each| Each == "InlineEditProvider")
	);

	assert_eq!(Lookup[0]["Found"], false);

	assert!(
		Hover["Evidence"].as_str().unwrap().contains("extHost.api.impl.ts")
	);

	// Without the upstream the export records a `Protocol.Capability` demand
	// rather than leaving the absence implicit.
	let Bare:serde_json::Value = serde_json::from_str(
		&crate::Track::Pipeline::Observation::Fn::Fn(&Root(), &Model(), None)
			.expect("the bare observation must serialise"),
	)
	.expect("the bare observation must be JSON");

	assert!(
		Bare["Demand"]
			.as_array()
			.unwrap()
			.iter()
			.any(|Each| Each["Family"] == "Protocol.Capability")
	);
}
