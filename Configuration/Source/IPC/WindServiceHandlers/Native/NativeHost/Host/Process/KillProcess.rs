//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::KillProcess: force-kill a process
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: sends `SIGKILL`
//!   (`kill -9`) on Unix or `taskkill /F /PID` on Windows to the PID in
//!   argument 0 (truncated to `u32`), returning `null`.
//! - Refuses PID `0` or a missing/non-integer argument when ... returns `null`
//!   without spawning anything (mechanism: early `if PID == 0` return).
//! - Refuses a spawn or kill failure when ... ignored, still returning `null`
//!   (mechanism: `let _` on `status()`).
//!
//! ## Limits
//!
//! - Does not verify the PID exists, belongs to a child of this process, or was
//!   killed.
//! - Truncates argument 0 to `u32` and does not wait for termination.
//! - Always `Ok`, never `Err`.

/// Force-kills the argument-0 PID and returns `null`.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let PID =
		(Arguments).get(0).and_then(::serde_json::Value::as_u64).unwrap_or(0)

			as u32;

	if PID == 0 {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"NativeHost:KillProcess",
			),
		);
	}

	dev_log!("process", "nativeHost:killProcess pid={}", PID);

	#[cfg(unix)]
	{
		// swallow-policy: justified: teardown kill of a child process; a failed
		// kill is an expected failure when it already exited
		let _ = Hosted::Process::Run::Await(
			&Hosted::Process::Specification::New("kill")
				.With_Arguments([String::from("-9"), PID.to_string()]),

			&Hosted::Process::Cancellation::New(),
		)
		.await;
	}

	#[cfg(windows)]
	{
		// swallow-policy: justified: teardown taskkill of a child process; a
		// failed kill is an expected failure when it already exited
		let _ = Hosted::Process::Run::Await(
			&Hosted::Process::Specification::New("taskkill").With_Arguments([
				String::from("/F"),

				String::from("/PID"),

				PID.to_string(),
			]),

			&Hosted::Process::Cancellation::New(),
		)
		.await;
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:KillProcess",
		),
	)
}

use serde_json::Value;

use crate::dev_log;
