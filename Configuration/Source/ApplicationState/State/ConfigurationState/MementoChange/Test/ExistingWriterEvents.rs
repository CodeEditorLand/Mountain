//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Test::ExistingWriterEvents: ExistingWriterEvents

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ConfigurationState::default();

		let GlobalEvents:Arc<Mutex<Vec<Event>>> =
			Arc::new(Mutex::new(Vec::new()));

		let WorkspaceEvents:Arc<Mutex<Vec<Event>>> =
			Arc::new(Mutex::new(Vec::new()));

		let _GlobalSubscription = {
			let Sink = Arc::clone(&GlobalEvents);

			State.OnDidChangeMementoValue(Scope::Global, None, move |Event| {
				Sink.lock().expect("events lock").push(Event.clone());
			})
		};

		let _WorkspaceSubscription = {
			let Sink = Arc::clone(&WorkspaceEvents);

			State.OnDidChangeMementoValue(
				Scope::WorkSpace,

				None,

				move |Event| {
					Sink.lock().expect("events lock").push(Event.clone());
				},
			)
		};

		// Legacy single-key global writer (sync default, async reactor).
		#[cfg(not(feature = "ReactorMementos"))]
		{
			State.SetGlobalMementoValue("legacy".to_string(), json!(1));
		}

		#[cfg(feature = "ReactorMementos")]
		{
			State.SetGlobalMementoValue("legacy".to_string(), json!(1)).await;
		}

		{
			let Events = GlobalEvents.lock().expect("events lock");

			assert_eq!(Events.len(), 1);

			let Event = Events.first().expect("legacy event");

			assert_eq!(Event.Body.Key.as_deref(), Some("legacy"));

			assert_eq!(Event.Body.Target, None);

			assert_eq!(Event.Body.NewValue, Some(json!(1)));

			assert_eq!(Event.Body.Kind, Kind::Set);
		}

		// Whole-map global writer emits per-key diff events and clears targets.
		GlobalEvents.lock().expect("events lock").clear();

		#[cfg(not(feature = "ReactorMementos"))]
		{
			State.SetGlobalMemento(BBTreeMap::from([
				("legacy".to_string(), json!(2)),

				("added".to_string(), json!(3)),
			]));
		}

		#[cfg(feature = "ReactorMementos")]
		{
			State
				.SetGlobalMemento(BBTreeMap::from([
					("legacy".to_string(), json!(2)),

					("added".to_string(), json!(3)),
				]))
				.await;
		}

		{
			let Events = GlobalEvents.lock().expect("events lock");

			assert_eq!(Events.len(), 2);

			assert!(Events.iter().any(|Event| {
				Event.Body.Key.as_deref() == Some("legacy")

					&& Event.Body.OldValue == Some(json!(1))

					&& Event.Body.NewValue == Some(json!(2))
			}));

			assert!(Events.iter().any(|Event| {
				Event.Body.Key.as_deref() == Some("added")

					&& Event.Body.OldValue.is_none()

					&& Event.Body.NewValue == Some(json!(3))
			}));
		}

		// Whole-map clear emits one clear-all event.
		GlobalEvents.lock().expect("events lock").clear();

		#[cfg(not(feature = "ReactorMementos"))]
		State.ClearGlobalMemento();

		#[cfg(feature = "ReactorMementos")]
		State.ClearGlobalMemento().await;

		{
			let Events = GlobalEvents.lock().expect("events lock");

			assert_eq!(Events.len(), 1);

			let Event = Events.first().expect("clear event");

			assert_eq!(Event.Body.Kind, Kind::ClearAll);

			assert_eq!(Event.Body.Key, None);
		}

		// Workspace writers: single set, single clear, replace, clear-all.
		#[cfg(not(feature = "ReactorMementos"))]
		{
			State.SetWorkSpaceMementoValue("w".to_string(), json!("value"));

			State.SetWorkSpaceMementoValue("w2".to_string(), json!("value2"));

			State.ClearWorkSpaceMementoValue("w2");
		}

		#[cfg(feature = "ReactorMementos")]
		{
			State
				.SetWorkSpaceMementoValue("w".to_string(), json!("value"))
				.await;

			State
				.SetWorkSpaceMementoValue("w2".to_string(), json!("value2"))
				.await;

			State.ClearWorkSpaceMementoValue("w2").await;
		}

		{
			let Events = WorkspaceEvents.lock().expect("events lock");

			assert_eq!(Events.len(), 3);

			assert_eq!(Events[0].Body.Kind, Kind::Set);

			assert_eq!(Events[1].Body.Kind, Kind::Set);

			assert_eq!(Events[2].Body.Kind, Kind::Clear);

			assert_eq!(Events[2].Body.OldValue, Some(json!("value2")));
		}

		WorkspaceEvents.lock().expect("events lock").clear();

		#[cfg(not(feature = "ReactorMementos"))]
		{
			State.SetWorkSpaceMemento(BBTreeMap::from([(
				"w".to_string(),

				json!("replaced"),
			)]));

			State.ClearWorkSpaceMemento();
		}

		#[cfg(feature = "ReactorMementos")]
		{
			State
				.SetWorkSpaceMemento(BBTreeMap::from([(
					"w".to_string(),

					json!("replaced"),
				)]))
				.await;

			State.ClearWorkSpaceMemento().await;
		}

		{
			let Events = WorkspaceEvents.lock().expect("events lock");

			assert_eq!(Events.len(), 2);

			assert_eq!(Events[0].Body.Kind, Kind::Set);

			assert_eq!(Events[0].Body.OldValue, Some(json!("value")));

			assert_eq!(Events[0].Body.NewValue, Some(json!("replaced")));

			assert_eq!(Events[1].Body.Kind, Kind::ClearAll);

			assert_eq!(Events[1].Body.Key, None);
		}
	});
}

use std::sync::{Arc, Mutex};

use serde_json::json;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Event::MementoChangeEventRow as Event,
		Kind::MementoChangeKindEnum as Kind,
		Scope::MementoChangeScopeEnum as Scope,
	},
	StateConfigurationState as ConfigurationState,
};

use bbtree::unsync::BBTreeMap;
