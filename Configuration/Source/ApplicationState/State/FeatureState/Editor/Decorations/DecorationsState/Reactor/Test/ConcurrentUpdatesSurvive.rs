//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::Test::ConcurrentUpdatesSurvive: ConcurrentUpdatesSurvive

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other's writes.
		let State = DecorationsState::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.SetDecoration(
						&format!("file:///file{Index}.rs"),

						json!({ "badge":format!("{Index}") }),
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(
			State.GetAll().len(),

			32,

			"every concurrent set must survive"
		);

		for Index in 0..32 {
			assert_eq!(
				State.GetDecoration(&format!("file:///file{Index}.rs")),

				Some(json!({ "badge":format!("{Index}") }))
			);
		}

		// Concurrent type-key registrations race their own lazy actor start;
		// exactly one registration per distinct key reports `true`.
		let mut KeyTasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			KeyTasks.push(tokio::spawn(async move {
				State.RegisterTypeKey(&format!("type{Index}")).await
			}));
		}

		let mut Registered = 0;

		for Task in KeyTasks {
			if Task.await.expect("key task") {
				Registered += 1;
			}
		}

		assert_eq!(
			Registered, 32,

			"every distinct concurrent key registration must report new"
		);

		for Index in 0..32 {
			assert!(State.IsTypeKeyKnown(&format!("type{Index}")));
		}

		// Re-registering the same keys concurrently reports every one known.
		let mut RepeatTasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			RepeatTasks.push(tokio::spawn(async move {
				State.RegisterTypeKey(&format!("type{Index}")).await
			}));
		}

		for Task in RepeatTasks {
			assert!(
				!Task.await.expect("repeat key task"),

				"a known key must not register twice"
			);
		}

		assert_eq!(State.KnownTypeKeys.Snapshot().len(), 32);

		// Concurrent clears remove exactly the cleared URIs; entries and keys
		// stay independent.
		let mut ClearTasks = Vec::new();

		for Index in 0..16 {
			let State = State.clone();

			ClearTasks.push(tokio::spawn(async move {
				State.ClearDecoration(&format!("file:///file{Index}.rs")).await;
			}));
		}

		for Task in ClearTasks {
			Task.await.expect("clear task");
		}

		assert_eq!(State.GetAll().len(), 16);

		for Index in 0..16 {
			assert!(
				State
					.GetDecoration(&format!("file:///file{Index}.rs"))
					.is_none()
			);

			assert!(
				State
					.GetDecoration(&format!("file:///file{}.rs", Index + 16))
					.is_some()
			);
		}

		assert_eq!(
			State.KnownTypeKeys.Snapshot().len(),

			32,

			"decoration clears must not forget type keys"
		);
	});
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::DecorationsDecorationsState as DecorationsState;
