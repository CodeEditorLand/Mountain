//! # LibraryMountain::IPC::ReactorConformance::VSCode::Workspace: VS Code workspace-folder oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Workspace`.
//! - `getFolder` checks exercise
//!   `Environment::Workspace::ConfigurationProvider::Loading::Paths::
//!   FolderContainingResource` against expected folder selections copied from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/platform/workspace/test/
//!   common/workspace.test.ts` (`getFolder` cases at lines 32-48, 109-133).
//! - With `ReactorWorkspaceState`, one folder-delta check exercises the real
//!   `WorkspaceState` handle across the `Workspace.update` folder changes from
//!   `workspace.test.ts:85-107`. Without the feature the suite reports one
//!   `Unsupported` check.
//!
//! ## Limits
//!
//! - `getFolder` uses URI scheme, authority and path-boundary matching; the
//!   checks use `file:///src/...` URIs, which correspond to `c:\src\...` on
//!   Windows in the vendored test fixture.
//! - `toWorkspaceFolders` relative-path resolution/deduplication and
//!   `getWorkspaceScope` are covered against
//!   `Environment::Workspace::WorkspaceProvider::{ToWorkspaceFolders,
//!   GetWorkspaceScope}`; `VSCode::WorkspaceGaps` is kept as an excluded
//!   diagnostics suite whose entries re-emit these real checks' verdicts.

/// Builds one workspace-folder DTO rooted at `file:///src/<Name>`.
fn Folder(Name: &str, Index: usize) -> WorkSpaceFolderStateDTO {
	WorkSpaceFolderStateDTO::New(
		Url::parse(&format!("file:///src/{Name}")).expect("folder URI"),
		Name.to_string(),
		Index,
	)
	.expect("folder DTO")
}

