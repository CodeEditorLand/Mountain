//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Test::CloneSharing: CloneSharing

#[test]
fn Fn() {

	// Clones are valid outside a runtime and share the same snapshot cell.
	let State = Handle::new();

	let Clone = State.clone();

	let Extracted = State.clone();

	assert!(Arc::ptr_eq(&State.Snapshot(), &Clone.Snapshot()));

	assert!(Arc::ptr_eq(&State.Snapshot(), &Extracted.Snapshot()));

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// A write through the original is visible through both clones, and
		// all three keep sharing one snapshot cell.
		State
			.Merge("acme.one", &Fields(json!({"pinned": true})))
			.await
			.expect("merge one");

		assert_eq!(Clone.Get("acme.one"), Some(json!({"pinned": true})));

		assert_eq!(Extracted.Get("acme.one"), Some(json!({"pinned": true})));

		assert!(Arc::ptr_eq(&State.Snapshot(), &Clone.Snapshot()));

		// A write through the clone is visible through the original.
		Clone
			.Merge("acme.two", &Fields(json!({"preRelease": true})))
			.await
			.expect("merge two");

		assert_eq!(State.Len(), 2);

		assert_eq!(State.Get("acme.two"), Some(json!({"preRelease": true})));

		// A write through the extracted handle is visible through both.
		Extracted
			.Merge("acme.three", &Fields(json!({"enabled": false})))
			.await
			.expect("merge three");

		assert_eq!(State.Len(), 3);

		assert!(Clone.Contains("acme.three"));

		// Removing through the clone is visible through the original.
		assert_eq!(Clone.Remove("acme.one").await, Some(true));

		assert!(!State.Contains("acme.one"));

		assert_eq!(State.Len(), 2);

		// A fresh snapshot is shared by every clone.
		let Shared = State.Snapshot();

		assert!(Arc::ptr_eq(&Shared, &Clone.Snapshot()));

		assert!(Arc::ptr_eq(&Shared, &Extracted.Snapshot()));

		// Dropping the original does not stop the shared actor: the remaining
		// clones keep writing and reading the same map.
		drop(State);

		Clone
			.Merge("acme.four", &Fields(json!({"pinned": false})))
			.await
			.expect("merge four");

		assert_eq!(Clone.Len(), 3);

		assert_eq!(Extracted.Get("acme.four"), Some(json!({"pinned": false})));
	});
}

use std::sync::Arc;

use serde_json::json;

use super::{super::Handle::Handle, Support::Fields};
