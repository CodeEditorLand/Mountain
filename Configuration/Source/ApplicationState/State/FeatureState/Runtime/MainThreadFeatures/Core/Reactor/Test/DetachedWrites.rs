//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test::DetachedWrites: DetachedWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// Built inside the runtime, so the actor is already running and the
		// detached bridge enqueues directly into its mailbox in call order.
		let State = Registry::default();

		State.InsertDetached("key", json!(1));

		State.InsertDetached("key", json!(2));

		State.AppendDetached("list", json!("a"));

		State.AppendDetached("list", json!("b"));

		let mut Settled = false;

		for _ in 0..1000 {
			if State.Get("key") == Some(json!(2))

				&& State.Get("list") == Some(json!(["a", "b"]))

			{
				Settled = true;

				break;
			}

			tokio::time::sleep(std::time::Duration::from_millis(1)).await;
		}

		assert!(
			Settled,

			"detached writes must be applied in call order: keys={:?} key={:?} list={:?}",

			State.Keys(),

			State.Get("key"),

			State.Get("list")
		);

		State.InsertDetached("object", json!({}));

		State.UpdateEntryDetached("object", move |Object| {
			Object.insert("flag".to_string(), json!(true));
		});

		let mut Updated = false;

		for _ in 0..1000 {
			if State.Get("object") == Some(json!({ "flag":true })) {
				Updated = true;

				break;
			}

			tokio::time::sleep(std::time::Duration::from_millis(1)).await;
		}

		assert!(Updated, "detached UpdateEntry must be applied");

		State.RemoveDetached("key");

		let mut Removed = false;

		for _ in 0..1000 {
			if State.Get("key").is_none() {
				Removed = true;

				break;
			}

			tokio::time::sleep(std::time::Duration::from_millis(1)).await;
		}

		assert!(Removed, "detached Remove must be applied");
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;

use serde_json::json;
