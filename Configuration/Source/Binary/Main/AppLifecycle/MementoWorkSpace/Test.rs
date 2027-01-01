//! # LibraryMountain::Binary::Main::AppLifecycle::MementoWorkSpace::Test: workspace memento path and hydration tests

#[test]
fn path_is_deterministic_per_workspace_and_absent_without_workspace() {

	let Directory = TempDirectory("memento-workspace-path");

	let First = WorkSpaceMementoPath(&Directory, "0123456789abcdef")
		.expect("workspace identifier resolves a path");

	assert_eq!(
		First,

		Directory
			.join("User")
			.join("workspaceStorage")
			.join("0123456789abcdef")
			.join("storage.json")
	);

	// Same identifier, same path; a different workspace lands in its own
	// directory under the shared workspaceStorage root.
	assert_eq!(
		WorkSpaceMementoPath(&Directory, "0123456789abcdef"),

		Some(First.clone())
	);

	let Second = WorkSpaceMementoPath(&Directory, "fedcba9876543210")
		.expect("second workspace identifier resolves a path");

	assert_ne!(First, Second);

	assert_eq!(
		Second,

		Directory
			.join("User")
			.join("workspaceStorage")
			.join("fedcba9876543210")
			.join("storage.json")
	);

	// The workspace tree shares the `User/` root with the global memento.
	let StorageRoot = Directory.join("User").join("workspaceStorage");

	assert_eq!(
		First.parent().and_then(|Parent| Parent.parent()),

		Some(StorageRoot.as_path())
	);

	// No workspace: no path to publish.
	assert!(WorkSpaceMementoPath(&Directory, "").is_none());

	assert!(WorkSpaceMementoPath(&Directory, "NO_WORKSPACE").is_none());

	let _ = std::fs::remove_dir_all(&Directory);
}

#[test]
fn boot_hydrates_seeded_workspace_and_leaves_empty_window_unset() {

	let Directory = TempDirectory("memento-workspace-boot");

	let State = ApplicationState::default();

	// Empty window: no seeded workspace, so boot publishes no path and
	// installs no keys.
	assert!(Boot(&State, &Directory).is_none());

	assert!(State.WorkSpaceMementoPath.lock().is_none());

	assert!(State.Configuration.GetWorkSpaceMemento().is_empty());

	// Seed a workspace configuration path, as the boot state builder does
	// for an initial folder/workspace.
	let ConfigPath = Directory.join("Land.code-workspace");

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	State.Workspace.SetConfigurationPath(Some(ConfigPath.clone()));

	#[cfg(feature = "ReactorWorkspaceState")]
	{
		let Runtime = tokio::runtime::Builder::new_current_thread()
			.enable_all()
			.build()
			.expect("tokio runtime");

		Runtime.block_on(async {
			State
				.Workspace
				.SetConfigurationPath(Some(ConfigPath.clone()))
				.await;
		});
	}

	let Identifier = State
		.GetWorkSpaceIdentifier()
		.expect("seeded workspace identifier resolves");

	let ExpectedPath = WorkSpaceMementoPath(&Directory, &Identifier)
		.expect("seeded workspace resolves a path");

	WriteMap(
		&ExpectedPath,

		&BBTreeMap::from([("boot.key".to_string(), json!("booted"))]),
	);

	assert_eq!(Boot(&State, &Directory), Some(ExpectedPath.clone()));

	assert_eq!(*State.WorkSpaceMementoPath.lock(), Some(ExpectedPath));

	assert_eq!(
		State.Configuration.GetWorkSpaceMementoValue("boot.key"),

		Some(json!("booted"))
	);

	let _ = std::fs::remove_dir_all(&Directory);
}

