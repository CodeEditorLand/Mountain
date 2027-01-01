//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::ParseWorkspaceFile: parse a workspace document
//!
//! ## Contract
//!
//! - `Fn(<Contents>, <ConfigurationPath>) -> Option<Struct>`: parses a
//!   `.code-workspace` JSON document, resolves its `folders` entries against
//!   the workspace file's `file:` URI through `ToWorkspaceFolders::Fn`, and
//!   returns the resolved folders plus the workspace name (the file stem with
//!   the `.code-workspace` suffix removed).
//! - Refuses malformed JSON and a configuration path that cannot become a
//!   `file:` URI (mechanism: `serde_json::from_str` and `Url::from_file_path`).
//!   Folder entries without a usable `path`/`uri` are dropped by
//!   `ToWorkspaceFolders` rather than rejecting the whole document.
//!
//! ## Limits
//!
//! - Parses strict JSON (comments and trailing commas are rejected), matching
//!   the `Workspaces:EnterWorkSpace` reader.
//! - Does not validate that resolved folders exist on disk.
//! - `ConfigurationURI` preserves the workspace file's `file:` URI for callers
//!   that need to identify or broadcast the workspace.

/// A parsed `.code-workspace` document.
pub struct WorkspaceProviderParseWorkspaceFile {
	/// The `file:` URI of the workspace configuration file.
	pub ConfigurationURI: Url,

	/// The resolved folders, in document order.
	pub Folders: Vec<Folder::ToWorkspaceFoldersFolder>,

	/// The display name derived from the workspace file stem.
	pub Name: String,
}

/// Parses one `.code-workspace` document and resolves its folders.
pub fn Fn(
	Contents: &str,

	ConfigurationPath: &Path,
) -> Option<WorkspaceProviderParseWorkspaceFile> {
	let Document: Value = serde_json::from_str(Contents).ok()?;

	let ConfigurationURI = Url::from_file_path(ConfigurationPath).ok()?;

	let Folders = ToWorkspaceFolders::Fn(
		Document
			.get("folders")
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[]),
		&ConfigurationURI,
	);

	let Name = ConfigurationPath
		.file_stem()
		.and_then(|Stem| Stem.to_str())
		.filter(|Stem| !Stem.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| {
			ConfigurationPath
				.file_name()
				.map(|Name| Name.to_string_lossy().into_owned())
				.unwrap_or_else(|| "Workspace".to_string())
		});

	Some(WorkspaceProviderParseWorkspaceFile {
		ConfigurationURI,
		Folders,
		Name,
	})
}

use std::path::Path;

use serde_json::Value;
use url::Url;

use super::ToWorkspaceFolders::{self, Folder};
