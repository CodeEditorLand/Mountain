//! # LibraryMountain::Command::SourceControlManagement::Repository::GetSCMLfsFiles: LFS files command
//!
//! ## Contract
//!
//! - `GetSCMLfsFiles(State, ProviderIdentifier) -> Result<Value, String>`: runs
//!   `git lfs ls-files -l` via `RunGit` and returns `{ available: true, files:
//!   [{ downloaded, oid, path }] }`.
//! - Returns `{ available: false, files: [] }` when stderr reports a missing
//!   git-lfs (`is not a git command` or contains `git-lfs`).
//! - Refuses a missing workspace folder via `Support::RepositoryCWD::CWD::Fn`,
//!   `RunGit` failures, and any other non-zero git exit with git's stderr (or
//!   `git lfs ls-files exited with code <N>` when stderr is empty) (mechanism:
//!   `Result` and `match`).
//!
//! ## Limits
//!
//! - Detects a missing git-lfs by stderr text, so another error mentioning
//!   `git-lfs` is reported as unavailable.
//! - `ProviderIdentifier` is only logged; the command reads the workspace
//!   repository resolved by `Support::RepositoryCWD::CWD::Fn`.
//! - Does not verify OID content beyond git-lfs's status marker (`*` means
//!   downloaded).

#[command]
/// Lists LFS-tracked files and their download state for the open repository.
///
/// # Errors
///
/// Returns an error string when no workspace folder resolves, `RunGit`
/// fails, or git exits non-zero for a reason other than missing git-lfs.
pub async fn GetSCMLfsFiles(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"reading LFS files for provider: {}",

		ProviderIdentifier
	);

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args:Vec<String> = vec!["lfs".into(), "ls-files".into(), "-l".into()];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn("scm:lfs", &Args, Some(&CWD)).await?;

	if ExitCode != 0 {
		return match Stderr.contains("is not a git command")

			|| Stderr.contains("git-lfs")

		{
			true => Ok(json!({ "available": false, "files": [] })),

			false => {
				Err(if Stderr.trim().is_empty() {
					format!("git lfs ls-files exited with code {}", ExitCode)
				} else {
					Stderr.trim().to_string()
				})
			},
		};
	}

	let Files:Vec<Value> = Stdout
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.filter_map(|Line| {
			let mut Field = Line.split_whitespace();

			let Oid = Field.next()?.to_string();

			// The status column is `*` (downloaded) or `-` (pointer only).
			let Marker = Field.next().unwrap_or("-");

			// The path is the rest of the line so paths with spaces survive.
			let Path = Line
				.splitn(3, char::is_whitespace)
				.nth(2)
				.map(str::trim)
				.unwrap_or("")
				.to_string();

			match Path.is_empty() {
				true => None,

				false => {
					Some(json!({
						"downloaded": Marker.contains('*'),
						"oid": Oid,
						"path": Path,
					}))
				},
			}
		})
		.collect();

	Ok(json!({ "available": true, "files": Files }))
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
