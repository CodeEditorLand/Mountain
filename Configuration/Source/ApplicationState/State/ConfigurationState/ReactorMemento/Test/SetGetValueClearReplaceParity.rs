//! # LibraryMountain::ApplicationState::State::ConfigurationState::ReactorMemento::Test::SetGetValueClearReplaceParity: SetGetValueClearReplaceParity

/// Mirrors the default `BBTreeMap` map semantics with a `BBTreeMap` so every
/// reactor operation can be compared against the default implementation.
struct Reference {

	Map:BBTreeMap<String, Value>,
}

impl Reference {

	fn new() -> Self { Self { Map:BBTreeMap::new() } }

	fn Set(&mut self, Key:&str, Value:Value) {
		self.Map.insert(Key.to_string(), Value);
	}

	fn Clear(&mut self, Key:&str) { self.Map.remove(Key); }

	fn Replace(&mut self, Storage:BBTreeMap<String, Value>) {
		self.Map = Storage.into_iter().collect();
	}

	fn ClearAll(&mut self) { self.Map.clear(); }
}

fn AssertParity(Handle:&Handle, Reference:&Reference) {

	let All = Handle.GetAll();

	let Actual:Vec<(String, Value)> = {
		let mut Entries:Vec<(String, Value)> = All.into_iter().collect();

		Entries.sort_by(|Left, Right| Left.0.cmp(&Right.0));

		Entries
	};

	let Expected:Vec<(String, Value)> = Reference
		.Map
		.iter()
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	assert_eq!(Actual, Expected, "entries differ");

	assert_eq!(Handle.Len(), Expected.len());

	assert_eq!(Handle.IsEmpty(), Expected.is_empty());

	assert_eq!(Handle.Snapshot().is_empty(), Expected.is_empty());

	for (Key, Value) in &Expected {
		assert_eq!(
			Handle.GetValue(Key),

			Some(Value.clone()),

			"value differs for {Key}"
		);
	}

	assert_eq!(Handle.GetValue("absent.key"), None);
}

#[test]
fn Fn() {

	let Handle = Handle::new();

	let mut Reference = Reference::new();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		AssertParity(&Handle, &Reference);

		// Insert new keys of every JSON shape.
		for (Key, Value) in [
			("alpha", json!(1)),
			("beta", json!({"nested": [1, 2, 3]})),
			("null", Value::Null),
			("flag", json!(true)),
			("text", json!("value")),
		] {
			Handle.SetValue(Key.to_string(), Value.clone()).await;

			Reference.Set(Key, Value);

			AssertParity(&Handle, &Reference);
		}

		// Overwriting an existing key keeps its position and replaces the
		// value.
		Handle.SetValue("alpha".to_string(), json!("overwritten")).await;

		Reference.Set("alpha", json!("overwritten"));

		AssertParity(&Handle, &Reference);

		// Clearing a missing key is a no-op; clearing a present key removes it.
		Handle.ClearValue("missing.key").await;

		AssertParity(&Handle, &Reference);

		Handle.ClearValue("beta").await;

		Reference.Clear("beta");

		AssertParity(&Handle, &Reference);

		// Whole-map replacement clears old keys (including `null` and `flag`
		// that are absent from the replacement) and installs every new entry.
		let Replacement = BBTreeMap::from([
			("gamma".to_string(), json!(true)),

			("delta".to_string(), Value::Null),

			("alpha".to_string(), json!({"replaced": true})),

			("beta".to_string(), json!([9, 8, 7])),
		]);

		Handle.ReplaceAll(Replacement.clone()).await;

		Reference.Replace(Replacement);

		AssertParity(&Handle, &Reference);

		// A working copy mutates locally, the published snapshot stays
		// immutable, and `ReplaceSnapshot` commits the working map whole.
		let Published = Handle.Snapshot();

		let Working = Handle.WorkingCopy();

		Working.remove("gamma");

		let _ = Working.insert("epsilon".to_string(), json!(5));

		let _ = Working.insert("alpha".to_string(), json!({"working": true}));

		assert_eq!(
			Published.read("gamma", |_, Value| Value.clone()),

			Some(json!(true)),

			"working copy must not mutate the published snapshot"
		);

		Handle.ReplaceSnapshot(&Working).await;

		Reference.Clear("gamma");

		Reference.Set("epsilon", json!(5));

		Reference.Set("alpha", json!({"working": true}));

		AssertParity(&Handle, &Reference);

		// `GetAllAsync` returns the same detached map.
		let AsyncAll = Handle.GetAllAsync().await.expect("get all");

		assert_eq!(AsyncAll.len(), Reference.Map.len());

		// Replacing with an empty map clears every entry.
		Handle.ReplaceAll(BBTreeMap::new()).await;

		Reference.Replace(BBTreeMap::new());

		AssertParity(&Handle, &Reference);

		// `ClearAll` empties a populated map.
		Handle.SetValue("one".to_string(), json!(1)).await;

		Reference.Set("one", json!(1));

		Handle.SetValue("two".to_string(), json!(2)).await;

		Reference.Set("two", json!(2));

		AssertParity(&Handle, &Reference);

		Handle.ClearAll().await;

		Reference.ClearAll();

		AssertParity(&Handle, &Reference);
	});
}



use serde_json::{Value, json};

use super::super::Handle::Handle;

use bbtree::unsync::BBTreeMap;
