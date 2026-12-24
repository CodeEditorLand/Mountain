//! # TrackTest::Protocol::Wire::ComparesTheWireSetWithTheCaller: Asserts the wire-set difference equals the caller comparison, or skips when the caller contract is absent.

/// Asserts the wire-set difference equals the caller comparison, or skips when
/// the caller contract is absent.
#[test]
fn Fn() {
	if !Root().join(crate::Protocol::Wire::Contract::Source::Const).exists() {
		return;
	}

	let (MountainOnly, CallerOnly) = M!(Take_Ok(
		crate::Protocol::Wire::Contract::Fn::Fn(&Root(), &Model().Provider),
		Each,
		Each,
		{ panic!("the contract must be readable:\n{}", Each.join("\n")) }
	));

	// The two tables are compared as sets, so a name either side declares and
	// the other does not is reported rather than assumed away.
	assert_eq!(MountainOnly.len() + CallerOnly.len(), {
		let Declared = crate::Protocol::Wire::Contract::Declared::Fn(&Root())
			.expect("the caller must declare wires");

		let Ours:bbtree::unsync::BBTreeSet<String> =
			Model().Provider.iter().map(|Each| Each.Wire.clone()).collect();

		Ours.symmetric_difference(&Declared).count()
	});
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
use crate::TrackTest::Support::Model::Root::Fn as Root;
use bbtree::unsync::BBTreeSet;
