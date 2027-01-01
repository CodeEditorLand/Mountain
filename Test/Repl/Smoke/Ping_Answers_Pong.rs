//! # LibraryMountain::Test::ReplSmoke::Smoke::Ping_Answers_Pong: `ping` replies `ok pong`
//!
//! ## Contract
//!
//! - Sends `ping` and asserts the exact reply `ok pong`.
//! - Skips when no REPL is listening on the loopback port (mechanism:
//!   `Connect::Fn` returns `None`); fails when a connected REPL answers
//!   anything else or does not answer within the read timeout.

#[test]
fn Fn() {

	let Some(mut Repl) = Connect() else {
		return;
	};

	let Reply = Repl.Ask("ping");

	assert_eq!(
		Reply, "ok pong",

		"`ping` must reply exactly `ok pong`, got {Reply:?}"
	);
}

use crate::Support::Connect::Fn as Connect;
