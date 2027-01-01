//! # TrackTest::Protocol::Wire::ReconcilesTheChannelTableWithTheDispatch: channel set reconciliation invariants
//!
//! ## Contract
//!
//! - `Missing` compares Common's declared channels with the literal and
//!   `Store::Foundation::Vocabulary::IPC` constant arms of the largest dispatch
//!   table and returns `(declared_count, dispatch_only, undispatched)`.
//! - The two differences are disjoint (a wire cannot be both dispatch-only and
//!   undispatched) and every entry is non-empty.
//! - The declared table and the dispatch table are both non-empty, and both
//!   differences are reported rather than assumed away.
//!
//! ## Limits
//!
//! - The declared channel count is owned by Common's channel registry and its
//!   generated projection; it is not pinned here.

/// Asserts the channel reconciliation is a disjoint, non-empty difference over
/// two non-empty tables.
#[test]
fn Fn() {

	let (Declared, Dispatched, Undispatched) = M!(Take_Ok(
		crate::Protocol::Wire::Channel::Missing::Fn(&Root()),

		Each,

		Each,

		{ panic!("the channel sets must be readable:\n{}", Each.join("\n")) }
	));

	assert!(Declared > 0);

	assert!(!Dispatched.is_empty());

	assert!(!Undispatched.is_empty());

	let Dispatched_Set:bbtree::unsync::BBTreeSet<&str> =
		Dispatched.iter().map(String::as_str).collect();

	for Each in &Undispatched {
		assert!(!Each.is_empty());

		assert!(
			!Dispatched_Set.contains(Each.as_str()),

			"{Each} cannot be both dispatch-only and undispatched"
		);
	}

	assert!(Dispatched.iter().all(|Each| !Each.is_empty()));
}

use crate::TrackTest::Support::Model::Root::Fn as Root;
