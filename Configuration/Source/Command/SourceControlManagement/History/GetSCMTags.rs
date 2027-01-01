//! # LibraryMountain::Command::SourceControlManagement::History::GetSCMTags: lists the open repository's tags
//!
//! ## Contract
//!
//! - `GetSCMTags(State, ProviderIdentifier) -> Result<Value, String>`: runs
//!   `git tag --list --sort=-creatordate` with the tab-separated format `name`,
//!   short commit, iso-strict creation date, and returns `{ tags: [{ name,
//!   commit, date }] }` newest first.
//! - Refuses a missing workspace folder or a non-file folder URI with the
//!   `Support::RepositoryCWD::CWD::Fn` error verbatim (mechanism: `?` on
//!   `Result`).
//! - Refuses a non-zero git exit with git's trimmed stderr, or `git tag exited
//!   with code <ExitCode>` when stderr is empty (mechanism: `match` on
//!   `ExitCode`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is logged only; the working directory is the first
//!   workspace folder, resolved through `Support::RepositoryCWD::CWD::Fn`.
//! - A line with fewer than three tab-separated fields yields empty strings for
//!   the missing fields rather than an error.
//! - Ordering is git's `-creatordate` ordering, not a re-sort here.

#[command]
/// Lists the tags of the open repository newest first as `{ tags: [...] }`.
///
/// # Errors
///
/// Returns the `Support::RepositoryCWD::CWD::Fn` message when no workspace
/// folder resolves to a local path, and git's trimmed stderr (or an exit-code
/// message) when `git tag --list` exits non-zero.
pub async fn GetSCMTags(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {

	dev_log!("commands", "reading tags for provider: {}", ProviderIdentifier);

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args:Vec<String> = vec![
		"tag".into(),

		"--list".into(),

		"--sort=-creatordate".into(),

		"--format=%(refname:short)%09%(objectname:short)%09%(creatordate:\
		 iso-strict)"
			.into(),
	];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn("scm:tags", &Args, Some(&CWD)).await?;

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

			json!({
				"commit": Field.next().unwrap_or("").trim().to_string(),
				"date": Field.next().unwrap_or("").trim().to_string(),
				"name": Name,
			})
		})
		.collect();

	Ok(json!({ "tags": Tags }))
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
