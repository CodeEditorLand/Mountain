//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty aggregate snapshot and spawns nothing.
	let State = WorkspaceState::default();

	assert!(!State.GetTrustStatus());

	assert_eq!(State.GetConfigurationPath(), None);

	assert_eq!(State.GetActiveDocumentURI(), None);

	assert!(State.GetWorkSpaceFolders().is_empty());

	let InitialWindow = State.GetWindowState();

	assert!(InitialWindow.IsFocused);

	assert!(InitialWindow.IsActive);

	assert!(!InitialWindow.IsFullScreen);

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// First async write lazily starts the workspace actor; the
		// synchronous snapshot reads below observe every published value.
		State.SetTrustStatus(true).await;

		assert!(State.GetTrustStatus());

		let ConfigPath = std::path::PathBuf::from("/work/demo.code-workspace");

		State.SetConfigurationPath(Some(ConfigPath.clone())).await;

		assert_eq!(State.GetConfigurationPath(), Some(ConfigPath));

		State
			.SetActiveDocumentURI(Some(
				"file:///work/demo/src/main.rs".to_string(),
			))
			.await;

		assert_eq!(
			State.GetActiveDocumentURI(),

			Some("file:///work/demo/src/main.rs".to_string())
		);

		let Folders = vec![Folder("a", 0), Folder("b", 1)];

		State.SetWorkSpaceFolders(Folders.clone()).await;

		assert_eq!(State.GetWorkSpaceFolders(), Folders);

		let Custom =
			WindowStateDTO::New(false, false, true, 1.5).expect("window state");

		State.SetWindowState(Custom).await;

		let Stored = State.GetWindowState();

		assert!(!Stored.IsFocused);

		assert!(!Stored.IsActive);

		assert!(Stored.IsFullScreen);

		assert_eq!(Stored.ZoomLevel, 1.5);

		// A cloned state shares the same handle (snapshot and actor), so
		// writes through the clone are visible through the original.
		let Clone = State.clone();

		Clone.SetTrustStatus(false).await;

		assert!(!State.GetTrustStatus());

		Clone.SetActiveDocumentURI(None).await;

		assert_eq!(State.GetActiveDocumentURI(), None);
	});
}

use url::Url;

use crate::ApplicationState::{
	DTO::{
		Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
		Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow as WorkspaceState,
};

fn Folder(Name:&str, Index:usize) -> WorkSpaceFolderStateDTO {

	WorkSpaceFolderStateDTO::New(
		Url::parse(&format!("file:///work/{Name}")).expect("folder URI"),

		Name.to_string(),

		Index,
	)
	.expect("folder DTO")
}
