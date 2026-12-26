//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Test::MergeReplaceRemoveClearParity: MergeReplaceRemoveClearParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Handle::new();

		let Reference = Reference::new();

		// Merge into a missing identifier creates the entry.
		let Metadata = Fields(json!({"pinned": true, "preRelease": false}));

		let Merged = State.Merge("acme.alpha", &Metadata).await.expect("merge");

		assert_eq!(Merged, json!({"pinned": true, "preRelease": false}));

		assert_eq!(Merged, Reference.Merge("acme.alpha", &Metadata));

		AssertParity(&State, &Reference);

		// Missing reads are `None` on both paths.
		assert_eq!(State.Get("acme.missing"), None);

		assert_eq!(Reference.Get("acme.missing"), None);

		// Shallow merge keeps existing fields, overwrites overlapping ones and
		// adds new ones.
		let Metadata = Fields(json!({"preRelease": true, "uuid": "u-1"}));

		let Merged = State.Merge("acme.alpha", &Metadata).await.expect("merge");

		assert_eq!(
			Merged,

			json!({"pinned": true, "preRelease": true, "uuid": "u-1"})
		);

		assert_eq!(Merged, Reference.Merge("acme.alpha", &Metadata));

		AssertParity(&State, &Reference);

		// Merging an empty object leaves the stored entry unchanged.
		let EmptyFields = Fields(json!({}));

		let Merged =
			State.Merge("acme.alpha", &EmptyFields).await.expect("merge");

		assert_eq!(
			Merged,

			json!({"pinned": true, "preRelease": true, "uuid": "u-1"})
		);

		assert_eq!(Merged, Reference.Merge("acme.alpha", &EmptyFields));

		// Nested objects replace the stored one whole (shallow merge).
		let Metadata = Fields(json!({"keep": 1, "nested": {"a": 1, "b": 2}}));

		let _ = State.Merge("acme.nested", &Metadata).await.expect("merge");

		let _ = Reference.Merge("acme.nested", &Metadata);

		let Metadata = Fields(json!({"nested": {"a": 9}}));

		let Merged =
			State.Merge("acme.nested", &Metadata).await.expect("merge");

		assert_eq!(Merged, json!({"nested": {"a": 9}, "keep": 1}));

		assert_eq!(Merged, Reference.Merge("acme.nested", &Metadata));

		// Merging an empty object into a missing identifier stores `{}`.
		let Merged =
			State.Merge("acme.empty", &EmptyFields).await.expect("merge");

		assert_eq!(Merged, json!({}));

		assert_eq!(Merged, Reference.Merge("acme.empty", &EmptyFields));

		assert_eq!(State.Get("acme.empty"), Some(json!({})));

		// Identifiers are stored verbatim (callers lowercase before calling).
		let Metadata = Fields(json!({"pinned": true}));

		let _ = State.Merge("Acme.Case", &Metadata).await.expect("merge");

		let _ = Reference.Merge("Acme.Case", &Metadata);

		assert!(State.Contains("Acme.Case"));

		assert!(!State.Contains("acme.case"));

		// Returned values are detached clones: mutating them cannot change the
		// stored entry.
		let mut Detached = State.Get("acme.alpha").expect("stored alpha");

		Detached["pinned"] = json!(false);

		assert_eq!(
			State.Get("acme.alpha"),

			Some(json!({"pinned": true, "preRelease": true, "uuid": "u-1"}))
		);

		let Metadata = Fields(json!({"pinned": true}));

		let mut Returned =
			State.Merge("acme.detached", &Metadata).await.expect("merge");

		let _ = Reference.Merge("acme.detached", &Metadata);

		Returned["pinned"] = json!(false);

		assert_eq!(State.Get("acme.detached"), Some(json!({"pinned": true})));

		AssertParity(&State, &Reference);

		// Entries are ordered by ascending identifier.
		for ID in ["acme.zeta", "acme.middle", "acme.beta"] {
			let Metadata = Field(ID, json!(ID));

			let _ = State.Merge(ID, &Metadata).await.expect("merge order");

			let _ = Reference.Merge(ID, &Metadata);
		}

		let Keys = Keys(&State.GetAll());

		assert_eq!(Keys, Reference.Keys());

		assert_eq!(
			Keys,

			vec![
				"Acme.Case".to_string(),

				"acme.alpha".to_string(),

				"acme.beta".to_string(),

				"acme.detached".to_string(),

				"acme.empty".to_string(),

				"acme.middle".to_string(),

				"acme.nested".to_string(),

				"acme.zeta".to_string(),
			]
		);

		// Remove reports whether an entry existed and drops only that entry.
		assert_eq!(State.Remove("acme.beta").await, Some(true));

		assert!(Reference.Remove("acme.beta"));

		assert_eq!(State.Get("acme.beta"), None);

		assert_eq!(State.Remove("acme.beta").await, Some(false));

		assert!(!Reference.Remove("acme.beta"));

		assert_eq!(State.Remove("acme.missing").await, Some(false));

		assert!(!Reference.Remove("acme.missing"));

		AssertParity(&State, &Reference);

		// Clear reports how many entries were removed and empties the map;
		// a second Clear removes nothing.
		let ExpectedRemoved = Reference.Keys().len();

		assert_eq!(State.Clear().await, Some(ExpectedRemoved));

		assert_eq!(Reference.Clear(), ExpectedRemoved);

		assert!(State.IsEmpty());

		assert_eq!(State.Len(), 0);

		assert!(State.GetAll().is_empty());

		assert_eq!(State.Clear().await, Some(0));

		assert_eq!(Reference.Clear(), 0);

		AssertParity(&State, &Reference);
	});
}

