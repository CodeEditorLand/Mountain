//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared::RunGit::Fn::Fn: run one git subprocess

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
		.map(ResolveCwd)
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

use tokio::process::Command;

use super::{
	super::{
		ClearPID::Fn as ClearPID,
		RegisterPID::Fn as RegisterPID,
		ResolveCwd::Fn as ResolveCwd,
		TakePID::Fn as TakePID,
	},
	GitExecTimeout::Const as GitExecTimeout,
};

use crate::dev_log;
