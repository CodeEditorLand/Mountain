//! # LibraryMountain::Binary::Main::AppLifecycle::MementoFlush::Test: flush hook persistence tests

#[test]
fn hook_persists_global_and_workspace_snapshots_until_guard_drops() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Directory = TempDirectory("memento-flush");

		let GlobalPath = Directory.join("global.json");

		let WorkSpacePath = Directory.join("workspace.json");

		let State = Arc::new(ApplicationState::default());

		*State.GlobalMementoPath.lock() = GlobalPath.clone();

		*State.WorkSpaceMementoPath.lock() = Some(WorkSpacePath.clone());

		let Guard = Register(&State);

		State
			.Configuration
			.StoreImmediatelyGlobalMementoValue(
				"global.key".to_string(),
				Some(json!("global-value")),
				Target::Machine,
			)
			.await;

		State
			.Configuration
			.StoreImmediatelyWorkSpaceMementoValue(
				"workspace.key".to_string(),
				Some(json!({ "n":1 })),
				Target::User,
			)
			.await;

		let GlobalSaved = ReadMap(&GlobalPath);

		let WorkSpaceSaved = ReadMap(&WorkSpacePath);

		assert_eq!(GlobalSaved.get("global.key"), Some(&json!("global-value")));

		assert_eq!(
			WorkSpaceSaved.get("workspace.key"),
			Some(&json!({ "n":1 }))
		);

		// Dropping the guard unregisters the hook: later writes stay in
		// memory and the on-disk snapshot is unchanged.
		drop(Guard);

		State
			.Configuration
			.StoreImmediatelyGlobalMementoValue(
				"global.after".to_string(),
				Some(json!(2)),
				Target::Machine,
			)
			.await;

		assert_eq!(
			State.Configuration.GetGlobalMementoValue("global.after"),
			Some(json!(2))
		);

		let GlobalAfter = ReadMap(&GlobalPath);

		assert!(!GlobalAfter.contains_key("global.after"));

		let _ = std::fs::remove_dir_all(&Directory);
	});
}

#[test]
fn hook_skips_empty_global_and_missing_workspace_paths() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Directory = TempDirectory("memento-flush-skip");

		let WorkSpacePath = Directory.join("workspace.json");

		let State = Arc::new(ApplicationState::default());

		let Guard = Register(&State);

		// Default paths: global path empty, workspace path None. Neither
		// scope writes a file.
		State
			.Configuration
			.StoreImmediatelyGlobalMementoValue(
				"global.skipped".to_string(),
				Some(json!(1)),
				Target::Machine,
			)
			.await;

		State
			.Configuration
			.StoreImmediatelyWorkSpaceMementoValue(
				"workspace.skipped".to_string(),
				Some(json!(1)),
				Target::User,
			)
			.await;

		assert!(!WorkSpacePath.exists());

		// Publishing the workspace path is picked up on the next flush; the
		// still-empty global path stays skipped.
		*State.WorkSpaceMementoPath.lock() = Some(WorkSpacePath.clone());

		State
			.Configuration
			.StoreImmediatelyWorkSpaceMementoValue(
				"workspace.key".to_string(),
				Some(json!(7)),
				Target::User,
			)
			.await;

		let Saved = ReadMap(&WorkSpacePath);

		assert_eq!(Saved.get("workspace.key"), Some(&json!(7)));

		assert_eq!(Saved.get("workspace.skipped"), Some(&json!(1)));

		assert!(!Saved.contains_key("global.skipped"));

		drop(Guard);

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

/// Reads a persisted memento file into a map.
fn ReadMap(Path:&std::path::Path) -> HashMap<String, Value> {
	let Content =
		std::fs::read_to_string(Path).expect("read persisted memento");

	serde_json::from_str(&Content).expect("parse persisted memento")
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use serde_json::{Value, json};

use super::Register;
use crate::ApplicationState::State::{
	ApplicationState::Struct as ApplicationState,
	ConfigurationState::MementoChange::Target::Enum as Target,
};
