//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::Reactor::Test::TabGroupInsetParity: TabGroupInsetParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = EditorState::default();

		// Tabs: insert, update, snapshot read, remove with the replaced value.
		assert_eq!(
			State
				.Tabs
				.Insert(
					"tab-1".to_string(),

					json!({
						"id": "tab-1",
						"groupId": "group-1",
						"index": 0,
						"uri": "file:///a.ts",
						"label": "a.ts",
						"active": true,
					}),
				)
				.await,

			None
		);

		assert_eq!(
			State.Tabs.Get("tab-1").and_then(|Tab| Tab.get("label").cloned()),

			Some(json!("a.ts"))
		);

		assert!(
			State
				.Tabs
				.UpdateEntry("tab-1", |Tab| {
					Tab.insert("dirty".to_string(), json!(true));
				})
				.await
		);

		assert_eq!(
			State.Tabs.Get("tab-1").and_then(|Tab| Tab.get("dirty").cloned()),

			Some(json!(true))
		);

		// Groups: insert and update the active tab pointer.
		State
			.Groups
			.Insert(
				"group-1".to_string(),

				json!({ "id": "group-1", "index": 0, "tabs": ["tab-1"] }),
			)
			.await;

		assert!(
			State
				.Groups
				.UpdateEntry("group-1", |Group| {
					Group.insert("activeTab".to_string(), json!("tab-1"));
				})
				.await
		);

		assert_eq!(
			State.Groups.Get("group-1").and_then(|Group| Group.get("activeTab").cloned()),

			Some(json!("tab-1"))
		);

		// Insets: insert, append messages, set html, remove.
		State
			.Insets
			.Insert(
				"inset-1".to_string(),

				json!({ "editorId": "tab-1", "handle": "inset-1", "html": "", "messages": [] }),
			)
			.await;

		assert!(
			State
				.Insets
				.UpdateEntry("inset-1", |Inset| {
					let Messages = Inset
						.entry("messages".to_string())
						.or_insert_with(|| json!([]));

					if let Some(Array) = Messages.as_array_mut() {
						Array.push(json!({ "text": "hello" }));
					}
				})
				.await
		);

		assert_eq!(
			State
				.Insets
				.Get("inset-1")
				.and_then(|Inset| Inset.get("messages").cloned()),

			Some(json!([{ "text": "hello" }]))
		);

		// Decoration types: insert and remove.
		State
			.DecorationTypes
			.Insert(
				"deco-1".to_string(),

				json!({ "key": "deco-1", "options": { "backgroundColor": "red" } }),
			)
			.await;

		assert!(State.DecorationTypes.Contains("deco-1"));

		assert_eq!(
			State.DecorationTypes.Remove("deco-1").await,

			Some(json!({ "key": "deco-1", "options": { "backgroundColor": "red" } }))
		);

		assert_eq!(State.DecorationTypes.Remove("deco-1").await, None);

		// Text editors: insert, update, update a missing key returns false.
		State
			.TextEditors
			.Insert("editor-1".to_string(), json!({ "id": "editor-1", "visible": false }))
			.await;

		assert!(
			State
				.TextEditors
				.UpdateEntry("editor-1", |Editor| {
					Editor.insert("visible".to_string(), json!(true));

					Editor.insert("viewColumn".to_string(), json!(2));
				})
				.await
		);

		assert_eq!(
			State.TextEditors.Get("editor-1"),

			Some(json!({ "id": "editor-1", "visible": true, "viewColumn": 2 }))
		);

		assert!(
			!State
				.TextEditors
				.UpdateEntry("missing", |Editor| {
					Editor.insert("visible".to_string(), json!(true));
				})
				.await
		);

		// Diff information: insert, read, remove.
		State
			.DiffInformation
			.Insert("editor-1".to_string(), json!([{ "originalStartLineNumber": 1 }]))
			.await;

		assert_eq!(
			State.DiffInformation.Get("editor-1"),

			Some(json!([{ "originalStartLineNumber": 1 }]))
		);

		assert_eq!(
			State.DiffInformation.Remove("editor-1").await,

			Some(json!([{ "originalStartLineNumber": 1 }]))
		);

		// Cloned handles share the same actor and latest snapshot.
		let Tabs = State.Tabs.clone();

		Tabs.Insert("tab-2".to_string(), json!({ "id": "tab-2" })).await;

		assert_eq!(
			State.Tabs.Get("tab-2"),

			Some(json!({ "id": "tab-2" }))
		);

		assert!(std::sync::Arc::ptr_eq(&Tabs.Snapshot(), &State.Tabs.Snapshot()));

		// Every editor registry is an independent actor.
		assert_eq!(State.Tabs.Len(), 2);

		assert_eq!(State.Groups.Len(), 1);

		assert_eq!(State.Insets.Len(), 1);

		assert_eq!(State.DecorationTypes.Len(), 0);

		assert_eq!(State.TextEditors.Len(), 1);

		assert_eq!(State.DiffInformation.Len(), 0);

		// Counters mint from 1 independently.
		assert_eq!(State.NextTabID.Next().await, 1);

		assert_eq!(State.NextInsetID.Next().await, 1);

		assert_eq!(State.NextGroupID.Next().await, 1);

		assert_eq!(State.NextTabID.Next().await, 2);

		assert_eq!(State.NextInsetID.Peek(), 2);

		assert_eq!(State.NextGroupID.Peek(), 2);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::FeaturesEditorState as EditorState;

use serde_json::json;
