//! # TrackTest::Derivation::Chain::TheDispatchChainShadowsNothing: Asserts the real dispatch chain reports no `Shadowed` or `Unresolved` finding.

/// Asserts the real dispatch chain reports no `Shadowed` or `Unresolved`
/// finding.
#[test]
fn Fn() {

	// Every arm in this tree is reachable from the chain: no earlier domain
	// claims a later domain's operation without declining. An empty list means
	// no shadowing was found, not that reachability was proven for every arm.
	let Model = Model();

	let Rows:Vec<String> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "Shadowed" || Each.Kind == "Unresolved")
		.map(|Each| format!("{}:{}:{}", Each.Kind, Each.Domain, Each.Subject))
		.collect();

	assert!(Rows.is_empty(), "{Rows:#?}");
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
