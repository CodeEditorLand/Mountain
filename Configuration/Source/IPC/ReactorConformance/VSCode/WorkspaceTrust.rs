//! # LibraryMountain::IPC::ReactorConformance::VSCode::WorkspaceTrust: VS Code workspace-trust state oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::WorkspaceTrust`.
//! - With `ReactorWorkspaceState`, exercises the real `WorkspaceState` trust
//!   flag against expectations taken from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/
//!   workspaces/test/common/workspaceTrust.test.ts` and
//!   `workbench/services/workspaces/common/workspaceTrust.ts` (cited per
//!   check).
//! - Without `ReactorWorkspaceState`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - Only the in-memory trust flag and its separation from the other
//!   workspace-state fields are asserted. The persistence helpers
//!   `WorkspaceTrustStorageKey`, `LoadPersistedWorkspaceTrust` and
//!   `PersistWorkspaceTrust` require a full `MountainEnvironment` with a Tauri
//!   `AppHandle` and are not exercised here.
//! - Mountain's per-workspace storage key prefix `workspace.trust.` is
//!   Mountain-specific; the stock renderer stores trust state under
//!   `content.trust.model.key` (`workspaceTrust.ts:43`), which
//!   `WatchWorkspaceTrustBridge` / `PublishWorkspaceTrustBridge` mirror into
//!   the `workspace.trust.` keys. Neither key format is asserted here.
//! - Mountain's fresh state is fixed untrusted rather than derived from VS
//!   Code's `security.workspace.trust.emptyWindow` setting. The initial check
//!   uses VS Code's untrusted empty-workspace expectation only for the
//!   untrusted value.
//! - `onDidChangeTrust` / `onDidChangeTrustedFolders` notifications, trust
//!   transition participants, trusted-folder lists, remote authority trust and
//!   `acceptsOutOfWorkspaceFiles` are not modelled by `WorkspaceState` and are
//!   not asserted.
//! - Each check uses a fresh `WorkspaceState::default()`.

