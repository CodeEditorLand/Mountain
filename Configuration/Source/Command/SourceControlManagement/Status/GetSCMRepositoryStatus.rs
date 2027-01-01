//! # LibraryMountain::Command::SourceControlManagement::Status::GetSCMRepositoryStatus: repository status
//!
//! ## Contract
//!
//! - `GetSCMRepositoryStatus(State, ProviderIdentifier) -> Result<Value,
//!   String>`: resolves the repository via `Support::RepositoryCWD::CWD::Fn`,
//!   reads the current branch with `git rev-parse --abbrev-ref HEAD`, and
//!   returns `{ ahead, behind, branch, changed, detached, remote, repository
//!   }`.
//! - `MUST` set `detached` when the branch name is `HEAD`.
//! - Reads ahead/behind with `git rev-list --left-right --count
//!   @{upstream}...HEAD`, the changed count with `git status --porcelain=v1`,
//!   and the `origin` URL with `git remote get-url origin`; each probe degrades
//!   to `0`/`0`/`0`/`null` when it fails.
//! - Refuses a missing workspace folder via `Support::RepositoryCWD::CWD::Fn`,
//!   `RunGit` failures, and a non-zero `rev-parse` exit with git's stderr (or
//!   `git rev-parse exited with code <N>` when stderr is empty) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is only logged; the command reads the workspace
//!   repository resolved by `Support::RepositoryCWD::CWD::Fn`.
//! - The ahead/behind, changed-count and remote probes never fail the call;
//!   failures degrade to zero or `null`.
//! - Does not report per-remote status or submodule state.
//!
//! Because: the SCM viewlet header needs branch, counts and remote from one
//! call, and a missing upstream or origin degrades instead of failing it.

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

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let BranchArgs:Vec<String> =
		vec!["rev-parse".into(), "--abbrev-ref".into(), "HEAD".into()];

	let (BranchExit, BranchOut, BranchErr) =
		RunGit::Fn::Fn("scm:status:branch", &BranchArgs, Some(&CWD)).await?;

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

	let (Behind, Ahead) = match RunGit::Fn::Fn(
		"scm:status:count",

		&CountArgs,

		Some(&CWD),
	)
	.await
	{
		Ok((0, Out, _)) => {
			let mut Field = Out.split_whitespace();

			(
				Field
					.next()
					.and_then(|Each| Each.parse::<u64>().ok())
					.unwrap_or(0),

				Field
					.next()
					.and_then(|Each| Each.parse::<u64>().ok())
					.unwrap_or(0),
			)
		},

		_ => (0, 0),
	};

	let StatusArgs:Vec<String> = vec!["status".into(), "--porcelain=v1".into()];

	let RemoteArgs:Vec<String> =
		vec!["remote".into(), "get-url".into(), "origin".into()];

	Ok(json!({
		"ahead": Ahead,
		"behind": Behind,
		"branch": Branch,
		"changed": (match RunGit::Fn::Fn("scm:status:porcelain", &StatusArgs, Some(&CWD)).await
		{
			Ok((0, Out, _)) => {
				Out.lines().filter(|Line| !Line.trim().is_empty()).count()
			},

			_ => 0,
		}),
		"detached": Detached,
		"remote": (match RunGit::Fn::Fn("scm:status:remote", &RemoteArgs, Some(&CWD)).await {
			Ok((0, Out, _)) => {
				let URL = Out.trim();

				match URL.is_empty() {
					true => None,

					false => Some(URL.to_string()),
				}
			},

			_ => None,
		}),
		"repository": CWD,
	}))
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