/// Builds the `VSCode::Workspace` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::Workspace";

	let Get_Folder = "VSCode::Workspace::getFolder";

	let mut Checks: Vec<Check> = vec![
		// Oracle: vs/platform/workspace/test/common/workspace.test.ts:32-39
		// (getFolder returns the folder with the given URI).
		Verify("exact-uri", Get_Folder, Family, || {
			let Folders =
				vec![Folder("main", 0), Folder("test", 2), Folder("code", 2)];

			let Target = Folder("test", 2);

			let Found = FolderContainingResource::Fn(
				&Folders,
				Some(&json!(Target.URI.as_str())),
			)
			.expect("the exact folder URI must resolve");

			assert_eq!(Found.URI, Target.URI);
		}),
		// Oracle: workspace.test.ts:41-48 (a resource below a folder resolves
		// to that folder).
		Verify("nested-resource", Get_Folder, Family, || {
			let Folders =
				vec![Folder("test", 0), Folder("main", 1), Folder("code", 2)];

			let Found = FolderContainingResource::Fn(
				&Folders,
				Some(&json!("file:///src/test/a")),
			)
			.expect("a resource inside the test folder must resolve");

			assert_eq!(
				Found.URI,
				Url::parse("file:///src/test").expect("folder URI")
			);
		}),
		// Oracle: workspace.test.ts:109-116 (getFolder returns the closest
		// folder when the URI is a subpath).
		Verify("closest-folder", Get_Folder, Family, || {
			let Folders =
				vec![Folder("main", 0), Folder("code", 1), Folder("test", 2)];

			let Found = FolderContainingResource::Fn(
				&Folders,
				Some(&json!("file:///src/test/a")),
			)
			.expect("the containing test folder must resolve");

			assert_eq!(
				Found.URI,
				Url::parse("file:///src/test").expect("folder URI")
			);
		}),
		// Oracle: workspace.test.ts:118-125 (a query on the resource URI does
		// not prevent folder resolution).
		Verify("query-uri-resolves-to-folder", Get_Folder, Family, || {
			let Folders =
				vec![Folder("main", 0), Folder("code", 1), Folder("test", 2)];

			let Found = FolderContainingResource::Fn(
				&Folders,
				Some(&json!("file:///src/test/a?somequery")),
			)
			.expect("a query URI below the test folder must resolve");

			assert_eq!(
				Found.URI,
				Url::parse("file:///src/test").expect("folder URI")
			);
		}),
		// Oracle: workspace.test.ts:127-133 (a URI outside every folder
		// returns no folder).
		Verify("outside-every-folder-is-none", Get_Folder, Family, || {
			let Folders = vec![Folder("test", 0), Folder("code", 1)];

			let Found = FolderContainingResource::Fn(
				&Folders,
				Some(&json!("file:///src/main/a")),
			);

			assert!(
				Found.is_none(),
				"a resource outside every workspace folder must not resolve, got {Found:?}"
			);
		}),
	];

	// Oracle: workspace.test.ts:85-107 (`Workspace.update` follows folder
	// state changes across alternate locations). Mountain exposes the
	// resulting folder membership change as a URI-based (added, removed)
	// delta.
	#[cfg(feature = "ReactorWorkspaceState")]
	{
		use crate::{
			ApplicationState::State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow as WorkspaceState,
			IPC::ReactorConformance::Runtime::Run,
		};

		Checks.push(Verify(
			"folder-delta-reports-uri-membership",
			"VSCode::Workspace::WorkspaceState",
			Family,
			|| {
				let State = WorkspaceState::default();

				Run(async {
					let (Added, Removed) = State
						.SetWorkSpaceFoldersReturnDelta(vec![Folder("main", 0)])
						.await;

					assert_eq!(Added, vec![Folder("main", 0)]);

					assert!(Removed.is_empty());

					let (Added, Removed) = State
						.SetWorkSpaceFoldersReturnDelta(vec![
							Folder("test1", 0),
							Folder("test2", 1),
						])
						.await;

					assert_eq!(
						Added,
						vec![Folder("test1", 0), Folder("test2", 1)]
					);

					assert_eq!(Removed, vec![Folder("main", 0)]);

					let (Added, Removed) =
						State.SetWorkSpaceFoldersReturnDelta(Vec::new()).await;

					assert!(Added.is_empty());

					assert_eq!(
						Removed,
						vec![Folder("test1", 0), Folder("test2", 1)]
					);

					assert!(State.GetWorkSpaceFolders().is_empty());
				});
			},
		));
	}

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	{
		Checks.push(Check::Unsupported(
			"VSCode::Workspace::WorkspaceState/feature-off",

			"VSCode::Workspace::WorkspaceState",

			Family,

			"ReactorWorkspaceState not compiled: no workspace-state reactor is available to exercise",
		));
	}

	// Oracle: workspace.test.ts:135-279 (relative paths resolve against the
	// workspace config folder; empty and duplicate entries are dropped; names
	// fall back to the folder basename and indexes are sequential).
	Checks.push(Verify(
		"toWorkspaceFolders-relative-resolution-and-dedupe",
		"VSCode::Workspace::toWorkspaceFolders",
		Family,
		|| {
			let Config = Url::parse("file:///src/test.code-workspace")
				.expect("config URI");

			let Configured = json!([
				{ "path": "/src/test2" },

				{ "name": "noName", "path": "/src/test3" },

				{ "path": "./test3" },

				{ "path": "" },

				{ "path": "./test1" }
			]);

			let Actual =
				crate::Environment::Workspace::WorkspaceProvider::ToWorkspaceFolders::Fn(
					Configured.as_array().expect("array"),

					&Config,
				);

			let Resolved: Vec<(&str, &str, usize)> = Actual
				.iter()
				.map(|Folder| {
					(Folder.URI.as_str(), Folder.Name.as_str(), Folder.Index)
				})
				.collect();

			assert_eq!(
				Resolved,
				vec![
					("file:///src/test2", "test2", 0),
					("file:///src/test3", "noName", 1),
					("file:///src/test1", "test1", 2),
				]
			);
		},
	));

	// Oracle: workspace.test.ts:281-289 (a workspace file wins over folders; a
	// single folder is its own scope; an empty or multi-root window without a
	// workspace file has no scope).
	Checks.push(Verify(
		"getWorkspaceScope-workspace-file-or-folder-or-empty",
		"VSCode::Workspace::getWorkspaceScope",
		Family,
		|| {
			let Single = Url::parse("file:///src/folder").expect("folder URI");

			let Config = Url::parse("file:///src/test.code-workspace")
				.expect("config URI");

			assert_eq!(
				crate::Environment::Workspace::WorkspaceProvider::GetWorkspaceScope::Fn(
					Some(&Config),

					std::slice::from_ref(&Single)
				),

				Some(Config.clone())
			);

			assert_eq!(
				crate::Environment::Workspace::WorkspaceProvider::GetWorkspaceScope::Fn(
					None,

					std::slice::from_ref(&Single)
				),

				Some(Single.clone())
			);

			assert_eq!(
				crate::Environment::Workspace::WorkspaceProvider::GetWorkspaceScope::Fn(
					None,

					&[]
				),

				None
			);

			assert_eq!(
				crate::Environment::Workspace::WorkspaceProvider::GetWorkspaceScope::Fn(
					None,

					&[Single.clone(), Single]
				),

				None
			);
		},
	));

	Suite::new("VSCode::Workspace", Family, Checks)
}

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;
use serde_json::json;
use url::Url;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	Environment::Workspace::ConfigurationProvider::Loading::Paths::FolderContainingResource,
};
use super::Check::Fn as Verify;
