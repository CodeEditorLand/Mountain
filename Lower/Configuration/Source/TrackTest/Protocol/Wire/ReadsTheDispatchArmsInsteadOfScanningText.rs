//! # TrackTest::Protocol::Wire::ReadsTheDispatchArmsInsteadOfScanningText: Asserts the structural dispatch read finds literal and vocabulary-constant main-table channels.

/// Asserts the structural dispatch read finds literal and vocabulary-constant
/// main-table channels.
#[test]
fn Fn() {

	let Arms = M!(Take_Ok(
		crate::Protocol::Wire::Dispatch::Fn::Fn(&Root()),

		Each,

		Each,

		{ panic!("the dispatch must be readable:\n{}", Each.join("\n")) }
	));

	let Lexical = crate::Protocol::Wire::Channel::Scanned::Fn(&Root())
		.expect("the scan must run");

	println!("arms={} lexical={}", Arms.len(), Lexical.len());

	assert!(Arms.contains("cocoon:notify"));

	assert!(
		Arms.contains("logger:log"),

		"the Store::Foundation::Vocabulary::IPC constant arm resolves through Vocabulary.rs"
	);

	// The structural read resolves vocabulary constant arms to wires the
	// lexical scan of quoted strings cannot see; the scan remains the
	// candidate set of quoted strings.
	assert!(
		Arms.len() >= 100,

		"the structural read resolves the dispatch table's literal and \
		 vocabulary-constant arms (got {} vs {} scanned)",
		Arms.len(),

		Lexical.len()
	);
}

use crate::TrackTest::Support::Model::Root::Fn as Root;
