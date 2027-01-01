//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let State = KeybindingState::default();

	assert_eq!(State.GetRevision(), 0);

	assert!(State.GetAllKeybindings().is_empty());

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// First async write lazily starts the keybinding actor; synchronous
		// snapshot reads below observe every published value.
		State
			.AddKeybinding(
				"cmd.a".to_string(),

				"ctrl+a".to_string(),

				Some("editorFocus".to_string()),
			)
			.await;

		assert_eq!(State.GetRevision(), 1);

		assert_eq!(State.LookupKeybinding("cmd.a"), Some("ctrl+a".to_string()));

		let Entries = State.GetAllKeybindings();

		assert_eq!(Entries.len(), 1);

		assert_eq!(Entries[0].CommandID, "cmd.a");

		assert_eq!(Entries[0].Keybinding, "ctrl+a");

		assert_eq!(Entries[0].When.as_deref(), Some("editorFocus"));

		// `GetAllKeybindings` returns an owned clone: mutating the returned
		// vector cannot change the published snapshot.
		let mut Mutated = Entries;

		Mutated.clear();

		assert_eq!(State.GetAllKeybindings().len(), 1);

		// A cloned state shares the handle, so writes through the clone are
		// visible through the original.
		let Clone = State.clone();

		Clone
			.AddKeybinding("cmd.a".to_string(), "ctrl+b".to_string(), None)
			.await;

		assert_eq!(State.GetRevision(), 2);

		assert_eq!(State.LookupKeybinding("cmd.a"), Some("ctrl+b".to_string()));

		// Snapshots published to readers are immutable: an `Arc` taken before
		// a write still holds the old aggregate, while a new snapshot reflects
		// the write.
		let Handle = KeybindingsHandle::new();

		let Before = Handle.Snapshot();

		assert_eq!(Before.Revision, 0);

		assert!(Before.Entries.is_empty());

		Handle
			.AddKeybinding("cmd.h".to_string(), "ctrl+h".to_string(), None)
			.await;

		let After = Handle.Snapshot();

		assert_eq!(Before.Revision, 0);

		assert!(Before.Entries.is_empty());

		assert_eq!(After.Revision, 1);

		assert_eq!(After.Entries.len(), 1);

		assert_eq!(After.Entries[0].CommandID, "cmd.h");

		assert_eq!(Handle.Read(|Snapshot| Snapshot.Revision), 1);
	});
}

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::{
	KeybindingState::KeybindingsKeybindingStateRow as KeybindingState,
	Reactor::Handle::Handle as KeybindingsHandle,
};
