//! # TrackTest::Protocol::Wire::ReadsTheDispatchArmsInsteadOfScanningText: structural dispatch read contract
//!
//! ## Contract
//!
//! - The structural dispatch read parses the dispatch arms and resolves both
//!   literal channels and `Store::Foundation::Vocabulary::IPC` constant arms to
//!   wires, while the lexical scan remains the candidate set of quoted strings.
//! - The structural read is non-empty and includes channels the lexical scan of
//!   quoted strings cannot see (vocabulary constant arms).
//!
//! ## Limits
//!
//! - The exact arm count is owned by the dispatch table; the invariant checks
//!   that the structural read resolves vocabulary arms instead of pinning a
//!   number.

/// Asserts the structural dispatch read resolves literal and vocabulary arms.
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

	assert!(!Arms.is_empty());

	assert!(Arms.contains("cocoon:notify"));

	assert!(
		Arms.contains("logger:log"),

		"the Store::Foundation::Vocabulary::IPC constant arm resolves through Vocabulary.rs"
	);

	// The structural read resolves vocabulary constant arms to wires the
	// lexical scan of quoted strings cannot see.
	let Resolved_Only_Structurally = Arms
		.iter()
		.filter(|Each| !Lexical.contains(*Each))
		.count();

	assert!(
		Resolved_Only_Structurally > 0,

		"the structural read must resolve vocabulary arms the lexical scan misses"
	);
}

use crate::TrackTest::Support::Model::Root::Fn as Root;
