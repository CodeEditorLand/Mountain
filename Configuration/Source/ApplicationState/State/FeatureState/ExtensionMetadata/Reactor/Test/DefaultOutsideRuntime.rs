//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {
	let _Guard = ExtensionMetadata::TestGuard();

	// A local handle can be built and read outside any Tokio runtime: no task
	// is spawned until the first async command.
	let State = Handle::new();

	assert!(State.IsEmpty());

	assert_eq!(State.Len(), 0);

	assert!(!State.Contains("publisher.outside"));

	assert!(State.Get("publisher.outside").is_none());

	assert!(State.GetAll().is_empty());

	assert!(State.Snapshot().is_empty());

	// The process-global handle is also readable synchronously outside a
	// runtime; reading it must not spawn the actor, and every call returns the
	// same shared handle.
	let Global = Store();

	assert!(std::ptr::eq(Global, Store()));

	assert_eq!(Global.Get("publisher.global-outside"), None);

	// The process-global metadata actor is started on this runtime by the
	// global free-function calls below. Keep the runtime alive for the rest of
	// the test process so later tests sharing the global handle still reach a
	// live actor.
	let Runtime = Box::leak(Box::new(
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(1)
			.enable_all()
			.build()
			.expect("tokio runtime"),
	));

	Runtime.block_on(async {
		// The first async write lazily starts the local actor.
		let Merged = State
			.Merge("publisher.outside", &Fields(json!({"pinned": true})))
			.await
			.expect("merge");

		assert_eq!(Merged, json!({"pinned": true}));

		assert_eq!(
			State.Get("publisher.outside"),
			Some(json!({"pinned": true}))
		);

		assert_eq!(State.Len(), 1);

		assert!(State.Contains("publisher.outside"));

		assert_eq!(State.Clear().await, Some(1));

		assert!(State.IsEmpty());

		// The process-global free functions share one handle and one store.
		let _ = ExtensionMetadata::Clear::Fn().await;

		let Merged = ExtensionMetadata::Merge::Fn(
			"publisher.global-outside",
			&Fields(json!({"pinned": true})),
		)
		.await;

		assert_eq!(Merged, json!({"pinned": true}));

		assert_eq!(
			ExtensionMetadata::Get::Fn("publisher.global-outside"),
			Some(json!({"pinned": true}))
		);

		assert!(
			ExtensionMetadata::Remove::Fn("publisher.global-outside").await
		);

		assert!(
			!ExtensionMetadata::Remove::Fn("publisher.global-outside").await
		);

		assert_eq!(
			ExtensionMetadata::Get::Fn("publisher.global-outside"),
			None
		);
	});
}

use serde_json::json;

use super::{super::Handle::Handle, Support::Fields};
use crate::ApplicationState::State::FeatureState::ExtensionMetadata::{
	self,
	Store::Fn as Store,
};
