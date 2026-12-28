//! # LibraryMountain::Command::Bootstrap::Test::WorkspaceFolderParent: folder parent test
//!
//! ## Contract
//!
//! - `Workspace_Folder_Parent_Is_The_Containing_Path`: asserts that
//!   `Commands::PickWorkspaceFolder::WorkspaceFolderParent::Fn` returns the
//!   containing path and `None` for a top-level folder.
//!
//! ## Limits
//!
//! - Test-only leaf.

#[test]
fn Workspace_Folder_Parent_Is_The_Containing_Path() {

	assert_eq!(
		WorkspaceFolderParent::Fn(
			&Url::parse("file:///workspace/project").unwrap()
		),

		Some("/workspace".to_string())
	);

	assert_eq!(
		WorkspaceFolderParent::Fn(&Url::parse("file:///project").unwrap()),

		None
	);
}

use url::Url;

use crate::Command::Bootstrap::Commands::PickWorkspaceFolder::WorkspaceFolderParent;
