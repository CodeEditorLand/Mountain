//! # LibraryMountain::IPC::ReactorConformance::State::Mementos: memento-scope reactor checks
//!
//! ## Contract
//!
//! - With `ReactorMementos`, exercises the real `ConfigurationState` memento
//!   handles: global/workspace scope independence, per-key set/get/clear,
//!   whole-map replacement, all-map reads, typed async reads, snapshot
//!   immutability, working-copy commits, boot seeding and persistence
//!   round-trips through the unchanged saver and loaders.
//! - Without `ReactorMementos`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default
//!   `BBTreeMap` implementation is not compared in process.
//! - Persistence uses a fresh temporary directory per run; the on-disk format
//!   is the unchanged pretty-printed JSON object keyed by memento key.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Mementos` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorMementos")]
	{
		use std::sync::Arc;

		use serde_json::{Value, json};

		use crate::{
			ApplicationState::{
				Internal::Persistence::MementoStore,
				State::ConfigurationState::{
					ReactorMemento::Handle::Handle as MementoHandle,
					StateConfigurationState as ConfigurationState,
				},
			},
			IPC::ReactorConformance::Runtime::{Run, TempDirectory},
		};

		use super::Check::Fn as Verify;

		let Family = "Mementos";

		let Global_Endpoint = "Mementos::GlobalMemento";

		let Snapshot_Endpoint = "Mementos::Snapshot";

		Suite::new(
			"State::Mementos",

			Family,

			vec![
				Verify(
					"global-and-workspace-scopes-are-independent",

					Global_Endpoint,

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async move {
							assert!(State.GetGlobalMemento().is_empty());

							assert!(State.GetWorkSpaceMemento().is_empty());

							State
								.SetGlobalMementoValue(
									"shared".to_string(),

									json!("global"),
								)
								.await;

							State
								.SetWorkSpaceMementoValue(
									"shared".to_string(),

									json!("workspace"),
								)
								.await;

							State
								.SetGlobalMementoValue(
									"global-only".to_string(),

									json!(1),
								)
								.await;

							State
								.SetWorkSpaceMementoValue(
									"workspace-only".to_string(),

									json!(2),
								)
								.await;

							assert_eq!(
								State.GetGlobalMementoValue("shared"),

								Some(json!("global"))
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("shared"),

								Some(json!("workspace"))
							);

							assert_eq!(State.GetGlobalMemento().len(), 2);

							assert_eq!(State.GetWorkSpaceMemento().len(), 2);

							assert_eq!(
								State.GetGlobalMementoValue("workspace-only"),

								None
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("global-only"),

								None
							);

							// Clearing the global scope leaves the workspace
							// scope untouched.
							State.ClearGlobalMemento().await;

							assert!(State.GetGlobalMemento().is_empty());

							assert_eq!(
								State.GetGlobalMementoValue("shared"),

								None
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("shared"),

								Some(json!("workspace"))
							);

							assert_eq!(State.GetWorkSpaceMemento().len(), 2);

							// Replacing the workspace map whole leaves the
							// global scope untouched.
							State
								.SetGlobalMementoValue(
									"global-again".to_string(),

									json!("kept"),
								)
								.await;

							State
								.SetWorkSpaceMemento(BBTreeMap::from([
									("k".to_string(), json!(1)),

									("other".to_string(), json!(2)),
								]))
								.await;

							assert_eq!(State.GetWorkSpaceMemento().len(), 2);

							assert_eq!(State.GetGlobalMemento().len(), 1);

							assert_eq!(
								State.GetGlobalMementoValue("global-again"),

								Some(json!("kept"))
							);

							// Clearing one workspace value leaves its siblings
							// and the global scope intact.
							State.ClearWorkSpaceMementoValue("k").await;

							assert_eq!(
								State.GetWorkSpaceMementoValue("k"),

								None
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("other"),

								Some(json!(2))
							);

							assert_eq!(
								State.GetGlobalMementoValue("global-again"),

								Some(json!("kept"))
							);

							// Replacing the global map whole leaves the
							// workspace scope untouched.
							State
								.SetGlobalMemento(BBTreeMap::from([(
									"g".to_string(),

									json!(true),
								)]))
								.await;

							assert_eq!(State.GetGlobalMemento().len(), 1);

							assert_eq!(
								State.GetGlobalMementoValue("g"),

								Some(json!(true))
							);

							assert_eq!(
								State.GetGlobalMementoValue("global-again"),

								None
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("other"),

								Some(json!(2))
							);

							// Clearing the workspace scope leaves the global
							// scope untouched.
							State.ClearWorkSpaceMemento().await;

							assert!(State.GetWorkSpaceMemento().is_empty());

							assert_eq!(
								State.GetWorkSpaceMementoValue("other"),

								None
							);

							assert_eq!(
								State.GetGlobalMementoValue("g"),

								Some(json!(true))
							);
						});
					},
				),

				Verify(
					"global-set-get-replace-all-and-clear-parity",

					Global_Endpoint,

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async move {
							assert!(State.GetGlobalMemento().is_empty());

							assert_eq!(
								State.GetGlobalMementoValue("missing"),

								None
							);

							let Handle = State.MementoGlobalStorage.clone();

							assert!(Handle.IsEmpty());

							assert_eq!(Handle.Len(), 0);

							let Shapes:Vec<(&str, Value)> = vec![
								("null", Value::Null),
								("flag", json!(true)),
								("text", json!("value")),
								("count", json!(42)),
								("list", json!([1, 2, 3])),
								("nested", json!({ "a":{ "b":[true, null] } })),
							];

							for (Key, Value_) in &Shapes {
								State
									.SetGlobalMementoValue(
										Key.to_string(),

										Value_.clone(),
									)
									.await;

								assert_eq!(
									State.GetGlobalMementoValue(Key),

									Some(Value_.clone()),

									"global memento value for {Key}"
								);
							}

							assert_eq!(
								State.GetGlobalMemento().len(),

								Shapes.len()
							);

							// Overwriting replaces the value and keeps the key
							// count.
							State
								.SetGlobalMementoValue(
									"text".to_string(),

									json!("overwritten"),
								)
								.await;

							assert_eq!(
								State.GetGlobalMementoValue("text"),

								Some(json!("overwritten"))
							);

							assert_eq!(
								State.GetGlobalMemento().len(),

								Shapes.len()
							);

							// Returned maps are detached copies: mutating them
							// cannot change the stored snapshot.
							let mut Snapshot = State.GetGlobalMemento();

							Snapshot.insert("injected".to_string(), json!(1));

							Snapshot.remove("text");

							assert_eq!(
								State.GetGlobalMementoValue("injected"),

								None
							);

							assert_eq!(
								State.GetGlobalMementoValue("text"),

								Some(json!("overwritten"))
							);

							assert_eq!(
								State.GetGlobalMemento().len(),

								Shapes.len()
							);

							// Typed read commands are linearized with writes.
							assert_eq!(
								Handle.GetValueAsync("count").await,

								Some(json!(42))
							);

							let All = Handle
								.GetAllAsync()
								.await
								.expect("typed get all");

							assert_eq!(All.len(), Shapes.len());

							assert_eq!(All.get("null"), Some(&Value::Null));

							// Whole-map replacement drops every old key and
							// installs the new map.
							let Replacement = BBTreeMap::from([
								("gamma".to_string(), json!(true)),

								("delta".to_string(), Value::Null),

								(
									"alpha".to_string(),

									json!({ "replaced":true }),
								),
							]);

							State.SetGlobalMemento(Replacement.clone()).await;

							assert_eq!(State.GetGlobalMemento(), Replacement);

							assert_eq!(
								State.GetGlobalMementoValue("null"),

								None
							);

							assert_eq!(
								State.GetGlobalMementoValue("text"),

								None
							);

							assert_eq!(
								State.GetGlobalMementoValue("alpha"),

								Some(json!({ "replaced":true }))
							);

							// Clearing empties the global map and its handle.
							State.ClearGlobalMemento().await;

							assert!(State.GetGlobalMemento().is_empty());

							assert_eq!(
								State.GetGlobalMementoValue("alpha"),

								None
							);

							assert!(Handle.IsEmpty());

							assert_eq!(Handle.Len(), 0);
						});
					},
				),

				Verify(
					"workspace-set-get-clear-replace-parity",

					"Mementos::WorkSpaceMemento",

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async move {
							assert!(State.GetWorkSpaceMemento().is_empty());

							assert_eq!(
								State.GetWorkSpaceMementoValue("missing"),

								None
							);

							State
								.SetWorkSpaceMementoValue(
									"alpha".to_string(),

									json!({ "n":1 }),
								)
								.await;

							State
								.SetWorkSpaceMementoValue(
									"beta".to_string(),

									json!([1, 2, 3]),
								)
								.await;

							State
								.SetWorkSpaceMementoValue(
									"gamma".to_string(),

									Value::Null,
								)
								.await;

							assert_eq!(
								State.GetWorkSpaceMementoValue("alpha"),

								Some(json!({ "n":1 }))
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("beta"),

								Some(json!([1, 2, 3]))
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("gamma"),

								Some(Value::Null)
							);

							assert_eq!(State.GetWorkSpaceMemento().len(), 3);

							State
								.SetWorkSpaceMementoValue(
									"alpha".to_string(),

									json!("overwritten"),
								)
								.await;

							assert_eq!(
								State.GetWorkSpaceMementoValue("alpha"),

								Some(json!("overwritten"))
							);

							assert_eq!(State.GetWorkSpaceMemento().len(), 3);

							State.ClearWorkSpaceMementoValue("beta").await;

							assert_eq!(
								State.GetWorkSpaceMementoValue("beta"),

								None
							);

							assert_eq!(State.GetWorkSpaceMemento().len(), 2);

							// Clearing a missing key is a no-op.
							State.ClearWorkSpaceMementoValue("missing").await;

							assert_eq!(State.GetWorkSpaceMemento().len(), 2);

							State.ClearWorkSpaceMementoValue("gamma").await;

							assert_eq!(
								State.GetWorkSpaceMementoValue("gamma"),

								None
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("alpha"),

								Some(json!("overwritten"))
							);

							let mut Detached = State.GetWorkSpaceMemento();

							Detached.insert("injected".to_string(), json!(1));

							assert_eq!(
								State.GetWorkSpaceMementoValue("injected"),

								None
							);

							let Replacement = BBTreeMap::from([
								("only".to_string(), json!(true)),

								("other".to_string(), json!({ "k":1 })),
							]);

							State
								.SetWorkSpaceMemento(Replacement.clone())
								.await;

							assert_eq!(
								State.GetWorkSpaceMemento(),

								Replacement
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("alpha"),

								None
							);

							assert_eq!(
								State.GetWorkSpaceMementoValue("only"),

								Some(json!(true))
							);

							State.ClearWorkSpaceMemento().await;

							assert!(State.GetWorkSpaceMemento().is_empty());

							assert_eq!(
								State.GetWorkSpaceMementoValue("only"),

								None
							);
						});
					},
				),

				Verify(
					"snapshot-reads-reflect-writes-and-stay-immutable",

					Snapshot_Endpoint,

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async move {
							let Handle = State.MementoGlobalStorage.clone();

							let Before = Handle.Snapshot();

							assert!(Before.is_empty());

							Handle
								.SetValue("alpha".to_string(), json!({ "n":1 }))
								.await;

							assert_eq!(
								Handle.GetValue("alpha"),

								Some(json!({ "n":1 }))
							);

							assert_eq!(Handle.GetAll().len(), 1);

							assert_eq!(Handle.Len(), 1);

							assert!(!Handle.IsEmpty());

							assert!(
								Before.is_empty(),

								"published snapshot must stay immutable"
							);

							let After = Handle.Snapshot();

							assert!(
								!Arc::ptr_eq(&Before, &After),

								"a write must publish a fresh snapshot"
							);

							assert_eq!(
								After.read("alpha", |_, Value_| Value_.clone()),

								Some(json!({ "n":1 }))
							);

							// Overwriting publishes a new snapshot and leaves
							// the old one intact.
							Handle
								.SetValue("alpha".to_string(), json!({ "n":2 }))
								.await;

							assert_eq!(
								Handle.GetValue("alpha"),

								Some(json!({ "n":2 }))
							);

							assert_eq!(
								After.read("alpha", |_, Value_| Value_.clone()),

								Some(json!({ "n":1 })),

								"overwrite must not mutate the old snapshot"
							);

							assert_eq!(
								Handle.GetValueAsync("alpha").await,

								Some(json!({ "n":2 }))
							);

							assert_eq!(
								Handle.GetAllAsync().await.map(|All| All.len()),

								Some(1)
							);

							// A working copy mutates locally, the published
							// snapshot stays immutable, and `ReplaceSnapshot`
							// commits the working map whole.
							let Published = Handle.Snapshot();

							let Working = Handle.WorkingCopy();

							Working.remove("alpha");

							let _ =
								Working.insert("beta".to_string(), json!(5));

							let _ = Working.insert(
								"alpha".to_string(),

								json!({ "working":true }),
							);

							assert_eq!(
								Published
									.read("alpha", |_, Value_| Value_.clone()),

								Some(json!({ "n":2 })),

								"working copy must not mutate the published snapshot"
							);

							assert_eq!(
								Handle.GetValue("alpha"),

								Some(json!({ "n":2 }))
							);

							Handle.ReplaceSnapshot(&Working).await;

							assert_eq!(
								Handle.GetValue("alpha"),

								Some(json!({ "working":true }))
							);

							assert_eq!(Handle.GetValue("beta"), Some(json!(5)));

							assert_eq!(Handle.Len(), 2);

							assert_eq!(
								Published
									.read("alpha", |_, Value_| Value_.clone()),

								Some(json!({ "n":2 })),

								"old published snapshot intact after replace"
							);

							Handle.ClearValue("alpha").await;

							assert_eq!(Handle.GetValue("alpha"), None);

							assert_eq!(Handle.GetValue("beta"), Some(json!(5)));

							Handle.ClearAll().await;

							assert!(Handle.IsEmpty());

							assert_eq!(Handle.Len(), 0);

							assert_eq!(
								Published
									.read("alpha", |_, Value_| Value_.clone()),

								Some(json!({ "n":2 })),

								"old published snapshot intact after clear"
							);
						});
					},
				),

				Verify(
					"boot-seeding-and-running-handle-replacement",

					Snapshot_Endpoint,

					Family,

					|| {
						Run(async {
							let Handle = MementoHandle::new();

							assert!(Handle.IsEmpty());

							let Initial = BBTreeMap::from([
								("alpha".to_string(), json!({ "n":1 })),

								("beta".to_string(), json!([1, 2])),
							]);

							assert!(
								Handle.SeedInitial(Initial.clone()),

								"a fresh handle accepts boot seeding"
							);

							assert_eq!(Handle.GetAll(), Initial);

							assert_eq!(Handle.Len(), 2);

							let Seeded = Handle.Snapshot();

							assert_eq!(
								Seeded
									.read("alpha", |_, Value_| Value_.clone()),

								Some(json!({ "n":1 }))
							);

							// The first async write starts the actor from the
							// seeded snapshot and keeps the seeded keys.
							Handle
								.SetValue("gamma".to_string(), json!(true))
								.await;

							assert_eq!(Handle.Len(), 3);

							assert_eq!(
								Handle.GetValue("alpha"),

								Some(json!({ "n":1 }))
							);

							assert_eq!(
								Handle.GetValue("gamma"),

								Some(json!(true))
							);

							// Once started, seeding is refused and leaves the
							// snapshot unchanged.
							assert!(
								!Handle.SeedInitial(BBTreeMap::from([(
									"other".to_string(),

									json!(0),
								)])),

								"a running handle refuses SeedInitial"
							);

							assert_eq!(Handle.GetValue("other"), None);

							assert_eq!(Handle.Len(), 3);

							// Typed whole-map replacement installs the
							// persisted map on a running handle.
							let Replacement = BBTreeMap::from([(
								"only".to_string(),

								json!("replaced"),
							)]);

							Handle.ReplaceAll(Replacement.clone()).await;

							assert_eq!(Handle.GetAll(), Replacement);

							assert_eq!(Handle.GetValue("alpha"), None);

							assert_eq!(Handle.Len(), 1);

							assert!(
								Seeded
									.read("alpha", |_, Value_| Value_.clone())
									.is_some(),

								"seeded snapshot stays intact"
							);
						});
					},
				),

				Verify(
					"concurrent-writes-keep-every-key",

					Global_Endpoint,

					Family,

					|| {
						let State = ConfigurationState::default();

						Run(async move {
							let Handle = State.MementoGlobalStorage.clone();

							let mut Tasks = Vec::new();

							for Index in 0..16u32 {
								let Shared = Handle.clone();

								Tasks.push(Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
									Shared
										.SetValue(
											format!("key{Index}"),

											json!(Index),
										)
										.await;
								}).expect("Hosted::Execution spawn requires a Tokio runtime"));
							}

							for Task in Tasks {
								Task.await.expect("memento writer task");
							}

							assert_eq!(
								Handle.Len(),

								16,

								"every concurrent memento write must survive"
							);

							for Index in 0..16u32 {
								assert_eq!(
									Handle.GetValue(&format!("key{Index}")),

									Some(json!(Index)),

									"concurrent memento key{Index} must be readable"
								);
							}

							assert_eq!(State.GetGlobalMemento().len(), 16);

							assert_eq!(
								State.GetGlobalMementoValue("key7"),

								Some(json!(7))
							);
						});
					},
				),

				Verify(
					"persistence-round-trip-through-saver-and-loaders",

					"Mementos::Persistence",

					Family,

					|| {
						let Dir = TempDirectory::Fn("mementos");

						Run(async move {
							let Path = Dir.join("global.json");

							let Original = BBTreeMap::from([
								("alpha".to_string(), json!({ "n":1 })),

								("beta".to_string(), json!([1, 2, 3])),

								("gamma".to_string(), json!("text")),

								("null".to_string(), Value::Null),
							]);

							// Save through the ConfigurationState writer
							// (ReplaceAll command) and the snapshot getter,
							// then through the unchanged atomic saver.
							let State = ConfigurationState::default();

							State.SetGlobalMemento(Original.clone()).await;

							let Saved = State.GetGlobalMemento();

							assert_eq!(Saved, Original);

							MementoStore::Save(&Path, &Saved)
								.expect("save memento");

							// Persistence format is the typed, versioned
							// envelope owned by Hosted::Persistence.
							let Content = std::fs::read_to_string(&Path)
								.expect("read saved memento");

							let Raw:Value = serde_json::from_str(&Content)
								.expect("parse saved memento");

							assert_eq!(
								Raw.get("format").and_then(Value::as_str),

								Some(Hosted::Persistence::Record::Format)
							);

							assert_eq!(
								Raw.get("schema").and_then(Value::as_str),

								Some(MementoStore::Schema)
							);

							let Parsed:BBTreeMap<String, Value> = Raw
								.get("entries")
								.and_then(Value::as_object)
								.expect("envelope entries")
								.iter()
								.map(|(Key, Value_)| {
									(Key.clone(), Value_.clone())
								})
								.collect();

							assert_eq!(Parsed, Original);

							// Both loaders return the persisted map unchanged.
							let Loaded = MementoStore::Load_Result(&Path)
								.expect("load memento with recovery");

							assert_eq!(Loaded, Original);

							let BestEffort = MementoStore::Load(&Path);

							assert_eq!(BestEffort, Original);

							// Hydrate a fresh reactor handle through the typed
							// whole-map command and read the snapshot back.
							let Restored = MementoHandle::new();

							Restored.ReplaceAll(Loaded.clone()).await;

							assert_eq!(Restored.GetAll(), Original);

							assert_eq!(Restored.Len(), Original.len());

							for (Key, Value_) in &Original {
								assert_eq!(
									Restored.GetValue(Key),

									Some(Value_.clone()),

									"restored memento value for {Key}"
								);
							}

							// Save the restored snapshot through the same
							// saver and reload it.
							let SecondPath = Dir.join("workspace.json");

							MementoStore::Save(&SecondPath, &Restored.GetAll())
								.expect("save restored memento");

							assert_eq!(
								MementoStore::Load(&SecondPath),

								Original
							);

							// Boot-style synchronous seeding also round-trips
							// without a runtime write.
							let Seeded = MementoHandle::new();

							assert!(Seeded.SeedInitial(Loaded));

							assert_eq!(Seeded.GetAll(), Original);

							// A missing file still loads as an empty map.
							let Missing =
								MementoStore::Load(&Dir.join("missing.json"));

							assert!(Missing.is_empty());
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorMementos"))]
	{
		Unsupported("State::Mementos", "Mementos", "ReactorMementos")
	}
}

use bbtree::unsync::BBTreeMap;
