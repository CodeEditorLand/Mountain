//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState::Reactor::Test::ConcurrentWritesKeepEveryField: ConcurrentWritesKeepEveryField

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other. Every command mutates a different
		// field of the actor-owned aggregate; no write may clobber another
		// field with a stale snapshot.
		let State = WorkspaceState::default();

		let Seed = Folder("seed", 0);

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			let Seed = Seed.clone();

			Tasks.push(tokio::spawn(async move {
				match Index % 5 {
					0 => {
						State.SetWorkSpaceFolders(vec![Seed]).await;
					},

					1 => {
						let Custom =
							WindowStateDTO::New(false, true, true, 1.25)
								.expect("window state");

						State.SetWindowState(Custom).await;
					},

					2 => {
						State.SetTrustStatus(true).await;
					},

					3 => {
						State
							.SetActiveDocumentURI(Some(format!(
								"file:///work/doc{Index}.rs"
							)))
							.await;
					},

					_ => {
						State
							.SetConfigurationPath(Some(
								std::path::PathBuf::from(format!(
									"/work/cfg{Index}.code-workspace"
								)),
							))
							.await;
					},
				}
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		// Every independent field survived: folders and window state come
		// from their writer tasks, trust is set, and the URI/path fields hold
		// one of the values written for them.
		assert_eq!(State.GetWorkSpaceFolders(), vec![Seed]);

		let StoredWindow = State.GetWindowState();

		assert!(!StoredWindow.IsFocused);

		assert!(StoredWindow.IsActive);

		assert!(StoredWindow.IsFullScreen);

		assert_eq!(StoredWindow.ZoomLevel, 1.25);

		assert!(State.GetTrustStatus());

		let ActiveURI =
			State.GetActiveDocumentURI().expect("active document written");

		assert!(ActiveURI.starts_with("file:///work/doc"));

		assert!(ActiveURI.ends_with(".rs"));

		let ConfigPath =
			State.GetConfigurationPath().expect("configuration path written");

		let ConfigPath = ConfigPath.to_string_lossy().into_owned();

		assert!(ConfigPath.starts_with("/work/cfg"));

		assert!(ConfigPath.ends_with(".code-workspace"));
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
