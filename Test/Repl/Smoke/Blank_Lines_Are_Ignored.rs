//! # LibraryMountain::Test::ReplSmoke::Smoke::Blank_Lines_Are_Ignored: blank lines produce no reply
//!
//! ## Contract
//!
//! - Writes `ping`, an empty line, a whitespace-only line and `state` in one
//!   write and asserts exactly two replies, in order: `ok pong`, then an `ok`
//!   state reply with a `pid=` token.
//! - Sends `ping` on the same connection afterwards and asserts `ok pong`, so
//!   blank lines never desynchronise the request/reply pairing.
//! - Skips when no REPL is listening; fails on a missing/extra reply, a
//!   misordered reply or a timeout.

#[test]
fn Fn() {

	let Some(mut Repl) = Connect() else {
		return;
	};

	let Replies = Repl.Ask_Many(&["ping", "", "   ", "state"]);

	assert_eq!(
		Replies.len(),

		2,

		"blank lines must not produce replies, got {Replies:?}"
	);

	assert_eq!(Replies[0], "ok pong", "first reply must answer `ping`");

	assert!(
		Is_Ok(&Replies[1]) && Field(&Replies[1], "pid").is_some(),

		"second reply must be the `state` reply, got {:?}",

		Replies[1]
	);

	let Follow_Up = Repl.Ask("ping");

	assert_eq!(
		Follow_Up, "ok pong",

		"the stream must stay in sync after blank lines, got {Follow_Up:?}"
	);
}

use crate::Support::{
	Connect::Fn as Connect,
	Reply::{Field, Is_Ok},
};
