//! # Mountain::Command::SourceControlManagement::CheckoutSCMBranch
//!
//! ## What this is
//!
//! Tauri command `CheckoutSCMBranch`: switches the working tree via
//! `git checkout`, relying on git's own guard for uncommitted changes; success
//! returns `{success: true, branch}`.
//!
//! ## What it refuses
//!
//! - Empty branch name: `"checkout requires a branch name"`; non-zero exit:
//!   git's stderr verbatim (or an exit-code message when stderr is empty).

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
/// Checkouts s c m branch.
pub async fn CheckoutSCMBranch(
	State:State<'_, Arc<ApplicationState>>,

	BranchName:String,
) -> Result<Value, String> {
	dev_log!("commands", "checking out branch: {}", BranchName);

	if BranchName.trim().is_empty() {
		return Err("checkout requires a branch name".to_string());
	}

	let Cwd = RepositoryCwd::Fn(State.inner())?;

	let Args:Vec<String> = vec!["checkout".into(), BranchName.clone()];

	let (ExitCode, _Stdout, Stderr) =
		RunGit::Fn("scm:checkout", &Args, Some(&Cwd)).await?;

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
