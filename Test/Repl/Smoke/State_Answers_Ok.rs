//! # LibraryMountain::Test::ReplSmoke::Smoke::State_Answers_Ok: `state` reports the process
//!
//! ## Contract
//!
//! - Sends `state` and asserts an `ok ...` reply that is a single line and
//!   carries numeric `pid=`, `uptime_ms=` and `watches=` tokens, with `pid` a
//!   positive process id. Additional `key=value` fields are allowed, so the
//!   REPL can grow `state` without breaking this test.
//! - Skips when no REPL is listening; fails on a refusal, a missing token, a
//!   non-numeric value, a zero pid, a multi-line reply or a timeout.

#[test]
fn Fn() {
	let Some(mut Repl) = Connect() else {
		return;
	};

	let Reply = Repl.Ask("state");

	assert!(
		Is_Ok(&Reply),
		"`state` must reply `ok ...`, got {Reply:?}"
	);

	assert!(
		!Reply.contains('\n') && !Reply.contains('\r'),
		"`state` reply must be one line, got {Reply:?}"
	);

	for Key in ["pid", "uptime_ms", "watches"] {
		let Value = Field(&Reply, Key)
			.unwrap_or_else(|| panic!("`state` reply lacks `{Key}=`: {Reply:?}"));

		assert!(
			Value.parse::<u64>().is_ok(),
			"`state` `{Key}` must be numeric, got {Value:?} in {Reply:?}"
		);
	}

	let Pid = Field(&Reply, "pid")
		.and_then(|Each| Each.parse::<u32>().ok())
		.unwrap_or(0);

	assert!(
		Pid > 0,
		"`state` pid must be a positive process id: {Reply:?}"
	);
}

use crate::Support::{
	Connect::Fn as Connect,
	Reply::{Field, Is_Ok},
};
