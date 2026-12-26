//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Test::ConcurrentUpdates: ConcurrentUpdates

#[test]
fn Fn() {

	// Threads race the default locked state: each add is a unique command, so
	// no add may be lost or clobber another writer's entry.
	let State = KeybindingState::default();

	let mut Threads = Vec::new();

	for Index in 0..32 {
		let State = State.clone();

		Threads.push(std::thread::spawn(move || {
			State.AddKeybindingFromSource(
				format!("cmd.{Index}"),

				format!("ctrl+{Index}"),

				Some(format!("when{Index}")),

				"ext.shared".to_string(),
			);
		}));
	}

	for Thread in Threads {
		Thread.join().expect("writer thread");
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

	// Concurrent source removals: exactly one removes all 32 entries, the rest
	// remove zero, and the revision bumps once.
	let mut Threads = Vec::new();

	for _ in 0..8 {
		let State = State.clone();

		Threads.push(std::thread::spawn(move || {
			State.RemoveKeybindingsBySource("ext.shared")
		}));
	}

	let mut TotalRemoved = 0usize;

	for Thread in Threads {
		TotalRemoved += Thread.join().expect("remover thread");
	}

	assert_eq!(TotalRemoved, 32);

	assert_eq!(State.GetRevision(), 33);

	assert!(State.GetAllKeybindings().is_empty());

	// Concurrent writers to one command plus a cache write: exactly one entry
	// survives for the shared command, every add bumps the revision, and the
	// cache write cannot interleave with an entry mutation.
	let mut Threads = Vec::new();

	for Index in 0..16 {
		let State = State.clone();

		Threads.push(std::thread::spawn(move || {
			State.AddKeybinding(
				"cmd.shared".to_string(),

				format!("ctrl+{Index}"),

				None,
			);
		}));
	}

	let Stamp = ResolvedKeybindingStamp { Revision:0, Modified:None, Length:0 };

	{
		let State = State.clone();

		Threads.push(std::thread::spawn(move || {
			State.SetResolvedCache(
				Stamp,

				serde_json::json!([{ "key":"ctrl+0" }]),
			);
		}));
	}

	for Thread in Threads {
		Thread.join().expect("mixed writer thread");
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
}

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::{
	KeybindingState::Struct as KeybindingState,
	ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp,
};