#[test]
fn enter_hydrates_persisted_snapshot_and_switches_workspaces() {

	tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime")
		.block_on(async {
			let Directory = TempDirectory("memento-workspace-enter");

			let State = ApplicationState::default();

			// Default state before any workspace is entered.
			assert!(State.WorkSpaceMementoPath.lock().is_none());

			assert!(State.Configuration.GetWorkSpaceMemento().is_empty());

			// A workspace with persisted state on disk.
			let FirstPath = WorkSpaceMementoPath(&Directory, "workspace-one")
				.expect("first path");

			WriteMap(
				&FirstPath,

				&BBTreeMap::from([
					("workbench.panel".to_string(), json!({ "hidden":false })),

					("editor.tabs".to_string(), json!(["a.rs", "b.rs"])),
				]),
			);

			assert_eq!(
				Enter(&State, &Directory, "workspace-one")
					.await
					.expect("first workspace published"),

				FirstPath
			);

			assert_eq!(
				*State.WorkSpaceMementoPath.lock(),
				Some(FirstPath.clone())
			);

			assert_eq!(
				State.Configuration.GetWorkSpaceMementoValue("workbench.panel"),

				Some(json!({ "hidden":false }))
			);

			assert_eq!(
				State.Configuration.GetWorkSpaceMementoValue("editor.tabs"),

				Some(json!(["a.rs", "b.rs"]))
			);

			// Switching to a workspace with a different persisted snapshot
			// replaces both the path and the in-memory keys.
			let SecondPath = WorkSpaceMementoPath(&Directory, "workspace-two")
				.expect("second path");

			WriteMap(
				&SecondPath,

				&BBTreeMap::from([(
					"workbench.panel".to_string(),

					json!({ "hidden":true }),
				)]),
			);

			assert_eq!(
				Enter(&State, &Directory, "workspace-two")
					.await
					.expect("second workspace published"),

				SecondPath
			);

			assert_eq!(
				*State.WorkSpaceMementoPath.lock(),
				Some(SecondPath.clone())
			);

			assert_eq!(
				State.Configuration.GetWorkSpaceMementoValue("workbench.panel"),

				Some(json!({ "hidden":true }))
			);

			assert_eq!(
				State.Configuration.GetWorkSpaceMementoValue("editor.tabs"),

				None
			);

			// Switching to a workspace without a persisted file starts empty.
			let ThirdPath = WorkSpaceMementoPath(&Directory, "workspace-three")
				.expect("third path");

			assert!(!ThirdPath.exists());

			assert_eq!(
				Enter(&State, &Directory, "workspace-three")
					.await
					.expect("third workspace published"),

				ThirdPath
			);

			assert!(State.Configuration.GetWorkSpaceMemento().is_empty());

			// Leaving the workspace clears the path and resets the snapshot so
			// keys cannot leak into an empty window.
			assert!(Enter(&State, &Directory, "NO_WORKSPACE").await.is_none());

			assert!(State.WorkSpaceMementoPath.lock().is_none());

			assert!(State.Configuration.GetWorkSpaceMemento().is_empty());

			let _ = std::fs::remove_dir_all(&Directory);
		});
}

#[cfg(feature = "ReactorMementos")]
#[test]
fn enter_replaces_snapshot_when_workspace_actor_already_started() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Directory = TempDirectory("memento-workspace-reactor");

		let State = ApplicationState::default();

		// Start the workspace actor through a live write.
		State
			.Configuration
			.SetWorkSpaceMementoValue("live.key".to_string(), json!(1))
			.await;

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("live.key"),

			Some(json!(1))
		);

		let Path = WorkSpaceMementoPath(&Directory, "workspace-reactor")
			.expect("path");

		WriteMap(
			&Path,

			&BBTreeMap::from([("persisted.key".to_string(), json!("from-disk"))]),
		);

		assert_eq!(
			Enter(&State, &Directory, "workspace-reactor").await,

			Some(Path)
		);

		// ReplaceAll through the running actor: hydrated keys win and live
		// keys from the previous workspace are gone.
		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("persisted.key"),

			Some(json!("from-disk"))
		);

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("live.key"),

			None
		);

		let _ = std::fs::remove_dir_all(&Directory);
	});
}

