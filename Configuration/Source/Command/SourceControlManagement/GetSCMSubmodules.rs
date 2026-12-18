//! # Mountain::Command::SourceControlManagement::GetSCMSubmodules
//!
//! ## What this is
//!
//! Tauri command `GetSCMSubmodules`: runs `git submodule status --recursive`
//! and returns `{ submodules: [{ path, commit, ref, state }] }` where `state`
//! is `initialized` (a space prefix), `uninitialized` (`-` prefix) or
//! `modified` (`+` prefix).
//!
//! ## Why it exists
//!
//! The SCM surface lists submodules for the repository; without this command
//! the submodule section stayed empty.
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
/// Lists the submodules of the open repository.
pub async fn GetSCMSubmodules(
	State:State<'_, Arc<ApplicationState>>,

	ProviderIdentifier:String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading submodules for provider: {}",
		ProviderIdentifier
	);

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> =
		vec!["submodule".into(), "status".into(), "--recursive".into()];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn("scm:submodules", &Args, Some(&Cwd)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git submodule status exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Submodules:Vec<Value> = Stdout
		.lines()
		.filter(|Line| !Line.trim().is_empty())
		.map(|Line| {
			let State = match Line.chars().next() {
				Some('-') => "uninitialized",

				Some('+') => "modified",

				_ => "initialized",
			};

			let Rest = Line.trim_start_matches([' ', '-', '+', 'U']);

			let mut Field = Rest.split_whitespace();

			let Commit = Field.next().unwrap_or("").to_string();

			let Path = Field.next().unwrap_or("").to_string();

			let Ref = Line
				.find('(')
				.and_then(|Start| {
					Line.find(')').map(|End| &Line[Start + 1..End])
				})
				.map(str::to_string);

			json!({
				"path": Path,
				"commit": Commit,
				"ref": Ref,
				"state": State,
			})
		})
		.collect();

	Ok(json!({ "submodules": Submodules }))
}
