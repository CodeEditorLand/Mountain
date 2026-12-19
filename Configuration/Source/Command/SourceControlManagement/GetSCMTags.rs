//! # Mountain::Command::SourceControlManagement::GetSCMTags: lists the open repository's tags
//!
//! ## Contract
//!
//! - `GetSCMTags(State, ProviderIdentifier) -> Result<Value, String>`: runs
//!   `git tag --list --sort=-creatordate` with the tab-separated format
//!   `name`, short commit, iso-strict creation date, and returns
//!   `{ tags: [{ name, commit, date }] }` newest first.
//! - Refuses a missing workspace folder or a non-file folder URI with the
//!   `RepositoryCwd::Fn` error verbatim (mechanism: `?` on `Result`).
//! - Refuses a non-zero git exit with git's trimmed stderr, or
//!   `git tag exited with code <ExitCode>` when stderr is empty (mechanism:
//!   `match` on `ExitCode`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is logged only; the working directory is the first
//!   workspace folder, resolved through `RepositoryCwd::Fn`.
//! - A line with fewer than three tab-separated fields yields empty strings for
//!   the missing fields rather than an error.
//! - Ordering is git's `-creatordate` ordering, not a re-sort here.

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
/// Lists the tags of the open repository newest first as `{ tags: [...] }`.
///
/// # Errors
///
/// Returns the `RepositoryCwd::Fn` message when no workspace folder resolves
/// to a local path, and git's trimmed stderr (or an exit-code message) when
/// `git tag --list` exits non-zero.
pub async fn GetSCMTags(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!("commands", "reading tags for provider: {}", ProviderIdentifier);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec![
		"tag".into(),
		"--list".into(),
		"--sort=-creatordate".into(),
		"--format=%(refname:short)%09%(objectname:short)%09%(creatordate:\
		 iso-strict)"
			.into(),
	];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn("scm:tags", &Args, Some(&Cwd)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git tag exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Tags:Vec<Value> = Stdout
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.map(|Line| {
			let mut Field = Line.split('\t');

			let Name = Field.next().unwrap_or("").trim().to_string();

			let Commit = Field.next().unwrap_or("").trim().to_string();

			let Date = Field.next().unwrap_or("").trim().to_string();

			json!({
				"commit": Commit,
				"date": Date,
				"name": Name,
			})
		})
		.collect();

	Ok(json!({ "tags": Tags }))
}
