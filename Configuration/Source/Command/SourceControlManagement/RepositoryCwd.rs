//! # Mountain::Command::SourceControlManagement::RepositoryCwd
//!
//! ## What this is
//!
//! Resolves the working directory for SCM `git` subprocess commands: the
//! workspace folder whose URI matches a provider `rootUri` when one is given,
//! else the first workspace folder.
//!
//! ## What it refuses
//!
//! - No open workspace folder or a non-file URI: returns the error `"No
//!   workspace folder open - SCM commands require a repository root"`.

use std::sync::Arc;

use crate::ApplicationState::State::ApplicationState::ApplicationState;

/// Public entry point for this module.
pub fn Fn(State:&Arc<ApplicationState>) -> Result<String, String> {
	Resolve(State, None)
}

/// Resolve the working directory, preferring the workspace folder that
/// contains `RootUri` when one is supplied (multi-root repositories), and
/// falling back to the first workspace folder.
pub fn Resolve(
	State:&Arc<ApplicationState>,

	RootUri:Option<&url::Url>,
) -> Result<String, String> {
	let Folders = State.Workspace.GetWorkSpaceFolders();

	let Chosen = RootUri
		.and_then(|Wanted| {
			Folders.iter().find(|Folder| {
				Folder
					.URI
					.to_file_path()
					.ok()
					.zip(Wanted.to_file_path().ok())
					.map(|(FolderPath, WantedPath)| {
						FolderPath.starts_with(&WantedPath)
							|| WantedPath.starts_with(&FolderPath)
					})
					.unwrap_or(false)
			})
		})
		.or_else(|| Folders.first());

	Chosen
		.and_then(|Folder| Folder.URI.to_file_path().ok())
		.map(|Path| Path.to_string_lossy().into_owned())
		.ok_or_else(|| {
			"No workspace folder open - SCM commands require a repository root"
				.to_string()
		})
}
