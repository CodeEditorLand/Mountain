//! # Mountain::IPC::WindServiceHandlers::Git::Shared::RunGit
//!
//! ## What this is
//!
//! Spawns `git`, registers the PID, binds the current cancellation target and
//! awaits output under a 30 s timeout (`GIT_EXEC_TIMEOUT`), returning
//! `(exit_code, stdout, stderr)`; `-1` when signalled.
//!
//! ## What it refuses
//!
//! - Spawn/wait failures: error strings; timeout: PID taken and
//!   `"git exec timed out after 30s: git …"`.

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
const GIT_EXEC_TIMEOUT:Duration = Duration::from_secs(30);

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
			// pid up in the shared registry and SIGTERMs it. One bind here
			// covers exec / clone / pull / checkout / fetch / revListCount -
			// every git operation goes through this function.
			crate::IPC::Cancellation::BindCurrent(
				crate::IPC::Cancellation::Target::Git(OperationID.to_string()),
			);
		},

		None => {},
	}

	let WaitFuture = Child.wait_with_output();

	let Output = match tokio::time::timeout(GIT_EXEC_TIMEOUT, WaitFuture).await
	{
		Ok(WaitResult) => {
			WaitResult.map_err(|Error| {
				super::ClearPID::Fn(OperationID);

				format!("git wait failed: {}", Error)
			})?
		},

		Err(_) => {
			// Timeout expired. SIGTERM the PID via the registry-aware helper
			// so the running-process accounting stays consistent; the
			// kill_on_drop(true) on the Command also covers the race where
			// the subprocess hasn't been observed yet.
			let _ = super::TakePID::Fn(OperationID);

			dev_log!(
				"git",
				"warn: [Git] exec-timeout op={} Arguments=[{}] after {}s - \
				 subprocess killed",
				OperationID,
				Args.join(" "),
				GIT_EXEC_TIMEOUT.as_secs()
			);

			return Err(format!(
				"git exec timed out after {}s: git {}",
				GIT_EXEC_TIMEOUT.as_secs(),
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
