//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test::DefaultModeCrudParity: DefaultModeCrudParity

#[test]
fn Fn() {

	let State = Registry::default();

	assert!(State.IsEmpty());

	assert_eq!(State.Len(), 0);

	assert_eq!(State.Get("missing"), None);

	assert!(!State.Contains("missing"));

	assert!(State.Keys().is_empty());

	assert!(State.Values().is_empty());

	assert_eq!(State.Insert("b", json!({ "n":1 })), None);

	assert_eq!(State.Insert("a", json!({ "n":2 })), None);

	assert_eq!(State.Insert("b", json!({ "n":3 })), Some(json!({ "n":1 })));

	assert_eq!(State.Keys(), vec!["a".to_string(), "b".to_string()]);

	assert_eq!(State.Values(), vec![json!({ "n":2 }), json!({ "n":3 })]);

	assert!(State.Update("a", |Value_| {
		Value_["n"] = json!(5);
	}));

	assert!(!State.Update("missing", |_| {}));

	assert!(State.UpdateEntry("a", |Object| {
		Object.insert("flag".to_string(), json!(true));
	}));

	assert!(!State.UpdateEntry("missing", |_| {}));

	State.Insert("scalar", json!(7));

	assert!(State.UpdateEntry("scalar", |Object| {
		Object.insert("x".to_string(), json!(1));
	}));

	assert_eq!(State.Get("scalar"), Some(json!({ "x":1 })));

	assert_eq!(
		State.Merge("a", json!({ "extra":4 })),

		Some(json!({ "n":5, "flag":true, "extra":4 }))
	);

	assert_eq!(State.Merge("fresh", json!({ "k":1 })), Some(json!({ "k":1 })));

	State.Append("list", json!(1));

	State.Append("list", json!(2));

	State.Append("scalar2", json!("x"));

	assert_eq!(State.Get("list"), Some(json!([1, 2])));

	assert_eq!(State.Get("scalar2"), Some(json!(["x"])));

	State.AppendField("object", "items", json!("a"));

	State.AppendField("object", "items", json!("b"));

	assert_eq!(State.Get("object"), Some(json!({ "items":["a", "b"] })));

	assert!(State.SetField("object", "name", json!("named")));

	assert!(!State.SetField("missing", "name", json!("none")));

	assert_eq!(State.Increment("count"), 1);

	assert_eq!(State.Increment("count"), 2);

	assert_eq!(State.Get("count"), Some(json!(2)));

	assert_eq!(
		State.Remove("a"),

		Some(json!({ "n":5, "flag":true, "extra":4 }))
	);

	assert_eq!(State.Remove("a"), None);

	State.Insert("take-me", json!({ "taken":true }));

	assert_eq!(State.Take("take-me"), Some(json!({ "taken":true })));

	assert_eq!(State.Take("take-me"), None);

	assert!(!State.Contains("take-me"));

	State.Clear();

	assert!(State.IsEmpty());

	let Counter = IDCounter::new(1);

	assert_eq!(Counter.Peek(), 1);

	assert_eq!(Counter.Next(), 1);

	assert_eq!(Counter.Next(), 2);

	assert_eq!(Counter.Peek(), 3);

	assert_eq!(IDCounter::default().Peek(), 0);

	let Editors = EditorState::default();

	assert!(Editors.Tabs.IsEmpty());

	assert_eq!(Editors.NextTabID.Peek(), 1);

	assert_eq!(Editors.NextTabID.Next(), 1);

	assert_eq!(Editors.NextGroupID.Next(), 1);

	assert_eq!(Editors.NextInsetID.Next(), 1);

	Editors.Tabs.Insert("tab-1", json!({ "id":"tab-1" }));

	assert_eq!(Editors.Tabs.Get("tab-1"), Some(json!({ "id":"tab-1" })));

	assert_eq!(Editors.Tabs.Remove("tab-1"), Some(json!({ "id":"tab-1" })));

	let Testing = TestingState::default();

	assert!(Testing.Runs.IsEmpty());

	assert_eq!(Testing.NextRunID.Peek(), 1);

	assert_eq!(Testing.NextRunID.Next(), 1);

	Testing.Runs.Insert("test-run-1", json!({ "status":"running" }));

	assert_eq!(
		Testing.Runs.Get("test-run-1"),

		Some(json!({ "status":"running" }))
	);
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::{
		IDCounter::CoreIDCounterRow as IDCounter,
		Registry::CoreRegistryRowType as Registry,
	},
	Features::EditorState::FeaturesEditorState as EditorState,
	Testing::TestingState::TestingTestingState as TestingState,
};

use serde_json::json;
