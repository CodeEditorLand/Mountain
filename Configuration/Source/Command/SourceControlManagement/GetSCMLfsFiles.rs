//! # Mountain::Command::SourceControlManagement::GetSCMLfsFiles
//!
//! ## What this is
//!
//! Tauri command `GetSCMLfsFiles`: runs `git lfs ls-files -l` and returns
//! `{ available, files: [{ oid, path, downloaded }] }`; when git-lfs is not
//! installed the command answers `{ available: false, files: [] }` instead
//! of an error.
//!
//! ## Why it exists
//!
//! The SCM surface lists LFS-tracked files and whether their content is
//! present; a repository without git-lfs must still open cleanly.
//!
//! ## What it refuses
//!
//! - No open workspace folder: the `RepositoryCwd` error verbatim.
//! - Any git failure other than a missing `lfs` subcommand: git's stderr.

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
/// Lists the LFS-tracked files of the open repository.
pub async fn GetSCMLfsFiles(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading LFS files for provider: {}",
		ProviderIdentifier
	);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec!["lfs".into(), "ls-files".into(), "-l".into()];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn("scm:lfs", &Args, Some(&Cwd)).await?;

	if ExitCode != 0 {
		let Missing = Stderr.contains("is not a git command")
			|| Stderr.contains("git-lfs");

		return match Missing {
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

			let Downloaded = Marker.contains('*');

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
						"downloaded": Downloaded,
						"oid": Oid,
						"path": Path,
					}))
				},
			}
		})
		.collect();

	Ok(json!({ "available": true, "files": Files }))
}
