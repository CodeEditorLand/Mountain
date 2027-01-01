//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::GetWorkspaceScope::Test: unit tests
//!
//! Oracle: `vs/platform/workspace/test/common/workspace.test.ts:281-289`
//! (`getWorkspaceScope` is the workspace file, the single folder, or undefined
//! for an empty window).

use url::Url;

use super::Fn as GetWorkspaceScope;

fn Folder() -> Url { Url::parse("file:///src/folder").expect("folder URI") }

fn OtherFolder() -> Url { Url::parse("file:///src/other").expect("folder URI") }

fn Config() -> Url {

	Url::parse("file:///src/test.code-workspace").expect("config URI")
}

#[test]
fn WorkspaceFileWinsOverSingleFolder() {

	assert_eq!(GetWorkspaceScope(Some(&Config()), &[Folder()]), Some(Config()));
}

#[test]
fn WorkspaceFileWinsOverMultipleFolders() {

	assert_eq!(
		GetWorkspaceScope(Some(&Config()), &[Folder(), OtherFolder()]),

		Some(Config())
	);
}

#[test]
fn WorkspaceFileWithNoFoldersIsTheScope() {

	assert_eq!(GetWorkspaceScope(Some(&Config()), &[]), Some(Config()));
}

#[test]
fn SingleFolderWithoutWorkspaceFileIsTheScope() {

	assert_eq!(GetWorkspaceScope(None, &[Folder()]), Some(Folder()));
}

#[test]
fn EmptyWindowHasNoScope() {

	assert_eq!(GetWorkspaceScope(None, &[]), None);
}

#[test]
fn MultipleFoldersWithoutWorkspaceFileHaveNoScope() {

	assert_eq!(GetWorkspaceScope(None, &[Folder(), OtherFolder()]), None);
}
