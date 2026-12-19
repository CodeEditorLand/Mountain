//! # Mountain::Command::SourceControlManagement::GetSCMRepositoryStatus: repository status
//!
//! ## Contract
//!
//! - `GetSCMRepositoryStatus(State, ProviderIdentifier) -> Result<Value,
//!   String>`: resolves the repository via `RepositoryCwd`, reads the current
//!   branch with `git rev-parse --abbrev-ref HEAD`, and returns `{ ahead,
//!   behind, branch, changed, detached, remote, repository }`.
//! - `MUST` set `detached` when the branch name is `HEAD`.
//! - Reads ahead/behind with `git rev-list --left-right --count
//!   @{upstream}...HEAD`, the changed count with `git status --porcelain=v1`,
//!   and the `origin` URL with `git remote get-url origin`; each probe
//!   degrades to `0`/`0`/`0`/`null` when it fails.
//! - Refuses a missing workspace folder via `RepositoryCwd`, `RunGit`
//!   failures, and a non-zero `rev-parse` exit with git's stderr (or `git
//!   rev-parse exited with code <N>` when stderr is empty) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is only logged; the command reads the workspace
//!   repository resolved by `RepositoryCwd`.
//! - The ahead/behind, changed-count and remote probes never fail the call;
//!   failures degrade to zero or `null`.
//! - Does not report per-remote status or submodule state.
//!
//! Because: the SCM viewlet header needs branch, counts and remote from one
//! call, and a missing upstream or origin degrades instead of failing it.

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
/// Reads branch, ahead/behind counts, changed count and `origin` URL for the
/// open repository.
///
/// # Errors
///
/// Returns an error string when no workspace folder resolves, `RunGit`
/// fails, or `git rev-parse` exits non-zero.
pub async fn GetSCMRepositoryStatus(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading repository status for provider: {}",
		ProviderIdentifier
	);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let BranchArgs:Vec<String> =
		vec!["rev-parse".into(), "--abbrev-ref".into(), "HEAD".into()];

	let (BranchExit, BranchOut, BranchErr) =
		RunGit::Fn("scm:status:branch", &BranchArgs, Some(&Cwd)).await?;

	if BranchExit != 0 {
		return Err(if BranchErr.trim().is_empty() {
			format!("git rev-parse exited with code {}", BranchExit)
		} else {
			BranchErr.trim().to_string()
		});
	}

	let Branch = BranchOut.trim().to_string();

	let Detached = Branch == "HEAD";

	let CountArgs:Vec<String> = vec![
		"rev-list".into(),
		"--left-right".into(),
		"--count".into(),
		"@{upstream}...HEAD".into(),
	];

	let (Behind, Ahead) =
		match RunGit::Fn("scm:status:count", &CountArgs, Some(&Cwd)).await {
			Ok((0, Out, _)) => {
				let mut Field = Out.split_whitespace();

				let Behind = Field
					.next()
					.and_then(|Each| Each.parse::<u64>().ok())
					.unwrap_or(0);

				let Ahead = Field
					.next()
					.and_then(|Each| Each.parse::<u64>().ok())
					.unwrap_or(0);

				(Behind, Ahead)
			},

			_ => (0, 0),
		};

	let StatusArgs:Vec<String> = vec!["status".into(), "--porcelain=v1".into()];

	let Changed =
		match RunGit::Fn("scm:status:porcelain", &StatusArgs, Some(&Cwd)).await
		{
			Ok((0, Out, _)) => {
				Out.lines().filter(|Line| !Line.trim().is_empty()).count()
			},

			_ => 0,
		};

	let RemoteArgs:Vec<String> =
		vec!["remote".into(), "get-url".into(), "origin".into()];

	let Remote =
		match RunGit::Fn("scm:status:remote", &RemoteArgs, Some(&Cwd)).await {
			Ok((0, Out, _)) => {
				let Url = Out.trim();

				match Url.is_empty() {
					true => None,

					false => Some(Url.to_string()),
				}
			},

			_ => None,
		};

	Ok(json!({
		"ahead": Ahead,
		"behind": Behind,
		"branch": Branch,
		"changed": Changed,
		"detached": Detached,
		"remote": Remote,
		"repository": Cwd,
	}))
}
