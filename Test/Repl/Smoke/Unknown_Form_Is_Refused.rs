//! # LibraryMountain::Test::ReplSmoke::Smoke::Unknown_Form_Is_Refused: refusals are explicit and non-fatal
//!
//! ## Contract
//!
//! - Sends a form the REPL does not declare and asserts the reply starts with
//!   `refused: ` (not `ok`, not silence, not a dropped connection).
//! - Sends `ping` on the same connection afterwards and asserts `ok pong`, so a
//!   refusal leaves the stream usable and in sync.
//! - Skips when no REPL is listening; fails on any other reply or a timeout.

#[test]
fn Fn() {

	let Some(mut Repl) = Connect() else {
		return;
	};

	let Reply = Repl.Ask("repl-smoke-no-such-form");

	assert!(
		Reply.starts_with("refused: "),

		"an unknown form must reply `refused: ...`, got {Reply:?}"
	);

	let Follow_Up = Repl.Ask("ping");

	assert_eq!(
		Follow_Up, "ok pong",

		"the connection must stay usable after a refusal, got {Follow_Up:?}"
	);
}

use crate::Support::Connect::Fn as Connect;
