//! # TrackTest::Derivation::Chain::KeepsTheDispatchSequence: Asserts 29 domains in order, Shim first, SCM after Debug, MainThread last, and `Order` equal to position.

/// Asserts 29 domains in order, Shim first, SCM after Debug, MainThread last,
/// and `Order` equal to position.
#[test]
fn Fn() {

	let Model = Model();

	assert_eq!(Model.Domain.len(), 29);

	assert_eq!(Model.Domain[0].Name, "Shim");

	assert_eq!(Model.Domain[19].Name, "SCM");

	assert_eq!(Model.Domain[27].Name, "Authentication");

	assert_eq!(Model.Domain[28].Name, "MainThread");

	for Each in &Model.Domain {
		assert_eq!(
			Each.Order as usize,

			Model.Domain.iter().position(|One| One.Name == Each.Name).unwrap()
		);
	}
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
