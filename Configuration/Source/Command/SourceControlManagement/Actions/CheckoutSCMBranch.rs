//! # LibraryMountain::Command::SourceControlManagement::Actions::CheckoutSCMBranch: branch checkout command
//!
//! ## Contract
//!
//! - `CheckoutSCMBranch(State, BranchName) -> Result<Value, String>`: refuses
//!   an empty trimmed branch name, resolves the repository directory via
//!   `Support::RepositoryCWD::CWD::Fn`, runs `git checkout <BranchName>`
//!   through `RunGit`, and returns `{ branch, success: true }` on exit code 0.
//! - Refuses an empty or whitespace-only `BranchName` with `"checkout requires
//!   a branch name"`, a missing workspace folder via
//!   `Support::RepositoryCWD::CWD::Fn`, `RunGit` spawn/wait/timeout failures,
//!   and a non-zero exit with git's stderr (or an exit-code message when stderr
//!   is empty) (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not guard uncommitted changes itself; git's own checkout guard
//!   decides.
//! - Does not prefix `--` or reject a branch name starting with `-`.

#[command]
/// Switches the working tree to `BranchName` with `git checkout`.
///
/// # Errors
///
/// Returns an error string when `BranchName` is empty or whitespace, no
/// workspace folder resolves, `RunGit` fails, or git exits non-zero.
pub async fn CheckoutSCMBranch(
	State: State<'_, Arc<ApplicationState>>,

	BranchName: String,
) -> Result<Value, String> {
	dev_log!("commands", "checking out branch: {}", BranchName);

	if BranchName.trim().is_empty() {
		return Err("checkout requires a branch name".to_string());
	}

	let CWD = RepositoryCWD::Fn(State.inner())?;

	let Args: Vec<String> = vec!["checkout".into(), BranchName.clone()];

	let (ExitCode, _Stdout, Stderr) =
		RunGit::Fn::Fn("scm:checkout", &Args, Some(&CWD)).await?;

	if ExitCode == 0 {
		Ok(json!({ "branch": BranchName, "success": true }))
	} else {
		Err(if Stderr.trim().is_empty() {
			format!("git checkout {} exited with code {}", BranchName, ExitCode)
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
