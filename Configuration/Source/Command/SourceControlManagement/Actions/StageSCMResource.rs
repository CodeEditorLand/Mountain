//! # LibraryMountain::Command::SourceControlManagement::Actions::StageSCMResource: stages or unstages one SCM resource
//!
//! ## Contract
//!
//! - `StageSCMResource(State, ResourceURI, Staged) -> Result<Value, String>`:
//!   runs `git add -- <Path>` when `Staged` is true and `git restore --staged
//!   -- <Path>` when false, and answers `{ "success": true }` on exit code 0.
//! - `MUST` pass `--` before `<Path>` so a flag-like path is not parsed as an
//!   option.
//! - `<Path>` is the local path of a `file://` URI, or `ResourceURI` verbatim when
//!   it is not a `file://` URI.
//! - Refuses an empty or whitespace-only `ResourceURI` with `"stage requires a
//!   resource path"` (mechanism: `if` guard returning `Err`).
//! - Refuses a missing workspace folder with the
//!   `Support::RepositoryCWD::CWD::Fn` error verbatim, and a non-zero git exit
//!   with git's trimmed stderr or `git <Args> exited with code <ExitCode>`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A `file://` URI that fails to parse or convert to a local path is passed
//!   to git unchanged rather than refused.
//! - The working directory is the first workspace folder; no provider root is
//!   consulted.
//! - Nothing about the index is reported beyond the boolean success.

#[command]
/// Stages (`Staged` true) or unstages (`Staged` false) one SCM resource.
///
/// # Errors
///
/// Returns `"stage requires a resource path"` for an empty `ResourceURI`, the
/// `Support::RepositoryCWD::CWD::Fn` message when no workspace folder resolves,
/// and git's trimmed stderr (or an exit-code message) when the git call exits
/// non-zero.
pub async fn StageSCMResource(
	State:State<'_, Arc<ApplicationState>>,

	ResourceURI:String,

	Staged:bool,
) -> Result<Value, String> {

	dev_log!(
		"commands",

		"staging resource: {}, staged: {}",

		ResourceURI,

		Staged
	);

	if ResourceURI.trim().is_empty() {
		return Err("stage requires a resource path".to_string());
	}

	let Path = if ResourceURI.starts_with("file://") {
		url::Url::parse(&ResourceURI)
			.ok()
			.and_then(|U| U.to_file_path().ok())
			.map(|P| P.to_string_lossy().into_owned())
			.unwrap_or(ResourceURI.clone())
	} else {
		ResourceURI.clone()
	};

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args:Vec<String> = if Staged {
		vec!["add".into(), "--".into(), Path.clone()]
	} else {
		vec!["restore".into(), "--staged".into(), "--".into(), Path.clone()]
	};

	let (ExitCode, _Stdout, Stderr) =
		RunGit::Fn::Fn("scm:stage", &Args, Some(&CWD)).await?;

	if ExitCode == 0 {
		// Runtime effect ledger: a successful stage is one user-visible
		// FileStaged effect correlated by the staged path. Unstage restores
		// the index and is not a staged-file effect.
		if Staged {
			Common::Effect::Ledger::Record(
				Common::Effect::Ledger::Kind::FileStaged,

				&Path,

				&Path,
			);
		}

		Ok(json!({ "success": true }))
	} else {
		Err(if Stderr.trim().is_empty() {
			format!("git {} exited with code {}", Args.join(" "), ExitCode)
		} else {
			Stderr.trim().to_string()
		})
	}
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
