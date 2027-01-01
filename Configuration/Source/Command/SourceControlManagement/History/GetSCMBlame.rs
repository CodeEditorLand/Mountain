//! # LibraryMountain::Command::SourceControlManagement::History::GetSCMBlame: per-line blame command
//!
//! ## Contract
//!
//! - `GetSCMBlame(State, Path) -> Result<Value, String>`: runs `git blame
//!   --line-porcelain -- <Path>` via `RunGit` in the
//!   `Support::RepositoryCWD::CWD::Fn` directory and returns `{ lines, path }`
//!   where each line row has `line` (1-based), `commit`, `author`, `date`,
//!   `summary` and `text`.
//! - `MUST` treat each tab-prefixed content line as the end of the current
//!   porcelain header block.
//! - Refuses a missing workspace folder via `Support::RepositoryCWD::CWD::Fn`,
//!   `RunGit` failures, and a non-zero git exit with git's stderr (or `git
//!   blame exited with code <N>` when stderr is empty) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `date` is git's raw `author-time` value (epoch seconds as text), not a
//!   formatted date.
//! - Does not validate that `Path` exists or is tracked; git's exit decides.

#[command]
/// Reads per-line blame for one file of the open repository.
///
/// # Errors
///
/// Returns an error string when no workspace folder resolves, `RunGit`
/// fails, or git exits non-zero.
pub async fn GetSCMBlame(
	State:State<'_, Arc<ApplicationState>>,

	Path:String,
) -> Result<Value, String> {

	dev_log!("commands", "reading blame for: {}", Path);

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args:Vec<String> = vec![
		"blame".into(),

		"--line-porcelain".into(),

		"--".into(),

		Path.clone(),
	];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn("scm:blame", &Args, Some(&CWD)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git blame exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let mut Lines:Vec<Value> = Vec::new();

	let mut Commit = String::new();

	let mut Author = String::new();

	let mut Date = String::new();

	let mut Summary = String::new();

	let mut LineNumber = 0u64;

	for Line in Stdout.lines() {
		if let Some(Rest) = Line.strip_prefix('\t') {
			// The content line closes the current header block.
			LineNumber += 1;

			Lines.push(json!({
				"author": Author,
				"commit": Commit,
				"date": Date,
				"line": LineNumber,
				"summary": Summary,
				"text": Rest,
			}));

			continue;
		}

		if let Some(Rest) = Line.strip_prefix("author ") {
			Author = Rest.to_string();
		} else if let Some(Rest) = Line.strip_prefix("author-time ") {
			Date = Rest.to_string();
		} else if let Some(Rest) = Line.strip_prefix("summary ") {
			Summary = Rest.to_string();
		} else if Line.len() >= 40
			&& Line.as_bytes()[..40].iter().all(|Byte| Byte.is_ascii_hexdigit())

		{
			Commit = Line[..40].to_string();
		}
	}

	Ok(json!({ "lines": Lines, "path": Path }))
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
