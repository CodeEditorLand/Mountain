//! # Mountain::Command::SourceControlManagement::GetSCMStashes
//!
//! ## What this is
//!
//! Tauri command `GetSCMStashes`: lists stash entries newest first via
//! `git stash list --format=%gd%09%gs%09%ci` and returns
//! `{ stashes: [{ ref, message, date }] }`.
//!
//! ## Why it exists
//!
//! Paired with `ExecuteSCMCommand`'s `stash`/`stashPop` verbs so the SCM
//! surface can show and restore the stash stack.
//!
//! ## What it refuses
//!
//! - No open workspace folder: the `RepositoryCwd` error verbatim.
//! - Non-zero git exit: git's stderr verbatim (or an exit-code message).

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
/// Lists the stash entries of the open repository.
pub async fn GetSCMStashes(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading stashes for provider: {}",
		ProviderIdentifier
	);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec![
		"stash".into(),
		"list".into(),
		"--format=%gd%09%gs%09%ci".into(),
	];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn("scm:stashes", &Args, Some(&Cwd)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git stash list exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Stashes:Vec<Value> = Stdout
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.map(|Line| {
			let mut Field = Line.split('\t');

			let Ref = Field.next().unwrap_or("").trim().to_string();

			let Message = Field.next().unwrap_or("").trim().to_string();

			let Date = Field.next().unwrap_or("").trim().to_string();

			json!({
				"ref": Ref,
				"message": Message,
				"date": Date,
			})
		})
		.collect();

	Ok(json!({ "stashes": Stashes }))
}