#[test]
fn reconcile_hydrates_folder_only_open_switches_and_clears_to_empty() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Directory = TempDirectory("memento-workspace-reconcile");

		let State = ApplicationState::default();

		assert!(State.WorkSpaceMementoPath.lock().is_none());

		assert!(State.Configuration.GetWorkSpaceMemento().is_empty());

		let FolderA = Folder("file:///tmp/land-folder-a", 0);

		let FolderB = Folder("file:///tmp/land-folder-b", 0);

		// Opening the first folder in an empty window: the identity moves from
		// NO_WORKSPACE to the digest of the first folder URI.
		let Previous = State.GetWorkSpaceIdentifier().expect("identifier");

		assert_eq!(Previous, "NO_WORKSPACE");

		SetFolders(&State, vec![FolderA.clone()]).await;

		let IdentifierA =
			State.GetWorkSpaceIdentifier().expect("folder-only identifier A");

		assert_ne!(IdentifierA, "NO_WORKSPACE");

		let PathA =
			WorkSpaceMementoPath(&Directory, &IdentifierA).expect("path A");

		WriteMap(
			&PathA,

			&BBTreeMap::from([("folder.a".to_string(), json!("from-a"))]),
		);

		assert_eq!(
			super::Reconcile(&State, &Directory, &Previous).await,

			Some(PathA.clone())
		);

		assert_eq!(*State.WorkSpaceMementoPath.lock(), Some(PathA.clone()));

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("folder.a"),

			Some(json!("from-a"))
		);

		// Adding a second folder keeps the first folder's identity. The live
		// snapshot must be preserved, not re-read over from disk.
		#[cfg(not(feature = "ReactorMementos"))]
		State
			.Configuration
			.SetWorkSpaceMementoValue("live.key".to_string(), json!("live"));

		#[cfg(feature = "ReactorMementos")]
		State
			.Configuration
			.SetWorkSpaceMementoValue("live.key".to_string(), json!("live"))
			.await;

		WriteMap(
			&PathA,

			&BBTreeMap::from([("disk.stale".to_string(), json!(true))]),
		);

		let Previous = State.GetWorkSpaceIdentifier().expect("identifier A");

		SetFolders(
			&State,

			vec![FolderA, Folder("file:///tmp/land-folder-b", 1)],
		)
		.await;

		assert_eq!(
			super::Reconcile(&State, &Directory, &Previous).await,

			Some(PathA)
		);

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("live.key"),

			Some(json!("live"))
		);

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("folder.a"),

			Some(json!("from-a"))
		);

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("disk.stale"),

			None
		);

		// Switching to a different folder-only workspace repoints the path
		// and replaces the snapshot with that workspace's persisted map.
		let Previous = State.GetWorkSpaceIdentifier().expect("identifier A");

		SetFolders(&State, vec![FolderB.clone()]).await;

		let IdentifierB =
			State.GetWorkSpaceIdentifier().expect("folder-only identifier B");

		assert_ne!(IdentifierB, IdentifierA);

		let PathB =
			WorkSpaceMementoPath(&Directory, &IdentifierB).expect("path B");

		WriteMap(
			&PathB,

			&BBTreeMap::from([("folder.b".to_string(), json!("from-b"))]),
		);

		assert_eq!(
			super::Reconcile(&State, &Directory, &Previous).await,

			Some(PathB.clone())
		);

		assert_eq!(*State.WorkSpaceMementoPath.lock(), Some(PathB));

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("folder.b"),

			Some(json!("from-b"))
		);

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("folder.a"),

			None
		);

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("live.key"),

			None
		);

		// Closing the last folder returns to an empty window: clear the path
		// and reset the snapshot so no workspace keys leak out.
		let Previous = State.GetWorkSpaceIdentifier().expect("identifier B");

		SetFolders(&State, Vec::new()).await;

		assert_eq!(
			State.GetWorkSpaceIdentifier().expect("identifier"),

			"NO_WORKSPACE"
		);

		assert!(
			super::Reconcile(&State, &Directory, &Previous).await.is_none()
		);

		assert!(State.WorkSpaceMementoPath.lock().is_none());

		assert!(State.Configuration.GetWorkSpaceMemento().is_empty());

		let _ = std::fs::remove_dir_all(&Directory);
	});
}

#[cfg(not(feature = "ReactorWorkspaceState"))]
#[test]
fn sync_reconcile_hydrates_folder_only_open_and_clears_to_empty() {

	let Directory = TempDirectory("memento-workspace-sync-reconcile");

	let State = ApplicationState::default();

	let Previous = State.GetWorkSpaceIdentifier().expect("identifier");

	assert_eq!(Previous, "NO_WORKSPACE");

	State
		.Workspace
		.SetWorkSpaceFolders(vec![Folder("file:///tmp/land-sync-folder", 0)]);

	let Identifier = State.GetWorkSpaceIdentifier().expect("identifier");

	let Path =
		WorkSpaceMementoPath(&Directory, &Identifier).expect("folder path");

	WriteMap(
		&Path,

		&BBTreeMap::from([("sync.key".to_string(), json!("from-disk"))]),
	);

	assert_eq!(
		super::SyncReconcile(&State, &Directory, &Previous),

		Some(Path.clone())
	);

	assert_eq!(*State.WorkSpaceMementoPath.lock(), Some(Path));

	assert_eq!(
		State.Configuration.GetWorkSpaceMementoValue("sync.key"),

		Some(json!("from-disk"))
	);

	let Previous = State.GetWorkSpaceIdentifier().expect("identifier");

	State.Workspace.SetWorkSpaceFolders(Vec::new());

	assert_eq!(
		State.GetWorkSpaceIdentifier().expect("identifier"),

		"NO_WORKSPACE"
	);

	assert!(super::SyncReconcile(&State, &Directory, &Previous).is_none());

	assert!(State.WorkSpaceMementoPath.lock().is_none());

	assert!(State.Configuration.GetWorkSpaceMemento().is_empty());

	let _ = std::fs::remove_dir_all(&Directory);
}

