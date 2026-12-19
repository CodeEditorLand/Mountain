//! # Mountain::Command::SourceControlManagement::ExecuteSCMCommand
//!
//! ## What this is
//!
//! Tauri command `ExecuteSCMCommand`: dispatches `commit`/`push`/`pull`/`fetch`
//! as real `git` subprocess invocations against the first workspace folder via
//! `RunGit`; success returns `{success: true, message}`.
//!
//! ## What it refuses
//!
//! - Unknown command: `"Unknown SCM command: …"`; empty commit message: error;
//!   non-zero exit: git's stderr verbatim.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Command::SourceControlManagement::RepositoryCwd,
	IPC::WindServiceHandlers::Git::Shared::RunGit,
	dev_log,
};

#[command]
/// Executes s c m command.
pub async fn ExecuteSCMCommand(
	State:State<'_, Arc<ApplicationState>>,

	CommandName:String,

	Arguments:Value,
) -> Result<Value, String> {
	dev_log!("commands", "executing SCM command: {}", CommandName);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let GitArgs:Vec<String> = match CommandName.as_str() {
		"git.commit" | "commit" => {
			let Message = M!(Arguments
				|> Str
				|> Map(str::to_owned)
				|> Or_Else(|| M!(Arguments
					|> Key("message")
					|> Texted
					|> Map(str::to_owned)))
				|> Filtered(|M| !M.is_empty())
				|> Require("commit requires a non-empty message"))?;

			vec!["commit".into(), "-m".into(), Message]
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
		RunGit::Fn(&OperationID, &GitArgs, Some(&Cwd)).await?;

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
