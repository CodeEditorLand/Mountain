//! # TrackTest::Derivation::Registration::EmitsValidRustWithEveryRegistration: Asserts emitted Rust contains the chosen wires and `pub fn Provider(`.

/// Asserts emitted Rust contains the chosen wires and `pub fn Provider(` and
/// the model still has 37 rows.
#[test]
fn Fn() {
	let Text = match Emit::Fn::Fn(&Root()) {
		Ok(Each) => Each.Text,

		Err(Each) => panic!("the emission must succeed:\n{Each}"),
	};

	for Wire in [
		"register_hover_provider",
		"register_document_drop_edit_provider",
		"register_inline_edit_provider",
	] {
		assert!(Text.contains(Wire), "the emitted model omits `{Wire}`");
	}

	assert!(Text.contains("pub fn Provider("));

	// Every row is emitted; the table itself is asserted by
	// `Derivation::Registration::DerivesAllThirtySevenRegistrationsInSourceOrder::Fn`. Counting the
	// enum path here would also count the special bodies, which mention it.
	assert_eq!(Model().Provider.len(), 37);
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
use crate::TrackTest::Support::Model::Root::Fn as Root;
use crate::Track::Pipeline::Emit;
