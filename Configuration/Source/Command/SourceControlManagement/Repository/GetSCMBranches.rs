//! # LibraryMountain::Command::SourceControlManagement::Repository::GetSCMBranches: branch list command
//!
//! ## Contract
//!
//! - `GetSCMBranches(State, ProviderIdentifier) -> Result<Value, String>`: runs
//!   `git branch -a` with
//!   `--format=%(refname:short)%09%(HEAD)%09%(upstream:short)%09%(refname)%09%
//!   (symref)` via `RunGit` and returns `{ branches: [{ isCurrent, isRemote,
//!   name, upstream }] }`.
//! - `MUST` derive `isRemote` from the full refname (`refs/remotes/`), not from
//!   an `origin/` name heuristic, and skip symbolic refs such as `origin/HEAD`
//!   whose `%(symref)` field is non-empty.
//! - Refuses a missing workspace folder via `Support::RepositoryCwd::Cwd::Fn`, `RunGit` failures,
//!   and a non-zero git exit with git's stderr (or `git branch exited with code
//!   <N>` when stderr is empty) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is only logged; the command reads the workspace
//!   repository resolved by `Support::RepositoryCwd::Cwd::Fn`.
//! - Does not resolve upstream ahead/behind counts.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	Command::SourceControlManagement::Support::RepositoryCwd::Cwd as RepositoryCwd,
	IPC::WindServiceHandlers::SourceControl::Git::Shared::RunGit,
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
		"--format=%(refname:short)%09%(HEAD)%09%(upstream:short)%09%(refname)\
		 %09%(symref)"
			.into(),
	];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn("scm:branches", &Args, Some(&Cwd)).await?;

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
		.filter_map(|Line| {
			let mut Field = Line.split('\t');

			let Name = Field.next().unwrap_or("").trim().to_string();

			let IsCurrent =
				Field.next().map(|H| H.trim() == "*").unwrap_or(false);

			let Upstream = Field
				.next()
				.map(str::trim)
				.filter(|U| !U.is_empty())
				.map(str::to_owned);

			let Ref = Field.next().unwrap_or("").trim();

			let Symref = Field.next().unwrap_or("").trim();

			// `origin/HEAD` and other symbolic refs are aliases, not branches.
			if !Symref.is_empty() {
				return None;
			}

			// The full refname distinguishes a remote-tracking branch
			// (`refs/remotes/...`) from a local branch whose short name
			// happens to contain a slash.
			let IsRemote = Ref.starts_with("refs/remotes/");

			Some(json!({
				"isCurrent": IsCurrent,
				"isRemote": IsRemote,
				"name": Name,
				"upstream": Upstream,
			}))
		})
		.collect();

	Ok(json!({ "branches": Branches }))
}
