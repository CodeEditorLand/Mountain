//! # TrackTest::Derivation::Chain::MarksTheShimAsTheOnlyDecliningDomain: Asserts `Shim` is the only domain with `Declining` true.

/// Asserts `Shim` is the only domain with `Declining` true.
#[test]
fn Fn() {
	let Model = Model();

	let Declining: Vec<&str> = Model
		.Domain
		.iter()
		.filter(|Each| Each.Declining)
		.map(|Each| Each.Name.as_str())
		.collect();

	assert_eq!(Declining, vec!["Shim"]);
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
