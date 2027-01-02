//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::ToWorkspaceFolders::Folder: one resolved workspace folder, mirroring VS Code `WorkspaceFolder` plus the configured raw entry that produced it

/// One resolved workspace folder, mirroring VS Code `WorkspaceFolder` plus the
/// configured raw entry that produced it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToWorkspaceFoldersFolder {
	/// The resolved folder URI.
	pub URI: Url,

	/// The display name: the configured non-empty `name`, otherwise the URI
	/// basename or its authority.
	pub Name: String,

	/// The zero-based position in the resolved folder list.
	pub Index: usize,

	/// The configured raw `path` string when this entry was a raw file folder.
	pub RawPath: Option<String>,

	/// The configured raw `uri` string when this entry was a raw URI folder.
	pub RawURI: Option<String>,
}

use url::Url;