#[test]
fn reconcile_switches_from_configuration_workspace_to_folder_only() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Directory = TempDirectory("memento-workspace-config-to-folder");

		let State = ApplicationState::default();

		let ConfigPath = Directory.join("Land.code-workspace");

		#[cfg(not(feature = "ReactorWorkspaceState"))]
		State.Workspace.SetConfigurationPath(Some(ConfigPath.clone()));

		#[cfg(feature = "ReactorWorkspaceState")]
		State.Workspace.SetConfigurationPath(Some(ConfigPath.clone())).await;

		SetFolders(&State, vec![Folder("file:///tmp/land-config-folder-a", 0)])
			.await;

		let ConfigIdentifier =
			State.GetWorkSpaceIdentifier().expect("configuration identifier");

		let ConfigStorage = WorkSpaceMementoPath(&Directory, &ConfigIdentifier)
			.expect("configuration workspace path");

		WriteMap(
			&ConfigStorage,

			&BBTreeMap::from([("config.key".to_string(), json!("config"))]),
		);

		// Hydrate the configuration-backed workspace first.
		assert_eq!(
			super::Reconcile(&State, &Directory, "NO_WORKSPACE").await,

			Some(ConfigStorage)
		);

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("config.key"),

			Some(json!("config"))
		);

		// Opening a plain folder clears the configuration path before the
		// folders are replaced, so the identity moves to the folder URI.
		let Previous =
			State.GetWorkSpaceIdentifier().expect("configuration identifier");

		#[cfg(not(feature = "ReactorWorkspaceState"))]
		State.Workspace.SetConfigurationPath(None);

		#[cfg(feature = "ReactorWorkspaceState")]
		State.Workspace.SetConfigurationPath(None).await;

		SetFolders(&State, vec![Folder("file:///tmp/land-plain-folder", 0)])
			.await;

		let FolderIdentifier =
			State.GetWorkSpaceIdentifier().expect("folder-only identifier");

		assert_ne!(FolderIdentifier, Previous);

		let FolderStorage = WorkSpaceMementoPath(&Directory, &FolderIdentifier)
			.expect("folder workspace path");

		WriteMap(
			&FolderStorage,

			&BBTreeMap::from([("folder.key".to_string(), json!("folder"))]),
		);

		assert_eq!(
			super::Reconcile(&State, &Directory, &Previous).await,

			Some(FolderStorage.clone())
		);

		assert_eq!(*State.WorkSpaceMementoPath.lock(), Some(FolderStorage));

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("folder.key"),

			Some(json!("folder"))
		);

		assert_eq!(
			State.Configuration.GetWorkSpaceMementoValue("config.key"),

			None
		);

		let _ = std::fs::remove_dir_all(&Directory);
	});
}

/// Builds a workspace folder DTO for `URI` at `Index`.
fn Folder(URI:&str, Index:usize) -> WorkSpaceFolderStateDTO {

	WorkSpaceFolderStateDTO::New(
		url::Url::parse(URI).expect("valid folder URI"),

		"land".to_string(),

		Index,
	)
	.expect("valid workspace folder")
}

/// Replaces the workspace folders through the active storage mode.
async fn SetFolders(
	State:&ApplicationState,

	Folders:Vec<WorkSpaceFolderStateDTO>,
) {

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	{
		State.Workspace.SetWorkSpaceFolders(Folders);
	}

	#[cfg(feature = "ReactorWorkspaceState")]
	{
		State.Workspace.SetWorkSpaceFolders(Folders).await;
	}
}

/// Creates a unique temporary directory for one test.
fn TempDirectory(Prefix:&str) -> std::path::PathBuf {

	static Next:AtomicU64 = AtomicU64::new(0);

	let ID = Next.fetch_add(1, Ordering::Relaxed);

	let Directory = std::env::temp_dir()
		.join(format!("land-{Prefix}-{}-{ID}", std::process::id()));

	std::fs::create_dir_all(&Directory).expect("create temp dir");

	Directory
}

/// Writes a memento map to `Path`, creating its parent directory.
fn WriteMap(Path:&std::path::Path, Map:&BBTreeMap<String, Value>) {

	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent).expect("create memento dir");
	}

	std::fs::write(
		Path,

		serde_json::to_string_pretty(Map).expect("serialize memento"),
	)
	.expect("write memento");
}

use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use super::{Boot, Fn as Enter, Path as WorkSpaceMementoPath};

use crate::ApplicationState::{
	DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	State::ApplicationState::StateApplicationState as ApplicationState,
};

use bbtree::unsync::BBTreeMap;
