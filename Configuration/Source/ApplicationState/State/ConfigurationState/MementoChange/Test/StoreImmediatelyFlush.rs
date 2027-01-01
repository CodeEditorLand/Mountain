//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Test::StoreImmediatelyFlush: StoreImmediatelyFlush

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ConfigurationState::default();

		let FlushCount = Arc::new(AtomicUsize::new(0));

		let FlushSubscription = {
			let Counter = Arc::clone(&FlushCount);

			State.RegisterMementoFlushHook(
				move || -> Pin<Box<dyn Future<Output = ()> + Send>> {
					let Counter = Arc::clone(&Counter);

					Box::pin(async move {
						let _ = Counter.fetch_add(1, Ordering::SeqCst);
					})
				},
			)
		};

		let Key = "test.storeImmediately";

		let mut Results:Vec<(Option<Value>, Vec<String>)> = Vec::new();

		for CurrentScope in [Scope::WorkSpace, Scope::Global] {
			if CurrentScope == Scope::Global {
				State
					.StoreImmediatelyGlobalMementoValue(
						Key.to_string(),

						Some(json!(42)),

						Target::Machine,
					)
					.await;
			} else {
				State
					.StoreImmediatelyWorkSpaceMementoValue(
						Key.to_string(),

						Some(json!(42)),

						Target::Machine,
					)
					.await;
			}

			let Stored = if CurrentScope == Scope::Global {
				State.GetGlobalMementoValue(Key)
			} else {
				State.GetWorkSpaceMementoValue(Key)
			};

			Results.push((
				Stored,

				State.GetMementoKeysForTarget(CurrentScope, Target::Machine),
			));

			if CurrentScope == Scope::Global {
				State
					.StoreImmediatelyGlobalMementoValue(
						Key.to_string(),

						None,

						Target::Machine,
					)
					.await;
			} else {
				State
					.StoreImmediatelyWorkSpaceMementoValue(
						Key.to_string(),

						None,

						Target::Machine,
					)
					.await;
			}

			let Removed = if CurrentScope == Scope::Global {
				State.GetGlobalMementoValue(Key)
			} else {
				State.GetWorkSpaceMementoValue(Key)
			};

			Results.push((
				Removed,

				State.GetMementoKeysForTarget(CurrentScope, Target::Machine),
			));
		}

		assert_eq!(
			Results,

			vec![
				(Some(json!(42)), vec![Key.to_string()]),

				(None, Vec::new()),

				(Some(json!(42)), vec![Key.to_string()]),

				(None, Vec::new()),
			]
		);

		// Each StoreImmediately awaited exactly one flush hook call.
		assert_eq!(FlushCount.load(Ordering::SeqCst), 4);

		// Explicit unsubscribe removes the hook.
		FlushSubscription.Unsubscribe();

		State
			.StoreImmediatelyMementoValue(
				Scope::Global,

				Key.to_string(),

				Some(json!(7)),

				Target::User,
			)
			.await;

		assert_eq!(FlushCount.load(Ordering::SeqCst), 4);

		assert_eq!(State.GetGlobalMementoValue(Key), Some(json!(7)));

		assert_eq!(
			State.GetGlobalMementoKeysForTarget(Target::User),

			vec![Key.to_string()]
		);

		// FlushMemento awaits hooks in registration order.
		let Order:Arc<Mutex<Vec<&'static str>>> =
			Arc::new(Mutex::new(Vec::new()));

		let First = {
			let Order = Arc::clone(&Order);

			State.RegisterMementoFlushHook(
				move || -> Pin<Box<dyn Future<Output = ()> + Send>> {
					let Order = Arc::clone(&Order);

					Box::pin(async move {
						Order.lock().expect("order lock").push("first");
					})
				},
			)
		};

		let Second = {
			let Order = Arc::clone(&Order);

			State.RegisterMementoFlushHook(
				move || -> Pin<Box<dyn Future<Output = ()> + Send>> {
					let Order = Arc::clone(&Order);

					Box::pin(async move {
						Order.lock().expect("order lock").push("second");
					})
				},
			)
		};

		State.FlushMemento().await;

		assert_eq!(*Order.lock().expect("order lock"), vec!["first", "second"]);

		First.Unsubscribe();

		Second.Unsubscribe();
	});
}

use std::{
	future::Future,
	pin::Pin,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
};

use serde_json::{Value, json};

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{Scope::MementoChangeScopeEnum as Scope, Target::Enum as Target},
	StateConfigurationState as ConfigurationState,
};
