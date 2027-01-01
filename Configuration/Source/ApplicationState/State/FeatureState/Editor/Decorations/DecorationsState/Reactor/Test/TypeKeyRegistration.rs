//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::Test::TypeKeyRegistration: TypeKeyRegistration

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = DecorationsState::default();

		assert!(!State.IsTypeKeyKnown("gitDecoration"));

		// First registration reports a new key; repeats report it as known.
		assert!(State.RegisterTypeKey("gitDecoration").await);

		assert!(State.IsTypeKeyKnown("gitDecoration"));

		assert!(!State.RegisterTypeKey("gitDecoration").await);

		assert!(State.RegisterTypeKey("errorDecoration").await);

		assert!(State.IsTypeKeyKnown("errorDecoration"));

		assert!(!State.IsTypeKeyKnown("missingDecoration"));

		assert!(!State.RegisterTypeKey("gitDecoration").await);

		// Keys are independent of decoration entries: clearing decorations
		// never forgets a registered key, and registering a key never creates
		// a decoration entry.
		State.SetDecoration("file:///a.rs", json!({ "badge":"M" })).await;

		State.ClearDecoration("file:///a.rs").await;

		assert!(State.GetAll().is_empty());

		assert!(State.IsTypeKeyKnown("gitDecoration"));

		assert!(State.RegisterTypeKey("customDecoration").await);

		assert!(State.GetAll().is_empty());

		// The type-key snapshot exposes exactly the registered keys.
		let Known = State.KnownTypeKeys.Snapshot();

		assert_eq!(Known.len(), 3);

		for Key in ["gitDecoration", "errorDecoration", "customDecoration"] {
			assert!(Known.contains(Key));
		}

		assert!(!Known.contains("missingDecoration"));
	});
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::DecorationsDecorationsState as DecorationsState;
