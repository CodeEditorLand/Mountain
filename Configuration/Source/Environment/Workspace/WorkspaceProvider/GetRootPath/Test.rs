//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::GetRootPath::Test: unit tests
//!
//! Oracle: `vs/platform/workspace/common/workspace.ts:266-274`
//! (`getWorkspaceScope` selects the single folder only when exactly one folder
//! is open and there is no workspace configuration), applied to the provider's
//! `GetRootPath` folder-to-native-path mapping.

use url::Url;

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO;

use super::Fn as GetRootPath;

fn Folder(Text:&str, Name:&str, Index:usize) -> WorkSpaceFolderStateDTO {

	WorkSpaceFolderStateDTO::New(
		Url::parse(Text).expect("folder URI"),

		Name.to_string(),

		Index,
	)
	.expect("folder DTO")
}

fn NativePath(Text:&str) -> String {

	Url::parse(Text)
		.expect("folder URI")
		.to_file_path()
		.expect("native path")
		.to_string_lossy()
		.into_owned()
}

#[test]
fn SingleFileFolderIsTheRootPath() {

	#[cfg(windows)]
	let URI = "file:///C:/work/a";

	#[cfg(not(windows))]
	let URI = "file:///work/a";

	assert_eq!(GetRootPath(&[Folder(URI, "a", 0)]), Some(NativePath(URI)));
}

#[test]
fn EmptyFolderListHasNoRootPath() {

	assert_eq!(GetRootPath(&[]), None);
}

#[test]
fn MultipleFoldersHaveNoRootPath() {

	assert_eq!(
		GetRootPath(&[
			Folder("file:///work/a", "a", 0),

			Folder("file:///work/b", "b", 1)
		]),

		None
	);
}

#[test]
fn SingleNonFileFolderHasNoNativeRootPath() {

	assert_eq!(
		GetRootPath(&[Folder("untitled:Untitled-1", "Untitled", 0)]),

		None
	);
}
