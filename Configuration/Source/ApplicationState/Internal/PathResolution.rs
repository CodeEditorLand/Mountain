//! # Mountain::ApplicationState::Internal::PathResolution: memento path resolution
//!
//! ## Contract
//!
//! - `Fn(<ApplicationDataDirectory>, <IsGlobalScope>, <WorkSpaceIdentifier>) ->
//!   PathBuf`: returns `{AppData}/User/globalStorage.json` for global scope and
//!   `{AppData}/User/workspaceStorage/{sanitized-id}/storage.json` for
//!   workspace scope.
//! - `MUST` sanitise the workspace identifier to alphanumeric characters,
//!   hyphens and underscores, replacing other characters with `_`.
//!
//! ## Limits
//!
//! - Always returns a path; it does not check that the directory exists or
//!   create it.

use std::path::Path;

use crate::dev_log;

/// Resolves the memento storage file path for global or workspace scope,
/// sanitising the workspace identifier.
pub fn Fn(
	ApplicationDataDirectory:&Path,

	IsGlobalScope:bool,

	WorkSpaceIdentifier:&str,
) -> std::path::PathBuf {

	let user_storage_base_path = ApplicationDataDirectory.join("User");

	if IsGlobalScope {
		let path = user_storage_base_path.join("globalStorage.json");

		dev_log!(
			"storage",

			"[ResolveMementoStorageFilePath] Resolved global memento path: {}",

			path.display()
		);

		path
	} else {
		// Sanitize the workspace identifier to be a safe directory name
		let segment = WorkSpaceIdentifier.replace(
			|c:char| !c.is_alphanumeric() && c != '-' && c != '_',

			"_",
		);

		let path = user_storage_base_path
			.join("workspaceStorage")
			.join(&segment)
			.join("storage.json");

		dev_log!(
			"storage",

			"[ResolveMementoStorageFilePath] Resolved workspace memento path: \
			 {}",
			path.display()
		);

		path
	}
}
