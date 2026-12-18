//! # Mountain::Command::SourceControlManagement::GetSCMTags
//!
//! ## What this is
//!
//! Tauri command `GetSCMTags`: lists tags for the open repository newest
//! first via `git tag --list --sort=-creatordate` with a tab-separated format
//! (name, short commit, creation date) and returns
//! `{ tags: [{ name, commit, date }] }`.
//!
//! ## Why it exists
//!
//! The SCM viewlet's branch/tag picker asks for tags alongside branches;
//! without this command the tag list stayed empty.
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
/// Lists the tags of the open repository.
pub async fn GetSCMTags(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading tags for provider: {}",
		ProviderIdentifier
	);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec![
		"tag".into(),
		"--list".into(),
		"--sort=-creatordate".into(),
		"--format=%(refname:short)%09%(objectname:short)%09%(creatordate:iso-strict)"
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
				"name": Name,
				"commit": Commit,
				"date": Date,
			})
		})
		.collect();

	Ok(json!({ "tags": Tags }))
}
