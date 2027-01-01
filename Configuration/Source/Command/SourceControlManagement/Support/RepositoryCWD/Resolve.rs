//! # LibraryMountain::Command::SourceControlManagement::Support::RepositoryCWD::Resolve: matching working directory
//!
//! ## Contract
//!
//! - `Fn(State, RootURI) -> Result<String, String>`: returns the local path of
//!   the first workspace folder whose file path and `RootURI` file path contain
//!   one another (either direction), else the first workspace folder.
//! - Refuses a missing workspace folder list or a chosen folder whose URI is
//!   not a file URI with `"No workspace folder open - SCM commands require a
//!   repository root"` (mechanism: `Result` from `ok_or_else` over
//!   `to_file_path`).
//!
//! ## Limits
//!
//! - Path containment is a plain `starts_with` on file paths, not a canonical
//!   or symlink-resolved comparison.
//! - A `RootURI` that is not a file URI matches no folder and falls back to the
//!   first folder instead of refusing.

/// Returns the working directory for SCM git subprocesses, preferring the
/// first workspace folder whose file path and `RootURI` file path contain one
/// another.
///
/// # Errors
///
/// Returns `"No workspace folder open - SCM commands require a repository
/// root"` when the chosen folder is absent or its URI is not a file URI.
pub fn Fn(
	State: &Arc<ApplicationState>,

	RootURI: Option<&url::Url>,
) -> Result<String, String> {
	let Folders = State.Workspace.GetWorkSpaceFolders();

	let Chosen = RootURI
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

use std::sync::Arc;

use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;
