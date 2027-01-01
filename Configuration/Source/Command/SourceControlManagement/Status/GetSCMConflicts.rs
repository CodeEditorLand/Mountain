//! # LibraryMountain::Command::SourceControlManagement::Status::GetSCMConflicts: conflict list command
//!
//! ## Contract
//!
//! - `GetSCMConflicts(State, ProviderIdentifier) -> Result<Value, String>`:
//!   runs `git ls-files -u -z` via `RunGit` and returns `{ conflicts: [{
//!   hasBase, hasOurs, hasTheirs, path, stages }] }`, one row per conflicted
//!   path with sorted, deduplicated index stages.
//! - `MUST` read stage numbers from the third whitespace field of each
//!   NUL-separated entry and ignore entries without a tab or a positive stage.
//! - Refuses a missing workspace folder via `Support::RepositoryCWD::CWD::Fn`,
//!   `RunGit` failures, and a non-zero git exit with git's stderr (or `git
//!   ls-files -u exited with code <N>` when stderr is empty) (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is only logged; the command reads the workspace
//!   repository resolved by `Support::RepositoryCWD::CWD::Fn`.
//! - Does not resolve conflict contents or markers; only index stage presence.

#[command]
/// Lists conflicted paths and their index stages for the open repository.
///
/// # Errors
///
/// Returns an error string when no workspace folder resolves, `RunGit`
/// fails, or git exits non-zero.
pub async fn GetSCMConflicts(
	State: State<'_, Arc<ApplicationState>>,

	ProviderIdentifier: String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading conflicts for provider: {}",
		ProviderIdentifier
	);

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args: Vec<String> = vec!["ls-files".into(), "-u".into(), "-z".into()];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn("scm:conflicts", &Args, Some(&CWD)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git ls-files -u exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	// One entry per (stage, path): `<mode> <sha> <stage>\t<path>`,
	// NUL-separated.
	let mut Rows: Vec<(String, u8)> = Vec::new();

	for Entry in Stdout.split('\0') {
		if Entry.is_empty() {
			continue;
		}

		let Some((Head, Path)) = Entry.split_once('\t') else {
			continue;
		};

		let Stage = Head
			.split_whitespace()
			.nth(2)
			.and_then(|Each| Each.parse::<u8>().ok())
			.unwrap_or(0);

		if Stage > 0 && !Path.is_empty() {
			Rows.push((Path.to_string(), Stage));
		}
	}

	Rows.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let mut Conflicts: Vec<Value> = Vec::new();

	let mut At = 0usize;

	while At < Rows.len() {
		let Path = Rows[At].0.clone();

		let mut Stages: Vec<u8> = Vec::new();

		while At < Rows.len() && Rows[At].0 == Path {
			Stages.push(Rows[At].1);

			At += 1;
		}

		Stages.sort_unstable();

		Stages.dedup();

		Conflicts.push(json!({
			"hasBase": Stages.contains(&1),
			"hasOurs": Stages.contains(&2),
			"hasTheirs": Stages.contains(&3),
			"path": Path,
			"stages": Stages,
		}));
	}

	Ok(json!({ "conflicts": Conflicts }))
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
