//! # LibraryMountain::Command::SourceControlManagement::History::GetSCMStashes: stash list command
//!
//! ## Contract
//!
//! - `GetSCMStashes(State, ProviderIdentifier) -> Result<Value, String>`: runs
//!   `git stash list --format=%gd%09%gs%09%ci` via `RunGit` and returns `{
//!   stashes: [{ date, message, ref }] }`.
//! - Refuses a missing workspace folder via `Support::RepositoryCWD::CWD::Fn`,
//!   `RunGit` failures, and a non-zero git exit with git's stderr (or `git
//!   stash list exited with code <N>` when stderr is empty) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is only logged; the command reads the workspace
//!   repository resolved by `Support::RepositoryCWD::CWD::Fn`.
//! - Does not inspect stash contents or restore entries; `ExecuteSCMCommand`
//!   owns the `stash` and `stashPop` verbs.

#[command]
/// Lists the stash entries of the open repository.
///
/// # Errors
///
/// Returns an error string when no workspace folder resolves, `RunGit`
/// fails, or git exits non-zero.
pub async fn GetSCMStashes(
	State: State<'_, Arc<ApplicationState>>,

	ProviderIdentifier: String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading stashes for provider: {}",
		ProviderIdentifier
	);

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args: Vec<String> =
		vec!["stash".into(), "list".into(), "--format=%gd%09%gs%09%ci".into()];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn("scm:stashes", &Args, Some(&CWD)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git stash list exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Stashes: Vec<Value> = Stdout
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.map(|Line| {
			let mut Field = Line.split('\t');

			let Ref = Field.next().unwrap_or("").trim().to_string();

			let Message = Field.next().unwrap_or("").trim().to_string();

			json!({
				"date": Field.next().unwrap_or("").trim().to_string(),
				"message": Message,
				"ref": Ref,
			})
		})
		.collect();

	Ok(json!({ "stashes": Stashes }))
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
