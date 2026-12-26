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
		&HashMap::from([("boot.key".to_string(), json!("booted"))]),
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
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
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
			&HashMap::from([
				("workbench.panel".to_string(), json!({ "hidden":false })),
				("editor.tabs".to_string(), json!(["a.rs", "b.rs"])),
			]),
		);

		let Published = Enter(&State, &Directory, "workspace-one")
			.await
			.expect("first workspace published");

		assert_eq!(Published, FirstPath);

		assert_eq!(*State.WorkSpaceMementoPath.lock(), Some(FirstPath.clone()));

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
			&HashMap::from([(
				"workbench.panel".to_string(),
				json!({ "hidden":true }),
			)]),
		);

		let Published = Enter(&State, &Directory, "workspace-two")
			.await
			.expect("second workspace published");

		assert_eq!(Published, SecondPath);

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

		let Published = Enter(&State, &Directory, "workspace-three")
			.await
			.expect("third workspace published");

		assert_eq!(Published, ThirdPath);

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
			&HashMap::from([("persisted.key".to_string(), json!("from-disk"))]),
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

/// Creates a unique temporary directory for one test.
fn TempDirectory(Prefix:&str) -> std::path::PathBuf {
	static Next:AtomicU64 = AtomicU64::new(0);

	let Id = Next.fetch_add(1, Ordering::Relaxed);

	let Directory = std::env::temp_dir()
		.join(format!("land-{Prefix}-{}-{Id}", std::process::id()));

	std::fs::create_dir_all(&Directory).expect("create temp dir");

	Directory
}

/// Writes a memento map to `Path`, creating its parent directory.
fn WriteMap(Path:&std::path::Path, Map:&HashMap<String, Value>) {
	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent).expect("create memento dir");
	}

	std::fs::write(
		Path,
		serde_json::to_string_pretty(Map).expect("serialize memento"),
	)
	.expect("write memento");
}

use std::{
	collections::HashMap,
	sync::atomic::{AtomicU64, Ordering},
};

use serde_json::{Value, json};

use super::{Boot, Fn as Enter, Path as WorkSpaceMementoPath};
use crate::ApplicationState::State::ApplicationState::Struct as ApplicationState;