/// Builds the `VSCode::WorkspaceTrust` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::WorkspaceTrust";

	#[cfg(feature = "ReactorWorkspaceState")]
	{
		use std::path::PathBuf;

		use url::Url;

		use crate::{
			ApplicationState::{
				DTO::{
					Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
					Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
				},
				State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow as WorkspaceState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};
		use super::Check::Fn as Verify;

		let State = "VSCode::WorkspaceTrust::State";

		let mut Checks: Vec<Check> = Vec::new();

		// Oracle: workspaceTrust.test.ts:169-183 (`empty workspace - trusted`
		// expects `isWorkspaceTrusted()` true and `empty workspace - untrusted`
		// expects it false). A fresh workspace state reports the untrusted
		// value.
		Checks.push(Verify(
			"fresh-workspace-is-untrusted",
			State,
			Family,
			|| {
				assert!(!WorkspaceState::default().GetTrustStatus());
			},
		));

		// Oracle: workspaceTrust.test.ts:508-509 (`setWorkspaceTrust(true)`
		// followed by `assert.strictEqual(testObject.isWorkspaceTrusted(),
		// true)`). Granting trust makes the workspace report trusted.
		Checks.push(Verify(
			"grant-trust-sets-status-true",
			State,
			Family,
			|| {
				let Workspace = WorkspaceState::default();

				Run(async {
					Workspace.SetTrustStatus(true).await;

					assert!(Workspace.GetTrustStatus());
				});
			},
		));

		// Oracle: workspaceTrust.test.ts:527-528 (`setWorkspaceTrust(false)`
		// followed by `assert.strictEqual(testObject.isWorkspaceTrusted(),
		// false)`). Revoking trust makes the workspace report untrusted.
		Checks.push(Verify(
			"revoke-trust-sets-status-false",
			State,
			Family,
			|| {
				let Workspace = WorkspaceState::default();

				Run(async {
					Workspace.SetTrustStatus(true).await;

					assert!(Workspace.GetTrustStatus());

					Workspace.SetTrustStatus(false).await;

					assert!(!Workspace.GetTrustStatus());
				});
			},
		));

		// Oracle: workspaceTrust.ts:510-511 (`if
		// (this.isWorkspaceTrusted() === trusted) { return; }`: a repeated
		// request for the current trust value is a no-op) and
		// workspaceTrust.ts:656-658 / :701-703 (`_isTrusted` stores the flag
		// and `isWorkspaceTrusted()` reads it). Repeating the same write keeps
		// the status unchanged.
		Checks.push(Verify(
			"repeated-trust-writes-are-idempotent",
			State,
			Family,
			|| {
				let Workspace = WorkspaceState::default();

				Run(async {
					Workspace.SetTrustStatus(true).await;

					Workspace.SetTrustStatus(true).await;

					assert!(Workspace.GetTrustStatus());

					Workspace.SetTrustStatus(false).await;

					Workspace.SetTrustStatus(false).await;

					assert!(!Workspace.GetTrustStatus());
				});
			},
		));

		// Oracle: workspaceTrust.test.ts:508-509, :527-528 (one trust service
		// instance reports the trust transition immediately through
		// `isWorkspaceTrusted()`) and workspaceTrust.ts:701-703 (the getter
		// reads the shared `_isTrusted` flag). Cloned handles observe the same
		// trust flag in both directions.
		Checks.push(Verify(
			"clones-observe-same-trust-flag",
			State,
			Family,
			|| {
				let Workspace = WorkspaceState::default();

				let Clone = Workspace.clone();

				Run(async {
					Workspace.SetTrustStatus(true).await;

					assert!(Clone.GetTrustStatus());

					Clone.SetTrustStatus(false).await;

					assert!(!Workspace.GetTrustStatus());
				});
			},
		));

		// Oracle: workspaceTrust.ts:656-665 (`isTrusted` sets `_isTrusted` and
		// resets only the out-of-workspace-file acceptance / empty-workspace
		// memento) and :701-703 (`isWorkspaceTrusted()` reads `_isTrusted`).
		// Writing folders, configuration path, active document URI and window
		// state leaves the trust flag untouched, and revoking trust leaves
		// those fields untouched.
		Checks.push(Verify(
			"unrelated-workspace-writes-leave-trust-unchanged",
			"VSCode::WorkspaceTrust::Independence",
			Family,
			|| {
				let Workspace = WorkspaceState::default();

				let Folder = WorkSpaceFolderStateDTO::New(
					Url::parse("file:///work/main").expect("folder URI"),
					"main".to_string(),
					0,
				)
				.expect("folder DTO");

				let Configuration = PathBuf::from("/work/land.code-workspace");

				let Document = "file:///work/a.rs".to_string();

				let Window = WindowStateDTO::New(false, true, true, -2.0)
					.expect("window state");

				Run(async {
					Workspace.SetTrustStatus(true).await;

					Workspace.SetWorkSpaceFolders(vec![Folder.clone()]).await;

					Workspace
						.SetConfigurationPath(Some(Configuration.clone()))
						.await;

					Workspace
						.SetActiveDocumentURI(Some(Document.clone()))
						.await;

					Workspace.SetWindowState(Window).await;

					assert!(Workspace.GetTrustStatus());

					assert_eq!(
						Workspace.GetWorkSpaceFolders(),
						vec![Folder.clone()]
					);

					assert_eq!(
						Workspace.GetConfigurationPath(),
						Some(Configuration.clone())
					);

					assert_eq!(
						Workspace.GetActiveDocumentURI(),
						Some(Document.clone())
					);

					assert_eq!(Workspace.GetWindowState().ZoomLevel, -2.0);

					Workspace.SetTrustStatus(false).await;

					assert!(!Workspace.GetTrustStatus());

					assert_eq!(Workspace.GetWorkSpaceFolders(), vec![Folder]);

					assert_eq!(
						Workspace.GetConfigurationPath(),
						Some(Configuration)
					);

					assert_eq!(
						Workspace.GetActiveDocumentURI(),
						Some(Document)
					);

					assert_eq!(Workspace.GetWindowState().ZoomLevel, -2.0);
				});
			},
		));

		Suite::new("VSCode::WorkspaceTrust", Family, Checks)
	}

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	{
		Suite::new(
			"VSCode::WorkspaceTrust",
			Family,
			vec![Check::Unsupported(
				"VSCode::WorkspaceTrust/feature-off",
				"VSCode::WorkspaceTrust::State",
				Family,
				"ReactorWorkspaceState not compiled: no workspace-state reactor is available to exercise",
			)],
		)
	}
}

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;
