//! # Mountain::Command::SourceControlManagement::GetSCMConflicts
//!
//! ## What this is
//!
//! Tauri command `GetSCMConflicts`: lists unmerged paths via
//! `git ls-files -u -z` and returns
//! `{ conflicts: [{ path, stages: [1|2|3], hasBase, hasOurs, hasTheirs }] }`
//! - one row per conflicted path with the index stages that exist
//! (`1` base, `2` ours, `3` theirs).
//!
//! ## Why it exists
//!
//! The merge-conflict view needs the conflicted paths and which sides are
//! present; without it the SCM surface could not show or resolve conflicts.
//!
//! ## What it refuses
//!
//! - No open workspace folder: the `RepositoryCwd` error verbatim.
//! - Non-zero git exit: git's stderr verbatim.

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
/// Lists the conflicted paths of the open repository.
pub async fn GetSCMConflicts(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading conflicts for provider: {}",
		ProviderIdentifier
	);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec!["ls-files".into(), "-u".into(), "-z".into()];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn("scm:conflicts", &Args, Some(&Cwd)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git ls-files -u exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	// One entry per (stage, path): `<mode> <sha> <stage>\t<path>`,
	// NUL-separated.
	let mut Rows:Vec<(String, u8)> = Vec::new();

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

	let mut Conflicts:Vec<Value> = Vec::new();

	let mut At = 0usize;

	while At < Rows.len() {
		let Path = Rows[At].0.clone();

		let mut Stages:Vec<u8> = Vec::new();

		while At < Rows.len() && Rows[At].0 == Path {
			Stages.push(Rows[At].1);

			At += 1;
		}

		Stages.sort_unstable();

		Stages.dedup();

		Conflicts.push(json!({
			"path": Path,
			"stages": Stages,
			"hasBase": Stages.contains(&1),
			"hasOurs": Stages.contains(&2),
			"hasTheirs": Stages.contains(&3),
		}));
	}

	Ok(json!({ "conflicts": Conflicts }))
}
