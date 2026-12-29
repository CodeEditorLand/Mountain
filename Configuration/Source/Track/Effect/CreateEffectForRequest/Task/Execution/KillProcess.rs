//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::KillProcess: local process killer
//!
//! ## Contract
//!
//! - `Fn(u32) -> Result<(), String>`: kills a Mountain-spawned process by pid
//!   (`taskkill /PID <pid> /T /F` on Windows, `kill -TERM <pid>` elsewhere) and
//!   reports whether the kill actually succeeded.
//! - `Classify(u32, bool, Option<i32>) -> Result<(), String>`: pure mapping of
//!   the killer process outcome (success flag + exit code) to `Ok(())` or an
//!   explicit error naming the pid and exit code.
//!
//! ## Limits
//!
//! - Does not wait for or verify that the target process exited; a successful
//!   killer command is the only evidence.
//! - A pid of `0` is refused before spawning a killer command.

/// Kills a Mountain-spawned process by pid and reports the killer outcome.
pub(super) async fn Fn(PID:u32) -> Result<(), String> {
	if PID == 0 {
		return Err("Task.KillProcess: refusing to kill pid 0 (no process id)"
			.to_string());
	}

	let PIDText = PID.to_string();

	#[cfg(windows)]
	let Status = Hosted::Process::Run::Await(
		&Hosted::Process::Specification::New("taskkill").With_Arguments([
			String::from("/PID"),
			PIDText,
			String::from("/T"),
			String::from("/F"),
		]),
		&Hosted::Process::Cancellation::New(),
	)
	.await;

	#[cfg(not(windows))]
	let Status = Hosted::Process::Run::Await(
		&Hosted::Process::Specification::New("kill").With_Arguments([
			String::from("-TERM"),
			PIDText,
		]),
		&Hosted::Process::Cancellation::New(),
	)
	.await;

	match Status {
		Ok(Status) => Classify(PID, Status.Success, Status.ExitCode),

		Err(Error) => {
			Err(format!(
				"Task.KillProcess: failed to launch killer for pid={}: {}",
				PID, Error
			))
		},
	}
}

/// Maps a killer process outcome to `Ok(())` on success or an explicit error
/// naming the pid and exit code on failure.
pub(super) fn Classify(
	PID:u32,

	Success:bool,

	Code:Option<i32>,
) -> Result<(), String> {
	if Success {
		Ok(())
	} else {
		Err(format!(
			"Task.KillProcess: killer exited with code {:?} for pid={}",
			Code, PID
		))
	}
}

#[cfg(test)]
mod Test {
	use super::Classify;

	/// A successful killer command maps to `Ok(())`.
	#[test]
	fn SuccessfulKillIsOk() {
		assert_eq!(Classify(42, true, Some(0)), Ok(()));
	}

	/// A nonzero killer exit code maps to an error naming the pid and code.
	#[test]
	fn NonzeroKillExitIsError() {
		let Error = Classify(42, false, Some(128)).expect_err("must fail");

		assert!(Error.contains("pid=42"), "unexpected error: {}", Error);

		assert!(Error.contains("128"), "unexpected error: {}", Error);
	}

	/// A signal-terminated killer (no exit code) maps to an error.
	#[test]
	fn SignaledKillIsError() {
		let Error = Classify(7, false, None).expect_err("must fail");

		assert!(Error.contains("pid=7"), "unexpected error: {}", Error);

		assert!(Error.contains("None"), "unexpected error: {}", Error);
	}
}
