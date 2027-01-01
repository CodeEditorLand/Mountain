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

		let Original = BBTreeMap::from([
			("alpha".to_string(), json!({"n": 1})),

			("beta".to_string(), json!([1, 2, 3])),

			("gamma".to_string(), json!("text")),

			("null".to_string(), Value::Null),
		]);

		// Save through the ConfigurationState writer (ReplaceAll command) and
		// the snapshot getter, then through the shared persistence owner's
		// Mountain binding.
		let State = ConfigurationState::default();

		State.SetGlobalMemento(Original.clone()).await;

		let Saved = State.GetGlobalMemento();

		assert_eq!(Saved, Original);

		MementoStore::Save(&Path, &Saved).expect("save memento");

		// The owner persists a typed, versioned envelope with deterministic
		// entries.
		let Content =
			std::fs::read_to_string(&Path).expect("read saved memento");

		let Raw:Value =
			serde_json::from_str(&Content).expect("parse saved memento");

		assert_eq!(
			Raw.get("format").and_then(Value::as_str),

			Some(Hosted::Persistence::Record::Format)
		);

		assert_eq!(
			Raw.get("schema").and_then(Value::as_str),

			Some(MementoStore::Schema)
		);

		assert_eq!(
			Raw.get("version").and_then(Value::as_u64),

			Some(u64::from(Hosted::Persistence::Record::CurrentVersion))
		);

		let Parsed:BBTreeMap<String, Value> = Raw
			.get("entries")
			.and_then(Value::as_object)
			.expect("envelope entries")
			.iter()
			.map(|(Key, Value)| (Key.clone(), Value.clone()))
			.collect();

		assert_eq!(Parsed, Original);

		// Both loader bindings return the persisted map unchanged.
		let Loaded =
			MementoStore::Load_Result(&Path).expect("load with result");

		assert_eq!(Loaded, Original);

		assert_eq!(MementoStore::Load(&Path), Original);

		// Hydrate a fresh reactor handle through ReplaceAll (the typed
		// whole-map command) and read the snapshot back.
		let Restored = Handle::new();

		Restored.ReplaceAll(Loaded.clone()).await;

		assert_eq!(Restored.GetAll(), Original);

		assert_eq!(Restored.Len(), Original.len());

		for (Key, Value) in &Original {
			assert_eq!(Restored.GetValue(Key), Some(Value.clone()));
		}

		// Save the restored snapshot through the same binding and reload it.
		let SecondPath = Directory.join("workspace.json");

		MementoStore::Save(&SecondPath, &Restored.GetAll())
			.expect("save restored");

		assert_eq!(MementoStore::Load(&SecondPath), Original);

		// Boot-style synchronous seeding also round-trips without a runtime
		// write: the seeded snapshot is what later saves read back.
		let Seeded = Handle::new();

		assert!(Seeded.SeedInitial(Loaded));

		assert_eq!(Seeded.GetAll(), Original);

		// A missing file still loads as an empty map.
		let Missing = MementoStore::Load(&Directory.join("missing.json"));

		assert!(Missing.is_empty());

		let _ = std::fs::remove_dir_all(&Directory);
	});
}


use serde_json::{Value, json};

use super::super::Handle::Handle;

use crate::ApplicationState::{
	Internal::Persistence::MementoStore,
	State::ConfigurationState::StateConfigurationState as ConfigurationState,
};

use bbtree::unsync::BBTreeMap;
