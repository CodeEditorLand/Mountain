//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Registry::default();

		State.Insert("keep", json!({ "value":1 })).await;

		State.Insert("change", json!({ "value":1 })).await;

		let Before = State.Snapshot();

		assert_eq!(Before.len(), 2);

		// A write is visible to synchronous readers immediately after its
		// awaited reply.
		assert_eq!(
			State
				.UpdateEntry("change", |Object| {
					Object.insert("value".to_string(), json!(2));
				})
				.await,

			true
		);

		assert_eq!(
			State.Get("change"),

			Some(json!({ "value":2 })),

			"snapshot reads must reflect the completed write"
		);

		let After = State.Snapshot();

		assert_eq!(
			After.get("change").map(|Entry| (**Entry).clone()),

			Some(json!({ "value":2 }))
		);

		// The old snapshot is immutable: the touched entry keeps its old
		// value in `Before`.
		assert_eq!(
			Before.get("change").map(|Entry| (**Entry).clone()),

			Some(json!({ "value":1 }))
		);

		// Untouched entries are shared between snapshots through `Arc`.
		let BeforeKeep = Before.get("keep").expect("keep in before");

		assert!(
			std::sync::Arc::ptr_eq(
				BeforeKeep,

				After.get("keep").expect("keep in after")
			),

			"untouched entries must be shared across snapshots"
		);

		// The touched entry is a fresh `Arc`, never a mutation of the old one.
		assert!(!std::sync::Arc::ptr_eq(
			Before.get("change").expect("change in before"),

			After.get("change").expect("change in after"),
		));

		// `Read` borrows the latest snapshot directly.
		let Len = State.Read(|Map| Map.len());

		assert_eq!(Len, 2);

		assert_eq!(State.Len(), 2);

		assert_eq!(State.Contains("keep"), true);

		assert_eq!(State.Contains("change"), true);

		// Removing a key publishes a snapshot without it while the previous
		// snapshot still holds it.
		assert_eq!(State.Remove("change").await, Some(json!({ "value":2 })));

		assert_eq!(State.Get("change"), None);

		assert_eq!(State.Len(), 1);

		assert_eq!(After.len(), 2);

		// Clearing publishes an empty snapshot; old snapshots are untouched.
		State.Clear().await;

		assert!(State.IsEmpty());

		assert_eq!(After.len(), 2);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;

use serde_json::json;
