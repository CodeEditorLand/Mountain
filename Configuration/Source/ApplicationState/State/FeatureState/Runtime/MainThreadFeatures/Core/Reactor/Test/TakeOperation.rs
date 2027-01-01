//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test::TakeOperation: TakeOperation

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Reactor = Registry::default();

		let Legacy = LegacyRegistry::default();

		Reactor.Insert("alpha", json!({ "n":1 })).await;

		Legacy.Insert("alpha", json!({ "n":1 }));

		Reactor.Insert("beta", json!([2, 3])).await;

		Legacy.Insert("beta", json!([2, 3]));

		// Taking a present key returns its value and removes it in both modes.
		assert_eq!(Reactor.Take("alpha").await, Legacy.Take("alpha"));

		assert_eq!(Reactor.Take("alpha").await, None);

		assert_eq!(Legacy.Take("alpha"), None);

		assert!(!Reactor.Contains("alpha"));

		assert!(!Legacy.Contains("alpha"));

		assert_eq!(Reactor.Keys(), Legacy.Keys());

		assert_eq!(Reactor.Values(), Legacy.Values());

		// The value is detached: mutating the returned JSON cannot change the
		// stored entry.
		let mut Taken = Reactor.Take("beta").await.expect("taken beta");

		assert_eq!(Taken, json!([2, 3]));

		Taken.as_array_mut().expect("taken array").push(json!(4));

		assert_eq!(Taken, json!([2, 3, 4]));

		assert_eq!(Reactor.Get("beta"), None);

		assert_eq!(Legacy.Take("beta"), Some(json!([2, 3])));

		assert_eq!(Reactor.Len(), Legacy.Len());

		assert_eq!(Reactor.IsEmpty(), Legacy.IsEmpty());

		// Detached bridge: enqueues the same typed command without waiting.
		Reactor.Insert("detached", json!({ "gone":true })).await;

		Reactor.TakeDetached("detached");

		let mut TakenDetached = false;

		for _ in 0..1000 {
			if Reactor.Get("detached").is_none() {
				TakenDetached = true;

				break;
			}

			tokio::time::sleep(std::time::Duration::from_millis(1)).await;
		}

		assert!(TakenDetached, "detached Take must be applied");

		assert!(Reactor.IsEmpty());
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::{
	Legacy as LegacyRegistry,
	CoreRegistryRowType as Registry,
};

use serde_json::json;
