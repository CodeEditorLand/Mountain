//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Send_Signal::Fn: Send_Signal
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: sends `signal` (a name
//!   like `SIGINT` or a number) to the terminal process for `Arguments[0]` via
//!   `kill -s` on Unix through `Hosted::Process::Run::Block`; an empty id or
//!   signal, a missing terminal process, a failed kill, or a non-Unix target
//!   still returns the same `Terminal:PTYMisc` discard ACK.
//!
//! ## Limits
//!
//! - Owner gap: `Hosted::Platform::Process::Native` has no typed signal leaf
//!   covering the full `kill(1)` grammar (names, `SIG` prefix, numeric and
//!   realtime signals) with Windows no-op parity; the local `kill -s` stays on
//!   the shared `Hosted::Process::Run::Block` runner rather than introducing a
//!   partial ABI. Signal delivery is best-effort teardown and a failed kill is
//!   intentionally swallowed.

/// `localPty:sendSignal(id, signal)`: send `signal` (a name like `SIGINT` or a
/// number) to the terminal's process.
pub fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: &[Value],
) -> Result<Value, String> {
	let ID = super::ID_From_Args::Fn(Arguments);

	let Signal = match Arguments.get(1) {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Number(Number)) => {
			Number.as_u64().map(|Each| Each.to_string()).unwrap_or_default()
		},

		_ => String::new(),
	};

	if ID == 0 || Signal.is_empty() {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Terminal:PTYMisc",
			),
		);
	}

	if let Some(PID) = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Terminals
		.Get(ID)
		.and_then(|State| State.OSProcessIdentifier)
	{
		#[cfg(unix)]
		{
			// swallow-policy: justified: process signal delivery during
			// teardown; a failed kill is an expected failure
			let _ = Hosted::Process::Run::Block(
				&Hosted::Process::Specification::Specification::New("kill").With_Arguments([
					String::from("-s"),
					Signal.clone(),
					PID.to_string(),
				]),
				&Hosted::Process::Cancellation::New(),
			);
		}

		let _ = PID;
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Terminal:PTYMisc",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
