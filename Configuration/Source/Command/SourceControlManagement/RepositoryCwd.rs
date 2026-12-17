//! # Mountain::Command::SourceControlManagement::RepositoryCwd
//!
//! ## What this is
//!
//! Resolves the working directory for SCM `git` subprocess commands: the
//! first workspace folder's filesystem path (multi-root selection by provider
//! `rootUri` is future work).
//!
//! ## What it refuses
//!
//! - No open workspace folder or a non-file URI: returns the error `"No
//!   workspace folder open - SCM commands require a repository root"`.

use std::sync::Arc;

use crate::ApplicationState::State::ApplicationState::ApplicationState;

/// Public entry point for this module.
pub fn Fn(State:&Arc<ApplicationState>) -> Result<String, String> {
	State
		.Workspace
		.GetWorkSpaceFolders()
		.first()
		.and_then(|Folder| Folder.URI.to_file_path().ok())
		.map(|Path| Path.to_string_lossy().into_owned())
		.ok_or_else(|| {
			"No workspace folder open - SCM commands require a repository root"
				.to_string()
		})
}
