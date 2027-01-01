//! # LibraryMountain::IPC::ReactorConformance::VSCode::WorkspaceFolders: VS Code workspace-folder helper oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::WorkspaceFolders`.
//! - Exercises the real `WorkSpaceFolderStateDTO` raw helpers (`New`,
//!   `ExtractFolderName`, `GetDisplayName`, `IsRoot`) against expectations
//!   taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/platform/workspace/common/
//!   workspace.ts` (`toWorkspaceFolder` derives the name from the URI and
//!   assigns index 0) and `vs/platform/workspace/test/common/workspace.test.ts`
//!   (`toWorkspaceFolders` names and sequential indexes), cited per check.
//! - No reactor feature is required.
//!
//! ## Limits
//!
//! - Mountain's byte caps on folder names, the index cap and the
//!   directory-existence probe in `FromPath` are Mountain validation, not VS
//!   Code expectations, and are not asserted.
//! - `UpdateName` and `FromPath` are not asserted; the checks cover naming and
//!   identity on `New` and the raw name extractor.

use Reactor::Conformance::Suite;

use url::Url;

use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO;

use super::Check::Fn as Verify;

/// Builds the `VSCode::WorkspaceFolders` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::WorkspaceFolders";

	let Naming = "VSCode::WorkspaceFolders::Naming";

	let Identity = "VSCode::WorkspaceFolders::Identity";

	let mut Checks:Vec<Reactor::Conformance::Check> = Vec::new();

	// Oracle: workspace.ts:516-518 (`toWorkspaceFolder` derives the folder name
	// from `basenameOrAuthority(resource)`) and workspace.test.ts:135-143 (the
	// absolute folder `/src/test` is named `test`).
	Checks.push(Verify("extract-folder-name-from-uri", Naming, Family, || {
		assert_eq!(
			WorkSpaceFolderStateDTO::ExtractFolderName(
				&Url::parse("file:///src/test").expect("folder URI")
			),

			"test"
		);

		assert_eq!(
			WorkSpaceFolderStateDTO::ExtractFolderName(
				&Url::parse("file:///src/test2").expect("folder URI")
			),

			"test2"
		);
	}));

	// Oracle: workspace.test.ts:155-164 (`toWorkspaceFolders with single
	// absolute folder with name`: a configured name overrides the URI
	// basename, so `/src/test` with name `hello` is named `hello`).
	Checks.push(Verify(
		"explicit-name-is-display-name",

		Naming,

		Family,

		|| {
			let Folder = WorkSpaceFolderStateDTO::New(
				Url::parse("file:///src/test").expect("folder URI"),

				"hello".to_string(),

				0,
			)
			.expect("folder DTO");

			assert_eq!(Folder.GetDisplayName(), "hello");

			assert_eq!(Folder.Name, "hello");
		},
	));

	// Oracle: workspace.ts:516-518 (`toWorkspaceFolder` uses the URI basename
	// when no name is configured) and workspace.test.ts:135-143 (the folder
	// name for `/src/test` is `test`). An empty stored name falls back to the
	// URI's last path segment.
	Checks.push(Verify(
		"empty-name-falls-back-to-uri-segment",

		Naming,

		Family,

		|| {
			assert_eq!(
				WorkSpaceFolderStateDTO::New(
					Url::parse("file:///src/test").expect("folder URI"),

					String::new(),

					0
				)
				.expect("folder DTO")
				.GetDisplayName(),

				"test"
			);
		},
	));

	// Oracle: workspace.test.ts:166-184 (`toWorkspaceFolders with multiple
	// unique absolute folders`: indexes are 0, 1, 2 in order) and
	// workspace.ts:516-518 (`toWorkspaceFolder` assigns index 0). Index 0 is
	// the root folder; higher indexes are not.
	Checks.push(Verify("index-zero-is-root", Identity, Family, || {
		let URI = Url::parse("file:///src/test").expect("folder URI");

		assert!(
			WorkSpaceFolderStateDTO::New(URI.clone(), "test".to_string(), 0)
				.expect("root folder DTO")
				.IsRoot()
		);

		assert!(
			!WorkSpaceFolderStateDTO::New(URI.clone(), "test".to_string(), 1)
				.expect("second folder DTO")
				.IsRoot()
		);

		assert!(
			!WorkSpaceFolderStateDTO::New(URI, "test".to_string(), 2)
				.expect("third folder DTO")
				.IsRoot()
		);
	}));

	// Oracle: workspace.test.ts:166-184 (each folder keeps its URI and
	// sequential index alongside its name) and workspace.ts:503-504
	// (`WorkspaceFolder` stores `data.index` and `data.name`). The raw DTO
	// constructor preserves the supplied URI, name and index.
	Checks.push(Verify(
		"constructor-preserves-uri-name-and-index",

		Identity,

		Family,

		|| {
			let URI = Url::parse("file:///src/test3").expect("folder URI");

			let Folder = WorkSpaceFolderStateDTO::New(
				URI.clone(),

				"noName".to_string(),

				2,
			)
			.expect("folder DTO");

			assert_eq!(Folder.URI, URI);

			assert_eq!(Folder.Name, "noName");

			assert_eq!(Folder.Index, 2);

			assert_eq!(Folder.GetDisplayName(), "noName");

			assert!(!Folder.IsRoot());
		},
	));

	Suite::new("VSCode::WorkspaceFolders", Family, Checks)
}
