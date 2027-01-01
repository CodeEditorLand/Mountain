//! # LibraryMountain::Command::SourceControlManagement::Repository::GetSCMSubmodules: lists the open repository's submodules
//!
//! ## Contract
//!
//! - `GetSCMSubmodules(State, ProviderIdentifier) -> Result<Value, String>`:
//!   runs `git submodule status --recursive` in the workspace folder and
//!   returns `{ submodules: [{ path, commit, ref, state }] }`.
//! - `state` is `uninitialized` for a `-` prefix, `modified` for a `+` prefix
//!   and `initialized` for every other prefix, including `U` (mechanism:
//!   `match` on the first character).
//! - `ref` is the parenthesised text of the line, or `null` when the line has
//!   no `(...)` pair.
//! - Refuses a missing workspace folder or a non-file folder URI with the
//!   `Support::RepositoryCWD::CWD::Fn` error verbatim (mechanism: `?` on
//!   `Result`).
//! - Refuses a non-zero git exit with git's trimmed stderr, or `git submodule
//!   status exited with code <ExitCode>` when stderr is empty (mechanism:
//!   `match` on `ExitCode`).
//!
//! ## Limits
//!
//! - `ProviderIdentifier` is logged only; the working directory is the first
//!   workspace folder, resolved through `Support::RepositoryCWD::CWD::Fn`.
//! - A `U` (merge-conflict) prefix is reported as `initialized`; only `-` and
//!   `+` map to their own states.
//! - A line missing its commit or path field yields an empty string in that
//!   field rather than an error.

#[command]
/// Lists the submodules of the open repository as `{ submodules: [...] }`.
///
/// # Errors
///
/// Returns the `Support::RepositoryCWD::CWD::Fn` message when no workspace
/// folder resolves to a local path, and git's trimmed stderr (or an exit-code
/// message) when `git submodule status --recursive` exits non-zero.
pub async fn GetSCMSubmodules(
	State: State<'_, Arc<ApplicationState>>,

	ProviderIdentifier: String,
) -> Result<Value, String> {
	dev_log!(
		"commands",
		"reading submodules for provider: {}",
		ProviderIdentifier
	);

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args: Vec<String> =
		vec!["submodule".into(), "status".into(), "--recursive".into()];

	let (ExitCode, Stdout, Stderr) =
		RunGit::Fn::Fn("scm:submodules", &Args, Some(&CWD)).await?;

	if ExitCode != 0 {
		return Err(if Stderr.trim().is_empty() {
			format!("git submodule status exited with code {}", ExitCode)
		} else {
			Stderr.trim().to_string()
		});
	}

	let Submodules: Vec<Value> = Stdout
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

			json!({
				"commit": Field.next().unwrap_or("").to_string(),
				"path": Field.next().unwrap_or("").to_string(),
				"ref": Line
				.find('(')
				.and_then(|Start| {
					Line.find(')').map(|End| &Line[Start + 1..End])
				})
				.map(str::to_string),
				"state": State,
			})
		})
		.collect();

	Ok(json!({ "submodules": Submodules }))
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
