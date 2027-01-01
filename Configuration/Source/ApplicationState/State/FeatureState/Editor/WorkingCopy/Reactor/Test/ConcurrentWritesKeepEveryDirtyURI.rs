//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::Test::ConcurrentWritesKeepEveryDirtyURI: ConcurrentWritesKeepEveryDirtyURI

#[test]
fn Fn() {
	// Concurrent first writes race the lazy actor start as well as each
	// other's snapshot publications.
	let State = WorkingCopy::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State.SetDirty(&format!("file:///dirty{Index}.rs"), true).await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.GetDirtyCount(), 32);

		let mut Dirty = State.GetAllDirty();

		Dirty.sort();

		let mut Expected: Vec<String> =
			(0..32).map(|Index| format!("file:///dirty{Index}.rs")).collect();

		Expected.sort();

		assert_eq!(Dirty, Expected);

		for Index in 0..32 {
			assert!(State.IsDirty(&format!("file:///dirty{Index}.rs")));
		}

		let mut Cleaners = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Cleaners.push(tokio::spawn(async move {
				State
					.SetDirty(&format!("file:///dirty{Index}.rs"), false)
					.await;
			}));
		}

		for Task in Cleaners {
			Task.await.expect("cleaner task");
		}

		assert_eq!(State.GetDirtyCount(), 0);

		assert!(State.GetAllDirty().is_empty());
	});
}

use crate::ApplicationState::State::FeatureState::Editor::WorkingCopy::EditorWorkingCopy as WorkingCopy;
