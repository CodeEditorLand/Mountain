//! # LibraryMountain::RPC::CocoonService::SCM::GitExec: git command execution handler
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<GitExecResponse>, Status>`:
//!   runs `git` with `Request.args` in `Request.repository_path` (or the
//!   process current directory when empty) and returns `exit_code` plus
//!   `output`: stdout lines verbatim followed by stderr lines prefixed with
//!   `"stderr: "`.
//! - `MUST` report `exit_code = -1` when the process ends without an exit code
//!   (mechanism: `unwrap_or(-1)`).
//! - Refuses spawn failures with `Status::internal` `"git_exec: failed to spawn
//!   git: ..."` (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not treat a non-zero exit code as an error; it is returned in
//!   `GitExecResponse.exit_code`.
//! - Does not preserve interleaved stdout/stderr order; stderr lines are
//!   appended after all stdout lines.
//! - Does not validate `Request.args` or `Request.repository_path`.
use tonic::{Response, Status};
use Vine::Generated::{GitExecRequest, GitExecResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Runs `git` with the request arguments and returns its exit code and output
/// lines.
pub async fn Fn(
	_Service:&CocoonServiceImpl,

	Request:GitExecRequest,
) -> Result<Response<GitExecResponse>, Status> {
	dev_log!("cocoon", "[CocoonService] git_exec: {}", Request.args.join(" "));

	dev_log!(
		"git",
		"[Git] exec-begin cwd={} args=[{}]",
		match Request.repository_path.is_empty() {
			true => "<cwd>".to_string(),
			false => Request.repository_path.clone(),
		},
		Request.args.join(" ")
	);

	let WorkingDirectory = match Request.repository_path.is_empty() {
		true => M!(std::env::current_dir() |> Default),

		false => std::path::PathBuf::from(&Request.repository_path),
	};

	let Output = tokio::process::Command::new("git")
		.args(&Request.args)
		.current_dir(&WorkingDirectory)
		.output()
		.await
		.map_err(|Error| {
			dev_log!(
				"cocoon",
				"error: [CocoonService] git_exec failed to spawn: {}",
				Error
			);

			dev_log!(
				"git",
				"[Git] exec-spawn-fail cwd={:?} args=[{}] error={}",
				WorkingDirectory,
				Request.args.join(" "),
				Error
			);

			Status::internal(format!(
				"git_exec: failed to spawn git: {}",
				Error
			))
		})?;

	let ExitCode = Output.status.code().unwrap_or(-1);

	dev_log!(
		"cocoon",
		"[CocoonService] git_exec exit={} stdout={} bytes stderr={} bytes",
		ExitCode,
		Output.stdout.len(),
		Output.stderr.len()
	);

	dev_log!(
		"git",
		"[Git] exec-done args=[{}] exit={} stdout={} stderr={}",
		Request.args.join(" "),
		ExitCode,
		Output.stdout.len(),
		Output.stderr.len()
	);

	let StdoutString = String::from_utf8_lossy(&Output.stdout);

	let StderrString = String::from_utf8_lossy(&Output.stderr);

	let mut OutputLines:Vec<String> =
		StdoutString.lines().map(|L| L.to_string()).collect();

	for Line in StderrString.lines() {
		OutputLines.push(format!("stderr: {}", Line));
	}

	Ok(Response::new(GitExecResponse {
		exit_code:ExitCode,
		output:OutputLines,
	}))
}
