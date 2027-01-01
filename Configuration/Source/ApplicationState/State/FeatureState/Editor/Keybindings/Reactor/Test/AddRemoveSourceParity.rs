//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Test::AddRemoveSourceParity: AddRemoveSourceParity

#[test]
fn Fn() {

	let State = KeybindingState::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		State
			.AddKeybinding("cmd.user".to_string(), "ctrl+u".to_string(), None)
			.await;

		State
			.AddKeybindingFromSource(
				"cmd.ext".to_string(),

				"ctrl+e".to_string(),

				None,

				"ext.one".to_string(),
			)
			.await;

		State
			.AddKeybindingFromSource(
				"cmd.ext".to_string(),

				"ctrl+alt+e".to_string(),

				Some("editorFocus".to_string()),

				"ext.two".to_string(),
			)
			.await;

		State
			.AddKeybindingFromSource(
				"cmd.only".to_string(),

				"ctrl+o".to_string(),

				None,

				"ext.one".to_string(),
			)
			.await;

		assert_eq!(State.GetRevision(), 4);

		assert_eq!(State.GetAllKeybindings().len(), 4);

		// Lookup precedence: first matching entry in insertion order.
		assert_eq!(
			State.LookupKeybinding("cmd.ext"),

			Some("ctrl+e".to_string())
		);

		// Removing an absent command leaves entries and revision unchanged.
		State.RemoveKeybinding("cmd.missing").await;

		assert_eq!(State.GetRevision(), 4);

		assert_eq!(State.GetAllKeybindings().len(), 4);

		// Removing a command drops every entry for it and bumps once.
		State.RemoveKeybinding("cmd.ext").await;

		assert_eq!(State.GetRevision(), 5);

		assert_eq!(State.LookupKeybinding("cmd.ext"), None);

		let Entries = State.GetAllKeybindings();

		assert_eq!(Entries.len(), 2);

		assert_eq!(Entries[0].CommandID, "cmd.user");

		assert_eq!(Entries[1].CommandID, "cmd.only");

		// Removing the same absent command again does not bump.
		State.RemoveKeybinding("cmd.ext").await;

		assert_eq!(State.GetRevision(), 5);

		// Source removal drops only that source's entries and reports the
		// count.
		State
			.AddKeybindingFromSource(
				"cmd.ext.extra".to_string(),

				"ctrl+x".to_string(),

				None,

				"ext.one".to_string(),
			)
			.await;

		assert_eq!(State.GetRevision(), 6);

		assert_eq!(State.RemoveKeybindingsBySource("ext.one").await, 2);

		assert_eq!(State.GetRevision(), 7);

		assert_eq!(State.LookupKeybinding("cmd.only"), None);

		assert_eq!(State.LookupKeybinding("cmd.ext.extra"), None);

		assert_eq!(
			State.LookupKeybinding("cmd.user"),

			Some("ctrl+u".to_string())
		);

		// A source with no remaining entries removes zero and does not bump.
		assert_eq!(State.RemoveKeybindingsBySource("ext.one").await, 0);

		assert_eq!(State.GetRevision(), 7);

		assert_eq!(State.RemoveKeybindingsBySource("missing").await, 0);

		assert_eq!(State.GetRevision(), 7);

		// Source removal never drops user entries (Source: None).
		let Entries = State.GetAllKeybindings();

		assert_eq!(Entries.len(), 1);

		assert_eq!(Entries[0].CommandID, "cmd.user");

		assert_eq!(Entries[0].Source, None);

		// Removing a command also drops user entries.
		State.RemoveKeybinding("cmd.user").await;

		assert_eq!(State.GetRevision(), 8);

		assert!(State.GetAllKeybindings().is_empty());

		// A clone shares the same handle, snapshot and actor.
		let Clone = State.clone();

		Clone
			.AddKeybinding("cmd.clone".to_string(), "ctrl+k".to_string(), None)
			.await;

		assert_eq!(
			State.LookupKeybinding("cmd.clone"),

			Some("ctrl+k".to_string())
		);

		assert_eq!(State.GetRevision(), 9);
	});
}

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::KeybindingsKeybindingStateRow as KeybindingState;
