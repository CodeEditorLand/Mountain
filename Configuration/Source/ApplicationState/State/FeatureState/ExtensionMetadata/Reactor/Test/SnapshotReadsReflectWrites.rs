//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Handle::new();

		let Empty = State.Snapshot();

		assert!(Empty.is_empty());

		State
			.Merge("acme.b", &Fields(json!({"pinned": true})))
			.await
			.expect("merge acme.b");

		State
			.Merge("acme.a", &Fields(json!({"preRelease": true})))
			.await
			.expect("merge acme.a");

		let First = State.Snapshot();

		// A write publishes a new immutable snapshot; the old snapshot keeps
		// its old contents.
		assert!(!Arc::ptr_eq(&Empty, &First));

		assert!(Empty.is_empty());

		assert_eq!(State.Len(), 2);

		assert_eq!(
			First.read("acme.a", |_, Stored| Stored.clone()),

			Some(json!({"preRelease": true}))
		);

		assert_eq!(
			First.read("acme.b", |_, Stored| Stored.clone()),

			Some(json!({"pinned": true}))
		);

		assert_eq!(
			Keys(&First),

			vec!["acme.a".to_string(), "acme.b".to_string()]
		);

		// Merging into an existing identifier shallow-merges fields and
		// publishes a new snapshot without changing the key count.
		let Merged = State
			.Merge(
				"acme.a",

				&Fields(json!({"pinned": true, "preRelease": false})),
			)
			.await
			.expect("merge acme.a again");

		assert_eq!(Merged, json!({"preRelease": false, "pinned": true}));

		let Second = State.Snapshot();

		assert!(!Arc::ptr_eq(&First, &Second));

		assert_eq!(
			First.read("acme.a", |_, Stored| Stored.clone()),

			Some(json!({"preRelease": true}))
		);

		assert_eq!(
			Second.read("acme.a", |_, Stored| Stored.clone()),

			Some(json!({"preRelease": false, "pinned": true}))
		);

		assert_eq!(State.Len(), 2);

		// Removal publishes a new snapshot; the previous snapshot is intact.
		assert_eq!(State.Remove("acme.b").await, Some(true));

		let Third = State.Snapshot();

		assert!(!Arc::ptr_eq(&Second, &Third));

		assert_eq!(
			Second.read("acme.b", |_, Stored| Stored.clone()),

			Some(json!({"pinned": true}))
		);

		assert!(!Third.contains_key("acme.b"));

		assert_eq!(State.Len(), 1);

		assert_eq!(State.Remove("acme.b").await, Some(false));

		let Fourth = State.Snapshot();

		assert!(!Arc::ptr_eq(&Third, &Fourth));

		// Clearing publishes the empty snapshot; the previous one is intact.
		assert_eq!(State.Clear().await, Some(1));

		let Fifth = State.Snapshot();

		assert!(!Arc::ptr_eq(&Fourth, &Fifth));

		assert_eq!(
			Fourth.read("acme.a", |_, Stored| Stored.clone()),

			Some(json!({"preRelease": false, "pinned": true}))
		);

		assert!(Fifth.is_empty());

		assert_eq!(State.Len(), 0);

		assert_eq!(State.Clear().await, Some(0));
	});
}

use std::sync::Arc;

use serde_json::json;

use super::{
	super::Handle::Handle,
	Support::{Fields, Keys},
};
