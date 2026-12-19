//! # Mountain::Command::SourceControlManagement::GetSCMBranches: branch list command
//!
//! ## Contract
//!
//! - `GetSCMBranches(State, ProviderIdentifier) -> Result<Value, String>`:
//!   runs `git branch -a --format=%(refname:short)%09%(HEAD)%09%(upstream:short)`
//!   via `RunGit` and returns `{ branches: [{ isCurrent, isRemote, name,
//!   upstream }] }`.
//! - Refuses a missing workspace folder via `RepositoryCwd`, `RunGit`
//!   failures, and a non-zero git exit with git's stderr (or `git branch
//!   exited with code <N>` when stderr is empty) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is only logged; the command reads the workspace
//!   repository resolved by `RepositoryCwd`.
//! - `isRemote` is a heuristic: a name starting with `origin/` with no
//!   upstream; a local branch named `origin/...` without an upstream is
//!   reported as remote.
//! - Does not resolve upstream ahead/behind counts.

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
/// Lists local and remote branches of the open repository.
///
/// # Errors
///
/// Returns an error string when no workspace folder resolves, `RunGit`
/// fails, or git exits non-zero.
pub async fn GetSCMBranches(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"getting branches for provider: {}",
		ProviderIdentifier
	);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec![
		"branch".into(),
		"-a".into(),
		"--format=%(refname:short)%09%(HEAD)%09%(upstream:short)".into(),
	];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn("scm:branches", &Args, Some(&Cwd)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git branch exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Branches:Vec<Value> = Stdout
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.map(|Line| {
			let mut Field = Line.split('\t');

			let Name = Field.next().unwrap_or("").trim().to_string();

			let IsCurrent =
				Field.next().map(|H| H.trim() == "*").unwrap_or(false);

			let Upstream = Field
				.next()
				.map(str::trim)
				.filter(|U| !U.is_empty())
				.map(str::to_owned);

			// `branch -a` reports remote refs as `origin/<name>`. `isRemote`
			// treats an `origin/` prefix with no upstream as remote, so a
			// local branch named `origin/...` without an upstream is
			// misclassified.
			let IsRemote = Upstream.is_none() && Name.starts_with("origin/");

			json!({
				"isCurrent": IsCurrent,
				"isRemote": IsRemote,
				"name": Name,
				"upstream": Upstream,
			})
		})
		.collect();

	Ok(json!({ "branches": Branches }))
}
