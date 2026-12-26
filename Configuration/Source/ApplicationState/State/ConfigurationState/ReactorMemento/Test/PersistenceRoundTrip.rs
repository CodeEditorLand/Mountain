//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::Test::PersistenceRoundTrip: PersistenceRoundTrip

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Unique = format!(
			"land-memento-roundtrip-{}-{}",
			std::process::id(),
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.expect("clock")
				.as_nanos()
		);

		let Directory = std::env::temp_dir().join(Unique);

		let Path = Directory.join("global.json");

		let Original = HashMap::from([
			("alpha".to_string(), json!({"n": 1})),
			("beta".to_string(), json!([1, 2, 3])),
			("gamma".to_string(), json!("text")),
			("null".to_string(), Value::Null),
		]);

		// Save through the ConfigurationState writer (ReplaceAll command) and
		// the snapshot getter, then through the unchanged atomic saver.
		let State = ConfigurationState::default();

		State.SetGlobalMemento(Original.clone()).await;

		let Saved = State.GetGlobalMemento();

		assert_eq!(Saved, Original);

		MementoSaver::Fn(&Path, &Saved).await.expect("save memento");

		// Persistence format is unchanged: a pretty-printed JSON object keyed
		// by memento key.
		let Content =
			std::fs::read_to_string(&Path).expect("read saved memento");

		let Parsed:HashMap<String, Value> =
			serde_json::from_str(&Content).expect("parse saved memento");

		assert_eq!(Parsed, Original);

		// Both loaders return the persisted map unchanged.
		let Loaded =
			MementoLoader::LoadMementoWithRecovery::Fn(&Path).expect("load");

		assert_eq!(Loaded, Original);

		let BestEffort = MementoLoader::LoadInitialMementoFromDisk::Fn(&Path);

		assert_eq!(BestEffort, Original);

		// Hydrate a fresh reactor handle through ReplaceAll (the typed
		// whole-map command) and read the snapshot back.
		let Restored = Handle::new();

		Restored.ReplaceAll(Loaded.clone()).await;

		assert_eq!(Restored.GetAll(), Original);

		assert_eq!(Restored.Len(), Original.len());

		for (Key, Value) in &Original {
			assert_eq!(Restored.GetValue(Key), Some(Value.clone()));
		}

		// Save the restored snapshot through the same saver and reload it.
		let SecondPath = Directory.join("workspace.json");

		MementoSaver::Fn(&SecondPath, &Restored.GetAll())
			.await
			.expect("save restored");

		assert_eq!(
			MementoLoader::LoadInitialMementoFromDisk::Fn(&SecondPath),
			Original
		);

		// Boot-style synchronous seeding also round-trips without a runtime
		// write: the seeded snapshot is what later saves read back.
		let Seeded = Handle::new();

		assert!(Seeded.SeedInitial(Loaded));

		assert_eq!(Seeded.GetAll(), Original);

		// A missing file still loads as an empty map.
		let Missing = MementoLoader::LoadInitialMementoFromDisk::Fn(
			&Directory.join("missing.json"),
		);

		assert!(Missing.is_empty());

		let _ = std::fs::remove_dir_all(&Directory);
	});
}

use std::collections::HashMap;

use serde_json::{Value, json};

use super::super::Handle::Handle;
use crate::ApplicationState::{
	Internal::Persistence::{
		MementoLoader,
		MementoLoader::{LoadInitialMementoFromDisk, LoadMementoWithRecovery},
		MementoSaver,
	},
	State::ConfigurationState::Struct as ConfigurationState,
};
