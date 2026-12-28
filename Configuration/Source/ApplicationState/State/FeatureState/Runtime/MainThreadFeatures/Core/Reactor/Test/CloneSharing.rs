//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test::CloneSharing: CloneSharing

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Registry::default();

		let Clone = State.clone();

		State.Insert("key", json!({ "n":1 })).await;

		assert_eq!(Clone.Get("key"), Some(json!({ "n":1 })));

		assert!(
			std::sync::Arc::ptr_eq(&State.Snapshot(), &Clone.Snapshot()),

			"clones must share the same latest snapshot"
		);

		Clone
			.UpdateEntry("key", |Object| {
				Object.insert("n".to_string(), json!(2));
			})
			.await;

		assert_eq!(State.Get("key"), Some(json!({ "n":2 })));

		Clone.Append("list", json!("a")).await;

		State.Append("list", json!("b")).await;

		assert_eq!(State.Get("list"), Some(json!(["a", "b"])));

		assert_eq!(Clone.Remove("list").await, Some(json!(["a", "b"])));

		assert_eq!(State.Get("list"), None);

		assert_eq!(State.Len(), 1);

		assert_eq!(Clone.Len(), 1);

		// Counter clones share the same actor and snapshot: `Next` on one is
		// observed by `Peek` and `Next` on the other.
		let Counter = CounterHandle::new(1);

		let CounterClone = Counter.clone();

		assert_eq!(Counter.Next().await, 1);

		assert_eq!(CounterClone.Peek(), 2);

		assert_eq!(CounterClone.Next().await, 2);

		assert_eq!(Counter.Peek(), 3);

		assert_eq!(Counter.Next().await, 3);

		assert_eq!(CounterClone.Peek(), 4);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::{
	Handle::Handle as Registry,
	IDCounterHandle::Handle as CounterHandle,
};

use serde_json::json;
