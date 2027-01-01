//! # LibraryMountain::Command::SourceControlManagement::Actions::ExecuteSCMCommand: git verb dispatch
//!
//! ## Contract
//!
//! - `ExecuteSCMCommand(State, CommandName, Arguments) -> Result<Value,
//!   String>`: maps `CommandName` to a `git` invocation (`commit`/`git.commit`,
//!   `push`/`git.push`, `pull`/`git.pull`, `fetch`/`git.fetch`,
//!   `stash`/`git.stash`, `stashPop`/`git.stashPop`/`stash.pop`) and runs it
//!   via `RunGit` in the `Support::RepositoryCWD::CWD::Fn` directory.
//! - `commit` requires a non-empty message from `Arguments` as a JSON string or
//!   its `message` field and passes it with `-m`; `fetch` passes `--all
//!   --prune`; `stash` passes `push --include-untracked`; `stashPop` passes
//!   `stash pop`.
//! - Returns `{ message, success: true }` on exit code 0, with `message` from
//!   trimmed stdout or trimmed stderr when stdout is empty.
//! - Refuses an unknown `CommandName` with an error naming it, a missing or
//!   empty commit message (`"commit requires a non-empty message"`), a missing
//!   workspace folder via `Support::RepositoryCWD::CWD::Fn`, `RunGit` failures,
//!   and a non-zero exit with git's stderr (or an exit-code message)
//!   (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Does not pass extra `Arguments` to push, pull, fetch, stash or stashPop;
//!   those invocations are fixed.
//! - Does not validate `CommandName` against a provider; it matches the fixed
//!   verb table.
//! - Does not inspect stdout when the exit code is non-zero.

#[command]
/// Dispatches a fixed set of git verbs in the open repository.
///
/// # Errors
///
/// Returns an error string for an unknown `CommandName`, a missing or empty
/// commit message, a missing workspace folder, a `RunGit` failure, or a
/// non-zero git exit.
pub async fn ExecuteSCMCommand(
	State:State<'_, Arc<ApplicationState>>,

	CommandName:String,

	Arguments:Value,
) -> Result<Value, String> {

	dev_log!("commands", "executing SCM command: {}", CommandName);

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let GitArgs:Vec<String> = match CommandName.as_str() {
		"git.commit" | "commit" => {
			vec![
				"commit".into(),

				"-m".into(),

				M!(Arguments
				|> Str
				|> Map(str::to_owned)
				|> Or_Else(|| M!(Arguments
					|> Key("message")
					|> Texted
					|> Map(str::to_owned)))
				|> Filtered(|M| !M.is_empty())
				|> Require("commit requires a non-empty message"))?,
			]
		},

		"git.push" | "push" => vec!["push".into()],

		"git.pull" | "pull" => vec!["pull".into()],

		"git.fetch" | "fetch" => {
			vec!["fetch".into(), "--all".into(), "--prune".into()]
		},

		"git.stash" | "stash" => {
			vec!["stash".into(), "push".into(), "--include-untracked".into()]
		},

		"git.stashPop" | "stashPop" | "stash.pop" => {
			vec!["stash".into(), "pop".into()]
		},

		_ => return Err(format!("Unknown SCM command: {}", CommandName)),
	};

	let OperationID = format!("scm:{}", CommandName);

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn(&OperationID, &GitArgs, Some(&CWD)).await?;

	if ExitCode == 0 {
		Ok(json!({
			"message": if Stdout.trim().is_empty() { Stderr.trim() } else { Stdout.trim() },
			"success": true,
		}))
	} else {
		Err(if Stderr.trim().is_empty() {
			format!("git {} exited with code {}", GitArgs.join(" "), ExitCode)
		} else {
			Stderr.trim().to_string()
		})
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Command::SourceControlManagement::Support::RepositoryCWD::CWD as RepositoryCWD,
	IPC::WindServiceHandlers::SourceControl::Git::Shared::RunGit,
	dev_log,
};
