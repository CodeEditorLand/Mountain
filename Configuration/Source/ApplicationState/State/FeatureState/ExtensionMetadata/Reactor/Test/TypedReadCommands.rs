//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Test::TypedReadCommands: TypedReadCommands

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Handle::new();

		assert_eq!(State.GetAsync("acme.none").await, None);

		assert_eq!(State.LenAsync().await, Some(0));

		assert_eq!(State.ContainsAsync("acme.none").await, Some(false));

		assert!(State.GetAllAsync().await.expect("all").is_empty());

		State
			.Merge("acme.b", &Fields(json!({"pinned": true})))
			.await
			.expect("merge acme.b");

		State
			.Merge("acme.a", &Fields(json!({"preRelease": true})))
			.await
			.expect("merge acme.a");

		// Typed read commands observe the published writes.
		assert_eq!(
			State.GetAsync("acme.a").await,

			Some(json!({"preRelease": true}))
		);

		assert_eq!(State.GetAsync("acme.missing").await, None);

		assert_eq!(State.LenAsync().await, Some(2));

		assert_eq!(State.ContainsAsync("acme.b").await, Some(true));

		assert_eq!(State.ContainsAsync("acme.missing").await, Some(false));

		let All = State.GetAllAsync().await.expect("all");

		assert_eq!(
			Keys(&All),

			vec!["acme.a".to_string(), "acme.b".to_string()]
		);

		assert_eq!(
			All.read("acme.a", |_, Stored| Stored.clone()),

			Some(json!({"preRelease": true}))
		);

		assert_eq!(
			All.read("acme.b", |_, Stored| Stored.clone()),

			Some(json!({"pinned": true}))
		);

		// Actor reads agree with synchronous snapshot reads.
		assert_eq!(State.GetAsync("acme.a").await, State.Get("acme.a"));

		assert_eq!(State.LenAsync().await, Some(State.Len()));

		assert_eq!(
			State.ContainsAsync("acme.b").await,

			Some(State.Contains("acme.b"))
		);

		// Mutations through the actor are reflected by the typed reads.
		assert_eq!(State.Remove("acme.b").await, Some(true));

		assert_eq!(State.Remove("acme.b").await, Some(false));

		assert_eq!(State.GetAsync("acme.b").await, None);

		assert_eq!(State.LenAsync().await, Some(1));

		assert_eq!(State.Clear().await, Some(1));

		assert_eq!(State.Clear().await, Some(0));

		assert!(State.GetAllAsync().await.expect("all").is_empty());

		assert_eq!(State.LenAsync().await, Some(0));
	});
}

use serde_json::json;

use super::{
	super::Handle::Handle,
	Support::{Fields, Keys},
};
