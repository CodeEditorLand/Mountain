//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::Test::GetterParity: GetterParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = DecorationsState::default();

		assert!(State.GetAll().is_empty());

		assert!(State.GetDecoration("file:///a.rs").is_none());

		let Mutations = [
			("file:///alpha.rs", json!({ "badge":"A", "tooltip":"Alpha" })),
			("file:///beta.rs", json!({ "badge":"B", "color":"red" })),
			("file:///gamma.rs", Value::Null),
		];

		for (URI, Decoration) in &Mutations {
			State.SetDecoration(URI, Decoration.clone()).await;
		}

		assert_eq!(State.GetAll().len(), 3);

		for (URI, Decoration) in &Mutations {
			assert_eq!(State.GetDecoration(URI).as_ref(), Some(Decoration));

			assert_eq!(State.GetAll().get(*URI), Some(Decoration));
		}

		assert!(State.GetDecoration("file:///missing.rs").is_none());

		// `GetDecoration` hands out detached clones: mutating one must not
		// touch the stored decoration.
		let mut Detached =
			State.GetDecoration("file:///alpha.rs").expect("decoration");

		Detached["badge"] = json!("mutated");

		assert_eq!(
			State.GetDecoration("file:///alpha.rs"),

			Some(Mutations[0].1.clone())
		);

		// `GetAll` hands out detached clones: mutating one must not touch
		// state.
		let mut All = State.GetAll();

		if let Some(Value::Object(Map)) = All.get_mut("file:///beta.rs") {
			Map.insert("badge".to_string(), json!("mutated"));
		}

		assert_eq!(
			State.GetDecoration("file:///beta.rs"),

			Some(Mutations[1].1.clone())
		);

		// Overwriting a URI replaces its value without adding an entry.
		let Replacement = json!({ "badge":"M", "propagate":true });

		State.SetDecoration("file:///alpha.rs", Replacement.clone()).await;

		assert_eq!(State.GetAll().len(), 3);

		assert_eq!(State.GetDecoration("file:///alpha.rs"), Some(Replacement));

		// `ClearDecoration` removes one URI; clearing an absent URI is a no-op.
		State.ClearDecoration("file:///beta.rs").await;

		assert_eq!(State.GetAll().len(), 2);

		assert!(State.GetDecoration("file:///beta.rs").is_none());

		assert_eq!(State.GetAll().get("file:///beta.rs"), None);

		State.ClearDecoration("file:///missing.rs").await;

		assert_eq!(State.GetAll().len(), 2);

		// Clearing every present URI leaves an empty map.
		State.ClearDecoration("file:///alpha.rs").await;

		State.ClearDecoration("file:///gamma.rs").await;

		assert!(State.GetAll().is_empty());

		assert!(State.GetDecoration("file:///alpha.rs").is_none());

		assert!(State.GetDecoration("file:///gamma.rs").is_none());
	});
}

use serde_json::{Value, json};

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::DecorationsDecorationsState as DecorationsState;
