//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Test::ScopedChangeEvents: ScopedChangeEvents

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ConfigurationState::default();

		// Scope filter: a workspace subscriber receives only workspace events.
		let WorkspaceEvents:Arc<Mutex<Vec<Event>>> =
			Arc::new(Mutex::new(Vec::new()));

		let WorkspaceSubscription = {
			let Sink = Arc::clone(&WorkspaceEvents);

			State.OnDidChangeMementoValue(
				Scope::WorkSpace,

				None,

				move |Event| {
					Sink.lock().expect("events lock").push(Event.clone());
				},
			)
		};

		State
			.SetMementoValue(
				Scope::Global,

				"testChange".to_string(),

				json!("foobar"),

				Some(Target::Machine),

				false,
			)
			.await;

		assert!(WorkspaceEvents.lock().expect("events lock").is_empty());

		State
			.SetMementoValue(
				Scope::WorkSpace,

				"testChange".to_string(),

				json!("foobar"),

				Some(Target::Machine),

				false,
			)
			.await;

		State
			.SetMementoValue(
				Scope::WorkSpace,

				"testChange2".to_string(),

				json!("foobar"),

				Some(Target::Machine),

				false,
			)
			.await;

		assert_eq!(WorkspaceEvents.lock().expect("events lock").len(), 2);

		WorkspaceSubscription.Unsubscribe();

		State
			.SetMementoValue(
				Scope::WorkSpace,

				"after.unsubscribe".to_string(),

				json!(true),

				Some(Target::Machine),

				false,
			)
			.await;

		assert_eq!(WorkspaceEvents.lock().expect("events lock").len(), 2);

		// Specific key filter: workspace `testChange` only.
		let KeyEvents:Arc<Mutex<Vec<Event>>> = Arc::new(Mutex::new(Vec::new()));

		let KeySubscription = {
			let Sink = Arc::clone(&KeyEvents);

			State.OnDidChangeMementoValue(
				Scope::WorkSpace,

				Some("testChange"),

				move |Event| {
					Sink.lock().expect("events lock").push(Event.clone());
				},
			)
		};

		State
			.SetMementoValue(
				Scope::WorkSpace,

				"testChange".to_string(),

				json!("changed"),

				Some(Target::Machine),

				false,
			)
			.await;

		State
			.SetMementoValue(
				Scope::Global,

				"testChange".to_string(),

				json!("other-scope"),

				Some(Target::User),

				false,
			)
			.await;

		State
			.SetMementoValue(
				Scope::WorkSpace,

				"testChange2".to_string(),

				json!("other-key"),

				Some(Target::Machine),

				false,
			)
			.await;

		{
			let Events = KeyEvents.lock().expect("events lock");

			assert_eq!(Events.len(), 1);

			let Event = Events.first().expect("matching event");

			assert_eq!(Event.Body.Scope, Scope::WorkSpace);

			assert_eq!(Event.Body.Key.as_deref(), Some("testChange"));

			assert_eq!(Event.Body.Target, Some(Target::Machine));

			assert_eq!(Event.Body.External, false);

			assert_eq!(Event.Body.OldValue, Some(json!("foobar")));

			assert_eq!(Event.Body.NewValue, Some(json!("changed")));

			assert_eq!(Event.Body.Kind, Kind::Set);
		}

		KeySubscription.Unsubscribe();

		// External flag: explicit external source vs default source.
		let SourceEvents:Arc<Mutex<Vec<Event>>> =
			Arc::new(Mutex::new(Vec::new()));

		let SourceSubscription = {
			let Sink = Arc::clone(&SourceEvents);

			State.OnDidChangeMementoValue(
				Scope::WorkSpace,

				None,

				move |Event| {
					Sink.lock().expect("events lock").push(Event.clone());
				},
			)
		};

		// Explicit external source (storeAll(..., true) equivalent).
		State
			.SetMementoValue(
				Scope::WorkSpace,

				"testExternalChange".to_string(),

				json!("foobar"),

				Some(Target::Machine),

				true,
			)
			.await;

		{
			assert_eq!(
				SourceEvents
					.lock()
					.expect("events lock")
					.iter()
					.find(|Event| {
						Event.Body.Key.as_deref() == Some("testExternalChange")
					})
					.expect("external event")
					.Body
					.External,

				true
			);
		}

		// Default source (storeAll(..., false) equivalent).
		State
			.SetMementoValue(
				Scope::WorkSpace,

				"testChange3".to_string(),

				json!("barfoo"),

				Some(Target::Machine),

				false,
			)
			.await;

		{
			assert_eq!(
				SourceEvents
					.lock()
					.expect("events lock")
					.iter()
					.find(|Event| Event.Body.Key.as_deref() == Some("testChange3"))
					.expect("internal event")
					.Body
					.External,

				false
			);
		}

		// External whole-map replacement flags every emitted per-key event.
		SourceEvents.lock().expect("events lock").clear();

		State
			.ReplaceMementoValues(
				Scope::WorkSpace,

				BBTreeMap::from([("synced".to_string(), json!(1))]),

				true,
			)
			.await;

		{
			let Events = SourceEvents.lock().expect("events lock");

			assert!(Events.len() >= 2, "removals plus the synced key");

			assert!(Events.iter().all(|Event| Event.Body.External));

			let Added = Events
				.iter()
				.find(|Event| Event.Body.Key.as_deref() == Some("synced"))
				.expect("synced event");

			assert_eq!(Added.Body.Kind, Kind::Set);

			assert_eq!(Added.Body.NewValue, Some(json!(1)));
		}

		SourceSubscription.Unsubscribe();

		// Clear, missing clear, and clear-all semantics (global scope).
		let ClearEvents:Arc<Mutex<Vec<Event>>> =
			Arc::new(Mutex::new(Vec::new()));

		let ClearSubscription = {
			let Sink = Arc::clone(&ClearEvents);

			State.OnDidChangeMementoValue(Scope::Global, None, move |Event| {
				Sink.lock().expect("events lock").push(Event.clone());
			})
		};

		State
			.SetMementoValue(
				Scope::Global,

				"removable".to_string(),

				json!(1),

				Some(Target::Machine),

				false,
			)
			.await;

		ClearEvents.lock().expect("events lock").clear();

		State.ClearMementoValue(Scope::Global, "removable", false).await;

		{
			let Events = ClearEvents.lock().expect("events lock");

			assert_eq!(Events.len(), 1);

			let Event = Events.first().expect("clear event");

			assert_eq!(Event.Body.Kind, Kind::Clear);

			assert_eq!(Event.Body.Key.as_deref(), Some("removable"));

			assert_eq!(Event.Body.Target, None);

			assert_eq!(Event.Body.External, false);

			assert_eq!(Event.Body.OldValue, Some(json!(1)));

			assert_eq!(Event.Body.NewValue, None);
		}

		// Clearing a missing key emits nothing.
		State.ClearMementoValue(Scope::Global, "missing", false).await;

		assert_eq!(ClearEvents.lock().expect("events lock").len(), 1);

		// Clear-all emits one event with `Key: None` when entries exist.
		State
			.SetMementoValue(
				Scope::Global,

				"one".to_string(),

				json!(1),

				Some(Target::Machine),

				false,
			)
			.await;

		State
			.SetMementoValue(
				Scope::Global,

				"two".to_string(),

				json!(2),

				Some(Target::User),

				false,
			)
			.await;

		ClearEvents.lock().expect("events lock").clear();

		State.ClearAllMementoValues(Scope::Global, false).await;

		{
			let Events = ClearEvents.lock().expect("events lock");

			assert_eq!(Events.len(), 1);

			let Event = Events.first().expect("clear-all event");

			assert_eq!(Event.Body.Kind, Kind::ClearAll);

			assert_eq!(Event.Body.Key, None);

			assert_eq!(Event.Body.Target, None);

			assert_eq!(Event.Body.OldValue, None);

			assert_eq!(Event.Body.NewValue, None);
		}

		// Clear-all on an empty scope emits nothing.
		State.ClearAllMementoValues(Scope::Global, false).await;

		assert_eq!(ClearEvents.lock().expect("events lock").len(), 1);

		// Same-value write emits no value event.
		State
			.SetMementoValue(
				Scope::Global,

				"same".to_string(),

				json!({"a": 1}),

				Some(Target::Machine),

				false,
			)
			.await;

		ClearEvents.lock().expect("events lock").clear();

		State
			.SetMementoValue(
				Scope::Global,

				"same".to_string(),

				json!({"a": 1}),

				Some(Target::Machine),

				false,
			)
			.await;

		assert!(ClearEvents.lock().expect("events lock").is_empty());

		ClearSubscription.Unsubscribe();
	});
}

use std::sync::{Arc, Mutex};

use serde_json::json;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Event::MementoChangeEventRow as Event,
		Kind::MementoChangeKindEnum as Kind,
		Scope::MementoChangeScopeEnum as Scope,
		Target::Enum as Target,
	},
	StateConfigurationState as ConfigurationState,
};

use bbtree::unsync::BBTreeMap;
