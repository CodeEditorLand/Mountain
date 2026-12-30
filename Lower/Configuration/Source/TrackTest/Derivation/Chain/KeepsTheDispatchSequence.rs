//! # TrackTest::Derivation::Chain::KeepsTheDispatchSequence: Asserts 26 domains in order, Shim first, Workspace after Debug, MainThread last, and `Order` equal to position.

/// Asserts 26 domains in order, Shim first, Workspace after Debug, MainThread
/// last, and `Order` equal to position.
#[test]
fn Fn() {
	let Model = Model();

	assert_eq!(Model.Domain.len(), 26);

	assert_eq!(Model.Domain[0].Name, "Shim");

	assert_eq!(Model.Domain[18].Name, "Debug");

	assert_eq!(Model.Domain[19].Name, "Workspace");

	assert_eq!(Model.Domain[24].Name, "Authentication");

	assert_eq!(Model.Domain[25].Name, "MainThread");

	for Each in &Model.Domain {
		assert_eq!(
			Each.Order as usize,
			Model.Domain.iter().position(|One| One.Name == Each.Name).unwrap()
		);
	}
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
