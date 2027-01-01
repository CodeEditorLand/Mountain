//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Test::ConcurrentWriteEvents: ConcurrentWriteEvents

#[test]
fn Fn() {

	tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime")
		.block_on(async {
			let State = ConfigurationState::default();

			let Events:Arc<Mutex<Vec<Event>>> =
				Arc::new(Mutex::new(Vec::new()));

			let _Subscription = {
				let Sink = Arc::clone(&Events);

				State.OnDidChangeMementoValue(
					Scope::Global,

					None,

					move |Event| {
						Sink.lock().expect("events lock").push(Event.clone());
					},
				)
			};

			// Two writers race on the same key. The old value recorded in each
			// event must be the value that writer actually replaced: one write
			// replaces nothing, and the other replaces the first write's value.
			let First = State.clone();

			let Second = State.clone();

			let (Left, Right) = tokio::join!(
				tokio::spawn(async move {
					First
						.SetMementoValue(
							Scope::Global,

							"race".to_string(),

							json!({"writer": 1}),

							Some(Target::Machine),

							false,
						)
						.await;
				}),

				tokio::spawn(async move {
					Second
						.SetMementoValue(
							Scope::Global,

							"race".to_string(),

							json!({"writer": 2}),

							Some(Target::Machine),

							false,
						)
						.await;
				}),
			);

			Left.expect("first writer task");

			Right.expect("second writer task");

			let Recorded = Events.lock().expect("events lock");

			let Race:Vec<&Event> = Recorded
				.iter()
				.filter(|Event| Event.Body.Key.as_deref() == Some("race"))
				.collect();

			assert_eq!(Race.len(), 2, "both writes must publish one event");

			let Created = Race
				.iter()
				.find(|Event| Event.Body.OldValue.is_none())
				.expect("exactly one write must replace nothing");

			let Replaced =
				Race.iter().find(|Event| Event.Body.OldValue.is_some()).expect(
					"exactly one write must replace the first write's value",
				);

			assert_eq!(
				Replaced.Body.OldValue, Created.Body.NewValue,

				"the replacing write's old value must equal the value the first \
			 write stored"
			);

			assert_ne!(Created.Body.NewValue, Replaced.Body.NewValue);

			assert_eq!(Created.Body.Kind, Kind::Set);

			assert_eq!(Replaced.Body.Kind, Kind::Set);

			assert_eq!(Created.Body.Target, Some(Target::Machine));

			assert_eq!(Replaced.Body.Target, Some(Target::Machine));

			// The value left in storage is the one the replacing event
			// announced.
			assert_eq!(
				State.GetGlobalMementoValue("race"),

				Replaced.Body.NewValue.clone()
			);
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
