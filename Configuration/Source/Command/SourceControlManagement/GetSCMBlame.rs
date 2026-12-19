//! # Mountain::Command::SourceControlManagement::GetSCMBlame
//!
//! ## What this is
//!
//! Tauri command `GetSCMBlame`: runs `git blame --line-porcelain -- <path>`
//! for one file of the open repository and returns
//! `{ path, lines: [{ line, commit, author, date, summary }] }` - one row per
//! source line, numbered from 1.
//!
//! ## Why it exists
//!
//! The SCM surface's blame/inline-annotation view asks per file; without this
//! command blame was unavailable.
//!
//! ## What it refuses
//!
//! - No open workspace folder: the `RepositoryCwd` error verbatim.
//! - Non-zero git exit (untracked file, unknown path): git's stderr verbatim.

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
/// Reads per-line blame for one file of the open repository.
pub async fn GetSCMBlame(
	State:State<'_, Arc<ApplicationState>>,

	Path:String,
) -> Result<Value, String> {
	dev_log!("commands", "reading blame for: {}", Path);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec![
		"blame".into(),
		"--line-porcelain".into(),
		"--".into(),
		Path.clone(),
	];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn("scm:blame", &Args, Some(&Cwd)).await?;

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
