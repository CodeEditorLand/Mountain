//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Test::SubscriptionStopsEvents: SubscriptionStopsEvents

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ConfigurationState::default();

		let Count = Arc::new(AtomicUsize::new(0));

		let Subscription = {
			let Counter = Arc::clone(&Count);

			State.OnDidChangeMementoValue(Scope::Global, None, move |_| {
				let _ = Counter.fetch_add(1, Ordering::SeqCst);
			})
		};

		State
			.SetMementoValue(
				Scope::Global,

				"a".to_string(),

				json!(1),

				Some(Target::Machine),

				false,
			)
			.await;

		assert_eq!(Count.load(Ordering::SeqCst), 1);

		Subscription.Unsubscribe();

		State
			.SetMementoValue(
				Scope::Global,

				"b".to_string(),

				json!(2),

				Some(Target::Machine),

				false,
			)
			.await;

		assert_eq!(Count.load(Ordering::SeqCst), 1);

		// Unsubscribe is idempotent.
		Subscription.Unsubscribe();

		assert_eq!(Count.load(Ordering::SeqCst), 1);

		// Dropping the guard unsubscribes a key-filtered listener.
		let ScopedCount = Arc::new(AtomicUsize::new(0));

		{
			let Counter = Arc::clone(&ScopedCount);

			let _Guard = State.OnDidChangeMementoValue(
				Scope::Global,

				Some("c"),

				move |_| {
					let _ = Counter.fetch_add(1, Ordering::SeqCst);
				},
			);

			State
				.SetMementoValue(
					Scope::Global,

					"c".to_string(),

					json!(3),

					Some(Target::Machine),

					false,
				)
				.await;

			assert_eq!(ScopedCount.load(Ordering::SeqCst), 1);
		}

		State
			.SetMementoValue(
				Scope::Global,

				"c".to_string(),

				json!(4),

				Some(Target::Machine),

				false,
			)
			.await;

		assert_eq!(ScopedCount.load(Ordering::SeqCst), 1);
	});
}

use std::sync::{
	Arc,
	atomic::{AtomicUsize, Ordering},
};

use serde_json::json;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{Scope::MementoChangeScopeEnum as Scope, Target::Enum as Target},
	StateConfigurationState as ConfigurationState,
};
