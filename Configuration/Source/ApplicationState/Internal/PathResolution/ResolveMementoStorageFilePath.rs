//! # Mountain::ApplicationState::Internal::PathResolution::ResolveMementoStorageFilePath
//!
//! ## What this is
//!
//! Resolves a memento storage file path by scope: global →
//! `{AppData}/User/globalStorage.json`; workspace →
//! `{AppData}/User/workspaceStorage/{sanitized-id}/storage.json`, sanitising
//! the workspace id to alphanumerics, hyphens and underscores.
//!
//! ## What it refuses
//!
//! - Nothing at this level: always yields a path.

use std::path::Path;

use crate::dev_log;

/// Resolves the absolute path for a Memento storage file based on scope.
/// # Arguments
/// * `ApplicationDataDirectory` - Base application data directory
/// * `IsGlobalScope` - True for global storage, false for workspace storage
/// * `WorkSpaceIdentifier` - Workspace identifier (ignored for global scope)
/// # Returns
/// PathBuf pointing to the memento storage file
/// # Behavior
/// - Global scope: `{AppData}/User/globalStorage.json`
/// - Workspace scope:
///   `{AppData}/User/workspaceStorage/{sanitized-id}/storage.json`
/// - Sanitizes workspace identifier (alphanumeric, hyphens, underscores only)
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
