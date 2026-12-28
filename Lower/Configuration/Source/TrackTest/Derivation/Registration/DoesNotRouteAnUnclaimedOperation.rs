//! # TrackTest::Derivation::Registration::DoesNotRouteAnUnclaimedOperation: Asserts every unclaimed handler is absent from the provider table.

/// Asserts every unclaimed handler is absent from the provider table.
#[test]
fn Fn() {

	let Model = Model();

	let Unclaimed:Vec<&str> = Model
		.Finding
		.iter()
		.filter(|Each| Each.Kind == "Unclaimed")
		.map(|Each| Each.Subject.as_str())
		.collect();

	assert!(!Unclaimed.is_empty(), "the tree has an unclaimed handler");

	for Each in &Unclaimed {
		assert!(
			!Model.Provider.iter().any(|One| One.Wire == *Each),

			"`{Each}` is unclaimed and must not become a registration row"
		);
	}
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
