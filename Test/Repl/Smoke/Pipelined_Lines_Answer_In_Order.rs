//! # LibraryMountain::Test::ReplSmoke::Smoke::Pipelined_Lines_Answer_In_Order: one reply per line, in order
//!
//! ## Contract
//!
//! - Writes `ping`, `state`, `ping` in one write and asserts exactly three
//!   replies come back in request order: `ok pong`, an `ok` state reply with a
//!   `pid=` token, `ok pong`.
//! - Skips when no REPL is listening; fails on a missing/extra reply, a
//!   misordered reply or a timeout.

#[test]
fn Fn() {

	let Some(mut Repl) = Connect() else {
		return;
	};

	let Replies = Repl.Ask_Many(&["ping", "state", "ping"]);

	assert_eq!(
		Replies.len(),

		3,

		"three pipelined lines must produce three replies, got {Replies:?}"
	);

	assert_eq!(
		Replies[0], "ok pong",

		"first reply must answer the first `ping`"
	);

	assert!(
		Is_Ok(&Replies[1]) && Field(&Replies[1], "pid").is_some(),

		"second reply must be the `state` reply, got {:?}",

		Replies[1]
	);

	assert_eq!(
		Replies[2], "ok pong",

		"third reply must answer the second `ping`, got {:?}",

		Replies[2]
	);
}

use crate::Support::{
	Connect::Fn as Connect,
	Reply::{Field, Is_Ok},
};
