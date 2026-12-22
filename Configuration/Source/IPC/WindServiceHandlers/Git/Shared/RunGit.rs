//! # LibraryMountain::IPC::WindServiceHandlers::Git::Shared::RunGit: run one git subprocess
//!
//! ## Contract
//!
//! - `Fn(OperationID: &str, Args: &[String], Cwd: Option<&str>) -> Result<(i32,
//!   String, String), String>`: spawns `git` with `<Args>` in `<Cwd>` (or the
//!   current directory), registers the PID, binds the current cancellation
//!   target to `Target::Git`, awaits output under the 30 s `GitExecTimeout`,
//!   clears the PID, and returns `(exit_code, stdout, stderr)`; the exit code
//!   is `-1` when the child is signalled.
//! - `MUST` kill the child on drop and clear its registry entry on completion,
//!   wait error or timeout.
//! - Refuses spawn and wait failures as error strings; on timeout takes the PID
//!   and returns `"git exec timed out after 30s: git <args>"` (mechanism:
//!   `Result`/`match`).
//!
//! ## Limits
//!
//! - `stdout` and `stderr` are decoded lossily (invalid UTF-8 is replaced) and
//!   buffered in memory with no size cap.
//! - The 30 s timeout is wall-clock for the whole invocation; `Args` is joined
//!   with spaces only for logs.
//! - On timeout the process is killed when the wait future is dropped; the
//!   handler does not wait for the kill to complete.

use std::time::Duration;

use tokio::process::Command;

use crate::dev_log;

/// Upper-bound wall time for any single `git` invocation. Generous enough that
/// legitimately slow operations (large monorepo clones with credential
/// prompts, file-share-backed working copies, full-repo `log` walks) finish
/// well within budget, but tight enough that a hung subprocess - stalled on
/// a credential prompt with no TTY, a stuck index lock, or a network mount
/// that has gone unresponsive - releases the Mountain effect slot before
/// the extension host's own watchdog fires.
const GitExecTimeout:Duration = Duration::from_secs(30);

/// Runs `git` with `<Args>` in `<Cwd>` and returns `(exit_code, stdout,
/// stderr)`.
///
/// # Errors
///
/// Returns an error string when spawning or waiting fails or when the 30 s
/// timeout expires.
pub async fn Fn(
	OperationID:&str,

	Args:&[String],

	Cwd:Option<&str>,
) -> Result<(i32, String, String), String> {

	dev_log!(
		"git",

		"[Git] exec-begin op={} cwd={} Arguments=[{}]",

		OperationID,

		Cwd.unwrap_or("<inherit>"),

		Args.join(" ")
	);

	let WorkingDir = M!(Cwd
		.map(super::ResolveCwd::Fn)
		|> Or(M!(std::env::current_dir() |> Default)));

	let mut Spawn = Command::new("git");

	Spawn.args(Args).current_dir(&WorkingDir).kill_on_drop(true);

	let Child = Spawn.spawn().map_err(|Error| {
		dev_log!(
			"git",

			"[Git] exec-spawn-fail op={} Arguments=[{}] error={}",

			OperationID,

			Args.join(" "),

			Error
		);

		format!("git spawn failed: {}", Error)
	})?;

	match Child.id() {
		Some(PID) => {
			super::RegisterPID::Fn(OperationID, PID);

			// Publish the operation id so a `Cancel` envelope naming this
			// request's correlation id reaches `git:cancel`, which looks the
			// pid up in the shared registry and terminates it. One bind here
			// covers exec / clone / pull / checkout / fetch / revListCount -
			// every git operation goes through this function.
			crate::IPC::Cancellation::BindCurrent(
				crate::IPC::Cancellation::Target::Git(OperationID.to_string()),
			);
		},

		None => {},
	}

	let Output =
		match tokio::time::timeout(GitExecTimeout, Child.wait_with_output())
			.await
		{
			Ok(WaitResult) => {
				WaitResult.map_err(|Error| {
					super::ClearPID::Fn(OperationID);

					format!("git wait failed: {}", Error)
				})?
			},

			Err(_) => {
				// Timeout expired. Remove the PID from the registry so the
				// running-process accounting stays consistent; dropping the
				// wait future drops the child, whose `kill_on_drop(true)` kills
				// the subprocess and also covers the race where the subprocess
				// has not been observed yet.
				let _ = super::TakePID::Fn(OperationID);

				dev_log!(
					"git",

					"warn: [Git] exec-timeout op={} Arguments=[{}] after {}s \
					 - subprocess killed",
					OperationID,

					Args.join(" "),

					GitExecTimeout.as_secs()
				);

				return Err(format!(
					"git exec timed out after {}s: git {}",

					GitExecTimeout.as_secs(),

					Args.join(" ")
				));
			},
		};

	super::ClearPID::Fn(OperationID);

	let ExitCode = Output.status.code().unwrap_or(-1);

	let Stdout = String::from_utf8_lossy(&Output.stdout).into_owned();

	let Stderr = String::from_utf8_lossy(&Output.stderr).into_owned();

	dev_log!(
		"git",

		"[Git] exec-done op={} Arguments=[{}] exit={} stdout={}B stderr={}B",

		OperationID,

		Args.join(" "),

		ExitCode,

		Stdout.len(),

		Stderr.len()
	);

	Ok((ExitCode, Stdout, Stderr))
}