#[test]
fn NonObjectEntryReplaced() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// A non-object stored value cannot be produced through `Merge`, but
		// the defensive branch must still replace it with the metadata object.
		let Initial = BBTreeMap::new();

		let _ =
			Initial.insert("publisher.odd".to_string(), json!("not-an-object"));

		let Published = Latest::new(Arc::new(BBTreeMap::new()));

		let (Actor, _Task) = spawn(
			ExtensionMetadataReactor::new(Arc::new(Initial), Published.clone()),

			CommandCapacity,

			|_Event:()| {},
		);

		let (Reply, Applied) = oneshot::channel();

		Actor
			.send(Command::Merge {
				id:"publisher.odd".to_string(),

				metadata:Fields(json!({"pinned": true})),

				reply:Reply,
			})
			.await
			.expect("send merge");

		assert_eq!(
			Applied.await.expect("merge reply"),

			json!({"pinned": true})
		);

		let Snapshot = Published.borrow();

		assert_eq!(
			Snapshot.read("publisher.odd", |_, Stored| Stored.clone()),

			Some(json!({"pinned": true}))
		);
	});
}

/// Mirrors the default `OnceLock<Mutex<BBTreeMap<...>>>` implementation so the
/// reactor can be compared against it step by step.
struct Reference {

	Map:Mutex<BBTreeMap<String, Value>>,
}

impl Reference {

	fn new() -> Self { Self { Map:Mutex::new(BBTreeMap::new()) } }

	fn Merge(&self, ID:&str, Metadata:&Map<String, Value>) -> Value {
		let mut Guard = self.Map.lock();

		let mut Merged = Guard
			.read(ID, |_, Stored| Stored.clone())
			.unwrap_or_else(|| json!({}));

		match Merged {
			Value::Object(ref mut Fields) => {
				for (Key, Entry) in Metadata {
					Fields.insert(Key.clone(), Entry.clone());
				}
			},

			_ => {
				Merged = Value::Object(Metadata.clone());
			},
		}

		let _ = Guard.insert(ID.to_string(), Merged.clone());

		Merged
	}

	fn Get(&self, ID:&str) -> Option<Value> {
		self.Map.lock().read(ID, |_, Stored| Stored.clone())
	}

	fn Remove(&self, ID:&str) -> bool {
		self.Map.lock().remove(&ID.to_string()).is_some()
	}

	fn Clear(&self) -> usize {
		let mut Guard = self.Map.lock();

		let mut Keys:Vec<String> = Vec::new();

		let _ = Guard.scan::<String, ()>(.., |Key, _| {
			Keys.push(Key.clone());

			ControlFlow::Continue(())
		});

		let mut Removed = 0usize;

		for Key in Keys {
			if Guard.remove(&Key).is_some() {
				Removed += 1;
			}
		}

		Removed
	}

	fn Keys(&self) -> Vec<String> {
		self.Entries().into_iter().map(|(Key, _)| Key).collect()
	}

	fn Entries(&self) -> Vec<(String, Value)> {
		let Guard = self.Map.lock();

		let mut Entries = Vec::new();

		let _ = Guard.scan::<String, ()>(.., |Key, Stored| {
			Entries.push((Key.clone(), Stored.clone()));

			ControlFlow::Continue(())
		});

		Entries
	}
}

fn AssertParity(State:&Handle, Reference:&Reference) {

	let All = State.GetAll();

	let AllEntries = Entries(&All);

	assert_eq!(AllEntries, Reference.Entries(), "entries differ");

	assert_eq!(State.Len(), AllEntries.len());

	assert_eq!(State.Len(), Reference.Keys().len());

	for (Key, Stored) in &AllEntries {
		assert_eq!(
			State.Get(Key),

			Some(Stored.clone()),

			"value differs for {Key}"
		);

		assert!(State.Contains(Key));
	}

	assert_eq!(State.IsEmpty(), Reference.Keys().is_empty());
}

use std::{ops::ControlFlow, sync::Arc};

use ::Reactor::{Actor::spawn, Latest};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use tokio::sync::oneshot;

use super::{
	super::{
		Command::Command,
		ExtensionMetadataReactor::ExtensionMetadataReactor,
		Handle,
		Handle::CommandCapacity,
	},
	Support::{Entries, Field, Fields, Keys},
};
