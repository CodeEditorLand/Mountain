//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Test::ConcurrentUpdates: ConcurrentUpdates

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other. Each command is unique; no add may be
		// lost or clobber another writer's entry.
		let State = KeybindingState::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.AddKeybindingFromSource(
						format!("cmd.{Index}"),

						format!("ctrl+{Index}"),

						Some(format!("when{Index}")),

						"ext.shared".to_string(),
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.GetRevision(), 32);

		let Entries = State.GetAllKeybindings();

		assert_eq!(Entries.len(), 32);

		for Index in 0..32 {
			assert_eq!(
				State.LookupKeybinding(&format!("cmd.{Index}")),

				Some(format!("ctrl+{Index}"))
			);
		}

		// Concurrent source removals are serialized by the actor: exactly one
		// removes all 32 entries, the rest remove zero, and the revision bumps
		// once.
		let mut Tasks = Vec::new();

		for _ in 0..8 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State.RemoveKeybindingsBySource("ext.shared").await
			}));
		}

		let mut TotalRemoved = 0usize;

		for Task in Tasks {
			TotalRemoved += Task.await.expect("remover task");
		}

		assert_eq!(TotalRemoved, 32);

		assert_eq!(State.GetRevision(), 33);

		assert!(State.GetAllKeybindings().is_empty());

		// Concurrent writers to one command plus a cache write: exactly one
		// entry survives for the shared command, every add bumps the revision,
		// and the cache write cannot interleave with an entry mutation.
		let mut Tasks = Vec::new();

		for Index in 0..16 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.AddKeybinding(
						"cmd.shared".to_string(),

						format!("ctrl+{Index}"),

						None,
					)
					.await;
			}));
		}

		let Stamp =
			ResolvedKeybindingStamp { Revision:0, Modified:None, Length:0 };

		{
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State
					.SetResolvedCache(
						Stamp,

						serde_json::json!([{ "key":"ctrl+0" }]),
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("mixed writer task");
		}

		assert_eq!(State.GetRevision(), 49);

		let Entries = State.GetAllKeybindings();

		assert_eq!(Entries.len(), 1);

		assert_eq!(Entries[0].CommandID, "cmd.shared");

		assert_eq!(Entries[0].Source, None);

		assert!(State.LookupKeybinding("cmd.shared").is_some());

		// A cache written with the old revision stamp cannot hit the current
		// revision's stamp.
		let CurrentStamp = ResolvedKeybindingStamp {
			Revision:State.GetRevision(),
			Modified:None,
			Length:0,
		};

		assert_eq!(State.GetResolvedCache(&CurrentStamp), None);
	});
}

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::{
	KeybindingState::Struct as KeybindingState,
	ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp,
};
