//! # LibraryMountain::Command::SourceControlManagement::History::GetSCMCommitHistory: commit log command
//!
//! ## Contract
//!
//! - `GetSCMCommitHistory(State, MaxCount) -> Result<Value, String>`: runs `git
//!   log -n<MaxCount> --pretty=format:%H%x09%an%x09%aI%x09%P%x09%s` via
//!   `RunGit` (default `MaxCount` 50) and returns `{ commits, maxCount }` with
//!   rows `{ author, date, hash, message, parents }`.
//! - `MUST` split each log line into at most five tab-separated fields so tabs
//!   inside the subject stay in `message`.
//! - Returns an empty `commits` list when git reports `does not have any
//!   commits yet`.
//! - Refuses a missing workspace folder via `Support::RepositoryCWD::CWD::Fn`,
//!   `RunGit` failures, and other non-zero git exits with git's stderr (or `git
//!   log exited with code <N>` when stderr is empty) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Detects the empty repository by matching git's `does not have any commits
//!   yet` stderr text.
//! - Does not paginate beyond `MaxCount` or validate that `MaxCount` is
//!   non-zero.
//! - `parents` is split on whitespace; an empty parent field yields an empty
//!   array.

#[command]
/// Returns a bounded commit log for the open repository.
///
/// # Errors
///
/// Returns an error string when no workspace folder resolves, `RunGit`
/// fails, or git exits non-zero for a reason other than an empty repository.
pub async fn GetSCMCommitHistory(
	State: State<'_, Arc<ApplicationState>>,

	MaxCount: Option<usize>,
) -> Result<Value, String> {
	let MaxCommits = MaxCount.unwrap_or(50);

	dev_log!("commands", "getting commit history, max count: {}", MaxCommits);

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args: Vec<String> = vec![
		"log".into(),
		format!("-n{}", MaxCommits),
		"--pretty=format:%H%x09%an%x09%aI%x09%P%x09%s".into(),
	];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn("scm:log", &Args, Some(&CWD)).await?;

	if ExitCode != 0 {
		// An empty repository (no HEAD yet) is a normal state for the
		// Timeline panel - return no commits rather than an error toast.
		if Stderr.contains("does not have any commits yet") {
			return Ok(
				json!({ "commits": Vec::<Value>::new(), "maxCount": MaxCommits }),
			);
		}

		return Err(if Stderr.trim().is_empty() {
			format!("git log exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Commits: Vec<Value> = Stdout
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.map(|Line| {
			let Field: Vec<&str> = Line.splitn(5, '\t').collect();

			json!({
				"author": Field.get(1).copied().unwrap_or(""),
				"date": Field.get(2).copied().unwrap_or(""),
				"hash": Field.first().copied().unwrap_or(""),
				"message": Field.get(4).copied().unwrap_or(""),
				"parents": Field
					.get(3)
					.copied()
					.unwrap_or("")
					.split_whitespace()
					.collect::<Vec<_>>(),
			})
		})
		.collect();

	Ok(json!({ "commits": Commits, "maxCount": MaxCommits }))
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
