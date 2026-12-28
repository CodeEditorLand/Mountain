//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared::RunGit::Fn::Fn: run one git subprocess
//!
//! ## Contract
//!
//! - `Fn(OperationID, Args, CWD) -> Result<(i32, String, String), String>`:
//!   runs `git` with `<Args>` in `<CWD>` and returns `(exit_code, stdout,
//!   stderr)`.
//! - With the opt-in `ReactorGitProcess` Cargo feature the invocation is
//!   admitted, bounded, tracked and cancelled by `Git::Process::Execute`
//!   (`GitProcessActor`); the return shape and error strings are unchanged.
//! - Without the feature (the default) this is the legacy direct-spawn path:
//!   spawn `git` with `kill_on_drop(true)`, register the PID in the process
//!   global registry, bind the cancellation target to `Git(OperationID)`, await
//!   output under `GitExecTimeout`, clear the PID, and return the output.
//!
//! ## Limits
//!
//! - `stdout` and `stderr` are decoded lossily and buffered with no size cap.
//! - Under `ReactorGitProcess` the deadline is one total deadline covering
//!   queue wait and execution; cancellation returns the killed-process exit
//!   code `-1` with empty streams.

/// Runs `git` with `<Args>` in `<CWD>` and returns `(exit_code, stdout,
/// stderr)` through the process actor.
///
/// # Errors
///
/// Returns an error string when the actor is closed or overloaded, when
/// spawning or waiting fails, or when the total deadline expires.
#[cfg(feature = "ReactorGitProcess")]
async fn Run_Reactor(
	OperationID:&str,

	Args:&[String],

	CWD:Option<&str>,
) -> Result<(i32, String, String), String> {

	crate::IPC::WindServiceHandlers::SourceControl::Git::Process::Execute(
		OperationID,

		Args,

		CWD,
	)
	.await
}

/// Runs `git` with `<Args>` in `<CWD>` and returns `(exit_code, stdout,
/// stderr)`.
///
/// # Errors
///
/// Returns an error string when spawning or waiting fails or when the 30 s
/// timeout expires.
#[cfg(not(feature = "ReactorGitProcess"))]
async fn Run_Legacy(
	OperationID:&str,

	Args:&[String],

	CWD:Option<&str>,
) -> Result<(i32, String, String), String> {

	dev_log!(
		"git",

		"[Git] exec-begin op={} cwd={} Arguments=[{}]",

		OperationID,

		CWD.unwrap_or("<inherit>"),

		Args.join(" ")
	);

	let WorkingDir = M!(CWD
		.map(ResolveCWD)
		|> Or(M!(std::env::current_dir() |> Default)));

	let mut Spawn = crate::ProcessManagement::HiddenCommand::Tokio("git");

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
			RegisterPID(OperationID, PID);

			// Publish the operation id so a `Cancel` envelope naming this
			// request's correlation id reaches `git:cancel`, which looks the
			// pid up in the shared registry and terminates it. One bind here
			// covers exec / clone / pull / checkout / fetch / revListCount -
			// every git operation goes through this function.
			crate::IPC::Cancellation::BindCurrent::Fn(
				crate::IPC::Cancellation::State::Target::Enum::Git(
					OperationID.to_string(),
				),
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
					ClearPID(OperationID);

					format!("git wait failed: {}", Error)
				})?
			},

			Err(_) => {
				// Timeout expired. Remove the PID from the registry so the
				// running-process accounting stays consistent; dropping the
				// wait future drops the child, whose `kill_on_drop(true)` kills
				// the subprocess and also covers the race where the subprocess
				// has not been observed yet.
				let _ = TakePID(OperationID);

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

	ClearPID(OperationID);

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

#[cfg(not(feature = "ReactorGitProcess"))]
use tokio::process::Command;

#[cfg(not(feature = "ReactorGitProcess"))]
use super::{
	super::{
		ClearPID::Fn as ClearPID,
		RegisterPID::Fn as RegisterPID,
		ResolveCWD::Fn as ResolveCWD,
		TakePID::Fn as TakePID,
	},
	GitExecTimeout::Const as GitExecTimeout,
};

#[cfg(not(feature = "ReactorGitProcess"))]
use crate::dev_log;

/// Runs `git` with `<Args>` in `<CWD>` and returns `(exit_code, stdout,
/// stderr)`.
///
/// One public export for the ARRT handler extractor: the Reactor process actor
/// path and the legacy direct-spawn path are cfg-exclusive private helpers, so
/// both plans answer the same `git:shared:runGit` wire with a single handler
/// row instead of two cfg-gated `pub fn Fn` definitions.
///
/// # Errors
///
/// Returns an error string when spawning or waiting fails, when the actor is
/// closed or overloaded, or when the 30 s timeout expires.
pub async fn Fn(
	OperationID:&str,

	Args:&[String],

	CWD:Option<&str>,
) -> Result<(i32, String, String), String> {

	#[cfg(feature = "ReactorGitProcess")]
	return Run_Reactor(OperationID, Args, CWD).await;

	#[cfg(not(feature = "ReactorGitProcess"))]
	return Run_Legacy(OperationID, Args, CWD).await;
}
