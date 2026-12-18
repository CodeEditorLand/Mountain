//! # Mountain::Command::SourceControlManagement::GetSCMRepositoryStatus
//!
//! ## What this is
//!
//! Tauri command `GetSCMRepositoryStatus`: one call answering the SCM
//! viewlet's header for the open repository - branch, detached-HEAD flag,
//! upstream ahead/behind counts, `origin` remote URL and the number of
//! changed paths from `git status --porcelain=v1`.
//!
//! ## Why it exists
//!
//! The viewlet asked several commands for what one `git status`-scale probe
//! answers; a repository with no upstream or no `origin` still has a branch
//! and a change count, so those fields degrade to zero/empty instead of
//! failing the whole call.
//!
//! ## What it refuses
//!
//! - No open workspace folder: the `RepositoryCwd` error verbatim.
//! - A repository whose `HEAD` cannot be read: the error naming the step.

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
/// Reads the SCM repository status.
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
		"repository": Cwd,
		"branch": Branch,
		"detached": Detached,
		"ahead": Ahead,
		"behind": Behind,
		"changed": Changed,
		"remote": Remote,
	}))
}
