//! # LibraryMountain::IPC::ReactorConformance::State::WorkspaceState: workspace-state reactor checks
//!
//! ## Contract
//!
//! - With `ReactorWorkspaceState`, exercises folder deltas and replacement,
//!   trust toggles, window state and focus transitions, active-document URI and
//!   configuration path through the real `WorkspaceState` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `WorkspaceState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorWorkspaceState")]
	{
		use std::path::PathBuf;

		use url::Url;

		use crate::{
			ApplicationState::{
				DTO::{
					Surface::WindowStateDTO::Struct as WindowStateDTO,
					Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
				},
				State::WorkspaceState::WorkspaceState::Struct as WorkspaceState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "WorkspaceState";

		let Delta = "WorkspaceState::SetWorkSpaceFoldersReturnDelta";

		let Folders = "WorkspaceState::SetWorkSpaceFolders";

		let Trust = "WorkspaceState::SetTrustStatus";

		let WindowState = "WorkspaceState::SetWindowState";

		let WindowFocused = "WorkspaceState::SetWindowFocused";

		let ActiveDocument = "WorkspaceState::SetActiveDocumentURI";

		let ConfigurationPath = "WorkspaceState::SetConfigurationPath";

		let Folder = |Name:&str, Index:usize| {
			WorkSpaceFolderStateDTO::New(
				Url::parse(&format!("file:///work/{Name}"))
					.expect("folder URI"),

				Name.to_string(),

				Index,
			)
			.expect("folder DTO")
		};

		Suite::new(
			"State::WorkspaceState",

			Family,

			vec![
				Verify("folder-delta-compares-by-uri", Delta, Family, || {
					let State = WorkspaceState::default();

					let A = Folder("a", 0);

					let B = Folder("b", 1);

					Run(async {
						let (Added, Removed) = State
							.SetWorkSpaceFoldersReturnDelta(vec![
								A.clone(),

								B.clone(),
							])
							.await;

						assert_eq!(Added, vec![A.clone(), B.clone()]);

						assert!(Removed.is_empty());

						let BReindexed = Folder("b", 0);

						let C = Folder("c", 1);

						let (Added, Removed) = State
							.SetWorkSpaceFoldersReturnDelta(vec![
								BReindexed.clone(),

								C.clone(),
							])
							.await;

						assert_eq!(Added, vec![C.clone()]);

						assert_eq!(Removed, vec![A.clone()]);

						assert_eq!(
							State.GetWorkSpaceFolders(),

							vec![BReindexed, C]
						);

						let BRenamed = WorkSpaceFolderStateDTO::New(
							Url::parse("file:///work/b").expect("folder URI"),

							"renamed".to_string(),

							0,
						)
						.expect("folder DTO");

						let (Added, Removed) = State
							.SetWorkSpaceFoldersReturnDelta(vec![
								BRenamed,

								Folder("c", 1),
							])
							.await;

						assert!(Added.is_empty());

						assert!(Removed.is_empty());

						assert_eq!(
							State.GetWorkSpaceFolders()[0].Name,

							"renamed"
						);
					});
				}),

				Verify(
					"empty-replacement-removes-every-folder",

					Delta,

					Family,

					|| {
						let State = WorkspaceState::default();

						let A = Folder("a", 0);

						Run(async {
							State.SetWorkSpaceFolders(vec![A.clone()]).await;

							let (Added, Removed) = State
								.SetWorkSpaceFoldersReturnDelta(Vec::new())
								.await;

							assert!(Added.is_empty());

							assert_eq!(Removed, vec![A]);

							assert!(State.GetWorkSpaceFolders().is_empty());
						});
					},
				),

				Verify(
					"plain-replacement-writes-list",

					Folders,

					Family,

					|| {
						let State = WorkspaceState::default();

						let A = Folder("a", 0);

						let B = Folder("b", 1);

						Run(async {
							State
								.SetWorkSpaceFolders(vec![A.clone(), B.clone()])
								.await;

							assert_eq!(
								State.GetWorkSpaceFolders(),

								vec![A.clone(), B]
							);

							State.SetWorkSpaceFolders(vec![A.clone()]).await;

							assert_eq!(State.GetWorkSpaceFolders(), vec![A]);
						});
					},
				),

				Verify("trust-toggles-both-ways", Trust, Family, || {
					let State = WorkspaceState::default();

					Run(async {
						assert!(!State.GetTrustStatus());

						State.SetTrustStatus(true).await;

						assert!(State.GetTrustStatus());

						State.SetTrustStatus(false).await;

						assert!(!State.GetTrustStatus());
					});
				}),

				Verify(
					"replacement-keeps-every-window-field",

					WindowState,

					Family,

					|| {
						let State = WorkspaceState::default();

						Run(async {
							let Custom =
								WindowStateDTO::New(false, true, true, -2.0)
									.expect("custom window state");

							State.SetWindowState(Custom).await;

							let Stored = State.GetWindowState();

							assert!(!Stored.IsFocused);

							assert!(Stored.IsActive);

							assert!(Stored.IsFullScreen);

							assert_eq!(Stored.ZoomLevel, -2.0);
						});
					},
				),

				Verify(
					"focus-transitions-derive-active",

					WindowFocused,

					Family,

					|| {
						let State = WorkspaceState::default();

						Run(async {
							let Custom =
								WindowStateDTO::New(false, true, true, -2.0)
									.expect("custom window state");

							State.SetWindowState(Custom).await;

							let First = State.SetWindowFocused(true).await;

							assert!(First.State.IsFocused);

							assert!(First.State.IsActive);

							assert!(First.FocusedChanged);

							assert!(!First.ActiveChanged);

							assert!(First.State.IsFullScreen);

							assert_eq!(First.State.ZoomLevel, -2.0);

							let Repeated = State.SetWindowFocused(true).await;

							assert!(!Repeated.FocusedChanged);

							assert!(!Repeated.ActiveChanged);

							let Blurred = State.SetWindowFocused(false).await;

							assert!(!Blurred.State.IsFocused);

							assert!(!Blurred.State.IsActive);

							assert!(Blurred.FocusedChanged);

							assert!(Blurred.ActiveChanged);

							assert!(Blurred.State.IsFullScreen);
						});
					},
				),

				Verify(
					"set-and-clear-active-document",

					ActiveDocument,

					Family,

					|| {
						let State = WorkspaceState::default();

						Run(async {
							assert_eq!(State.GetActiveDocumentURI(), None);

							State
								.SetActiveDocumentURI(Some(
									"file:///work/a.rs".to_string(),
								))
								.await;

							assert_eq!(
								State.GetActiveDocumentURI(),

								Some("file:///work/a.rs".to_string())
							);

							State.SetActiveDocumentURI(None).await;

							assert_eq!(State.GetActiveDocumentURI(), None);
						});
					},
				),

				Verify(
					"set-and-clear-configuration-path",

					ConfigurationPath,

					Family,

					|| {
						let State = WorkspaceState::default();

						Run(async {
							assert_eq!(State.GetConfigurationPath(), None);

							let Path =
								PathBuf::from("/work/.vscode/settings.json");

							State
								.SetConfigurationPath(Some(Path.clone()))
								.await;

							assert_eq!(
								State.GetConfigurationPath(),

								Some(Path)
							);

							State.SetConfigurationPath(None).await;

							assert_eq!(State.GetConfigurationPath(), None);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	{
		Unsupported(
			"State::WorkspaceState",

			"WorkspaceState",

			"ReactorWorkspaceState",
		)
	}
}
