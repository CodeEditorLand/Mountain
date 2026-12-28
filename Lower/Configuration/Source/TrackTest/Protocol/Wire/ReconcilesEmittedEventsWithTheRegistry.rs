//! # TrackTest::Protocol::Wire::ReconcilesEmittedEventsWithTheRegistry: Asserts emitted events reconcile with the declared registry.

/// Asserts emitted events reconcile with the declared registry.
#[test]
fn Fn() {

	let (Undeclared, Unemitted) =
		match crate::Protocol::Wire::Event::Missing::Fn(&Root()) {
			Ok(Each) => Each,

			Err(Each) => {
				panic!("the event sets must be readable:\n{}", Each.join("\n"))
			},
		};

	let Declared = crate::Protocol::Wire::Event::Declared::Fn(&Root())
		.expect("the registry must declare");

	let Emitted = crate::Protocol::Wire::Event::Emitted::Fn(&Root())
		.expect("the tree must emit");

	println!(
		"declared={} emitted={} undeclared={} unemitted={}",

		Declared.len(),

		Emitted.len(),

		Undeclared.len(),

		Unemitted.len()
	);

	assert!(!Emitted.is_empty());

	// The two differences must reconcile against both sets, or the comparison
	// is reading different populations.

	assert_eq!(
		(Emitted.len() - Undeclared.len()) + Unemitted.len(),

		Declared.len()
	);
}

use crate::TrackTest::Support::Model::Root::Fn as Root;
