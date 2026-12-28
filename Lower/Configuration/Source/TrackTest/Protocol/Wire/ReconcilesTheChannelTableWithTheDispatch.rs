//! # TrackTest::Protocol::Wire::ReconcilesTheChannelTableWithTheDispatch: Asserts the declared channel count and that both dispatch differences are non-empty.

/// Asserts the declared channel count and that both dispatch differences are
/// non-empty.
#[test]
fn Fn() {

	let (Declared, Dispatched, Undispatched) = M!(Take_Ok(
		crate::Protocol::Wire::Channel::Missing::Fn(&Root()),

		Each,

		Each,

		{ panic!("the channel sets must be readable:\n{}", Each.join("\n")) }
	));

	println!(
		"declared={Declared} dispatch-only={} undispatched={}",

		Dispatched.len(),

		Undispatched.len()
	);

	// `Missing` compares Common's declared channels with the literal and
	// `Store::Foundation::Vocabulary::IPC` constant arms of the largest
	// dispatch table. The declared count is pinned; the two differences are
	// only checked non-empty.
	assert_eq!(Declared, 568);

	assert!(Dispatched.len() > 0);

	assert!(Undispatched.len() > 0);
}

use crate::TrackTest::Support::Model::Root::Fn as Root;
