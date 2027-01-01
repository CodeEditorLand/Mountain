//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test::ConcurrentUpdatesSurvive: ConcurrentUpdatesSurvive

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	// Built outside the runtime, so the 32 writers below also race the lazy
	// actor start as well as each other's writes.
	let State = Registry::default();

	Runtime.block_on(async {
		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State.Insert(format!("key{Index}"), json!(Index)).await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.Len(), 32, "every concurrent insert must survive");

		for Index in 0..32 {
			assert_eq!(State.Get(&format!("key{Index}")), Some(json!(Index)));
		}

		// Concurrent increments through cloned handles must all land; the
		// actor serializes each read-modify-write.
		State.Insert("shared", json!(0)).await;

		let mut Increments = Vec::new();

		for _ in 0..64 {
			let State = State.clone();

			Increments.push(tokio::spawn(async move {
				State.Increment("shared").await
			}));
		}

		let mut Returned = Vec::new();

		for Task in Increments {
			Returned.push(Task.await.expect("increment task"));
		}

		Returned.sort_unstable();

		assert_eq!(Returned, (1..=64).collect::<Vec<u64>>());

		assert_eq!(State.Get("shared"), Some(json!(64)));

		// Concurrent closure-based updates to one object must all be applied.
		State.Insert("counter", json!({ "n":0 })).await;

		let mut Updates = Vec::new();

		for _ in 0..32 {
			let State = State.clone();

			Updates.push(tokio::spawn(async move {
				State
					.UpdateEntry("counter", |Object| {
						let Current = Object
							.get("n")
							.and_then(serde_json::Value::as_u64)
							.unwrap_or(0);

						Object.insert("n".to_string(), json!(Current + 1));
					})
					.await
			}));
		}

		for Task in Updates {
			assert!(Task.await.expect("update task"));
		}

		assert_eq!(State.Get("counter"), Some(json!({ "n":32 })));

		// Concurrent appends to one shared array must all survive.
		let mut Appends = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Appends.push(tokio::spawn(async move {
				State.Append("log", json!(Index)).await;
			}));
		}

		for Task in Appends {
			Task.await.expect("append task");
		}

		assert_eq!(
			State.Get("log").expect("log array").as_array().map(Vec::len),

			Some(32)
		);

		// 32 distinct keys plus "shared", "counter" and "log".
		assert_eq!(State.Len(), 35);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;

use serde_json::json;
