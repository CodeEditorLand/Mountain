//! # LibraryMountain::Command::SourceControlManagement::Status::GetSCMChangedFiles: changed files command
//!
//! ## Contract
//!
//! - `GetSCMChangedFiles(State, ProviderIdentifier) -> Result<Value, String>`:
//!   runs `git status --porcelain=v1` via `RunGit` and returns `{ files,
//!   repository }` with one row per changed path: `path`, `status`, `staged`,
//!   `unstaged`, `untracked`. The `#[command]` function keeps its wire name.
//! - `MUST` derive `staged` from a non-space, non-`?` first status column,
//!   `unstaged` from a non-space second column, and `untracked` from `??`.
//! - `MUST` name the new path for rename/copy rows (`old -> new`).
//! - `MUST` unquote C-style quoted paths emitted by git and recognise the
//!   rename arrow only outside a quoted path (mechanism:
//!   `Support::Porcelain::RenameTarget::Fn` then
//!   `Support::Porcelain::Unquote::Fn`).
//! - Refuses a missing workspace folder via `Support::RepositoryCWD::CWD::Fn`,
//!   `RunGit` failures, and a non-zero git exit with git's stderr (or `git
//!   status exited with code <N>` when stderr is empty) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is only logged; the command reads the workspace
//!   repository resolved by `Support::RepositoryCWD::CWD::Fn`.
//! - Skips lines shorter than three bytes and rows whose path is empty.
//! - A malformed quoted path (no closing quote) is returned with its quotes
//!   intact rather than refused.

#[command]
/// Lists changed paths of the open repository from `git status
/// --porcelain=v1`.
///
/// # Errors
///
/// Returns an error string when no workspace folder resolves, `RunGit`
/// fails, or git exits non-zero.
pub async fn GetSCMChangedFiles(
	State: State<'_, Arc<ApplicationState>>,

	ProviderIdentifier: String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading changed files for provider: {}",
		ProviderIdentifier
	);

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args: Vec<String> = vec!["status".into(), "--porcelain=v1".into()];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn("scm:changed", &Args, Some(&CWD)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git status exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Files: Vec<Value> = Stdout
		.lines()
		.filter(|Line| Line.len() >= 3)
		.filter_map(|Line| {
			let Bytes = Line.as_bytes();

			let Staged = Bytes[0] != b' ' && Bytes[0] != b'?';

			let Unstaged = Bytes[1] != b' ';

			let Untracked = Bytes[0] == b'?' && Bytes[1] == b'?';

			let Status =
				String::from_utf8_lossy(&Bytes[..2]).trim().to_string();

			// Renames/copies carry `old -> new`; the row names the new path.
			let Path = Unquote::Fn(RenameTarget::Fn(Line[3..].trim()));

			match Path.is_empty() {
				true => None,

				false => {
					Some(json!({
						"path": Path,
						"staged": Staged,
						"status": Status,
						"unstaged": Unstaged,
						"untracked": Untracked,
					}))
				},
			}
		})
		.collect();

	Ok(json!({ "files": Files, "repository": CWD }))
}

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::{State, command};

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Command::SourceControlManagement::Support::{
		Porcelain::{RenameTarget, Unquote},
		RepositoryCWD::CWD as RepositoryCWD,
	},
	IPC::WindServiceHandlers::SourceControl::Git::Shared::RunGit,
	dev_log,
};
