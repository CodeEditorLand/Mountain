//! # LibraryMountain::Binary::Initialize::CLIParse::Outcome: resolved launch workspace
//!
//! ## Contract
//!
//! - `CLIParseOutcomeRow`: the resolved boot workspace: either directory
//!   `Folders` for single-folder mode, or `WorkspaceFile` plus the parsed
//!   `WorkspaceFolders` and `WorkspaceName` for `.code-workspace` multi-root
//!   mode.
//!
//! ## Limits
//!
//! - Carries values only; `Binary::Main::Entry::State::Prepare` seeds state and
//!   `FolderQuery` from it.

/// The workspace the boot path resolved before state and window creation.
pub struct CLIParseOutcomeRow {

	/// Resolved single-folder directories; empty in workspace-file mode.
	pub Folders:Vec<std::path::PathBuf>,

	/// The resolved `.code-workspace` file when the launch opened a workspace.
	pub WorkspaceFile:Option<std::path::PathBuf>,

	/// Folders parsed from `WorkspaceFile`; empty in single-folder mode.
	pub WorkspaceFolders:Vec<
		crate::Environment::Workspace::WorkspaceProvider::ToWorkspaceFolders::Folder::ToWorkspaceFoldersFolder,

	>,

	/// Workspace display name parsed from the workspace file stem.
	pub WorkspaceName:Option<String>,
}
