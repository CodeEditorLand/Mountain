//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Test::LookupRevisionCacheParity: LookupRevisionCacheParity

#[test]
fn Fn() {

	let State = KeybindingState::default();

	assert_eq!(State.GetRevision(), 0);

	assert_eq!(State.LookupKeybinding("cmd.a"), None);

	assert!(State.GetAllKeybindings().is_empty());

	let InitialStamp =
		ResolvedKeybindingStamp { Revision:0, Modified:None, Length:0 };

	assert_eq!(State.GetResolvedCache(&InitialStamp), None);

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		State
			.AddKeybinding("cmd.a".to_string(), "ctrl+a".to_string(), None)
			.await;

		assert_eq!(State.GetRevision(), 1);

		assert_eq!(State.LookupKeybinding("cmd.a"), Some("ctrl+a".to_string()));

		// A second command appends in insertion order.
		State
			.AddKeybinding(
				"cmd.b".to_string(),

				"ctrl+b".to_string(),

				Some("editorFocus".to_string()),
			)
			.await;

		assert_eq!(State.GetRevision(), 2);

		let Entries = State.GetAllKeybindings();

		assert_eq!(Entries.len(), 2);

		assert_eq!(Entries[0].CommandID, "cmd.a");

		assert_eq!(Entries[0].Source, None);

		assert_eq!(Entries[1].CommandID, "cmd.b");

		assert_eq!(Entries[1].When.as_deref(), Some("editorFocus"));

		// AddKeybindingFromSource appends without displacing an entry from
		// another source, so the earlier user entry still wins lookup.
		State
			.AddKeybindingFromSource(
				"cmd.a".to_string(),

				"ctrl+shift+a".to_string(),

				None,

				"ext.one".to_string(),
			)
			.await;

		assert_eq!(State.GetRevision(), 3);

		assert_eq!(State.LookupKeybinding("cmd.a"), Some("ctrl+a".to_string()));

		let Entries = State.GetAllKeybindings();

		assert_eq!(Entries.len(), 3);

		assert_eq!(Entries[2].CommandID, "cmd.a");

		assert_eq!(Entries[2].Source.as_deref(), Some("ext.one"));

		// Replacing the same command+source removes only that source's previous
		// entry and appends the replacement at the end.
		State
			.AddKeybindingFromSource(
				"cmd.a".to_string(),

				"ctrl+shift+b".to_string(),

				None,

				"ext.one".to_string(),
			)
			.await;

		assert_eq!(State.GetRevision(), 4);

		let Entries = State.GetAllKeybindings();

		assert_eq!(Entries.len(), 3);

		assert_eq!(Entries[0].CommandID, "cmd.a");

		assert_eq!(Entries[0].Source, None);

		assert_eq!(Entries[1].CommandID, "cmd.b");

		assert_eq!(Entries[2].Keybinding, "ctrl+shift+b");

		assert_eq!(Entries[2].Source.as_deref(), Some("ext.one"));

		assert_eq!(State.LookupKeybinding("cmd.a"), Some("ctrl+a".to_string()));

		// AddKeybinding displaces every entry for the command (including
		// extension-owned entries) and appends the new user entry at the end.
		State
			.AddKeybinding("cmd.a".to_string(), "ctrl+z".to_string(), None)
			.await;

		assert_eq!(State.GetRevision(), 5);

		let Entries = State.GetAllKeybindings();

		assert_eq!(Entries.len(), 2);

		assert_eq!(Entries[0].CommandID, "cmd.b");

		assert_eq!(Entries[1].CommandID, "cmd.a");

		assert_eq!(Entries[1].Keybinding, "ctrl+z");

		assert_eq!(Entries[1].Source, None);

		assert_eq!(State.LookupKeybinding("cmd.a"), Some("ctrl+z".to_string()));

		assert_eq!(State.LookupKeybinding("cmd.b"), Some("ctrl+b".to_string()));

		// Resolved cache: a stamp matches only when revision, modified time and
		// length all match; setting the cache does not bump the revision.
		let Stamp = ResolvedKeybindingStamp {
			Revision:State.GetRevision(),
			Modified:None,
			Length:0,
		};

		assert_eq!(State.GetResolvedCache(&Stamp), None);

		let Rules = serde_json::json!([{ "command":"cmd.a", "key":"ctrl+z" }]);

		State.SetResolvedCache(Stamp, Rules.clone()).await;

		assert_eq!(State.GetRevision(), 5);

		assert_eq!(State.GetResolvedCache(&Stamp), Some(Rules.clone()));

		assert_eq!(
			State.GetResolvedCache(&ResolvedKeybindingStamp {
				Revision:Stamp.Revision + 1,
				..Stamp
			}),

			None
		);

		assert_eq!(
			State.GetResolvedCache(&ResolvedKeybindingStamp {
				Length:Stamp.Length + 1,
				..Stamp
			}),

			None
		);

		assert_eq!(
			State.GetResolvedCache(&ResolvedKeybindingStamp {
				Modified:Some(std::time::SystemTime::UNIX_EPOCH),
				..Stamp
			}),

			None
		);

		// An entry mutation bumps the revision: the cache entry itself is not
		// cleared, but a stamp built from the new current revision no longer
		// matches it, so resolution misses until the cache is rebuilt. A cache
		// write under the new revision then replaces the old entry, so the old
		// stamp misses too.
		State
			.AddKeybinding("cmd.c".to_string(), "ctrl+c".to_string(), None)
			.await;

		assert_eq!(State.GetRevision(), 6);

		assert_eq!(State.GetResolvedCache(&Stamp), Some(Rules.clone()));

		let NextStamp =
			ResolvedKeybindingStamp { Revision:6, Modified:None, Length:0 };

		assert_eq!(State.GetResolvedCache(&NextStamp), None);

		let NextRules = serde_json::json!([]);

		State.SetResolvedCache(NextStamp, NextRules.clone()).await;

		assert_eq!(State.GetResolvedCache(&NextStamp), Some(NextRules));

		assert_eq!(State.GetResolvedCache(&Stamp), None);

		assert_eq!(State.GetRevision(), 6);
	});
}

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::{
	KeybindingState::Struct as KeybindingState,
	ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp,
};
