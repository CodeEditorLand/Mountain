//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// No Tokio runtime is active here: `default()` must not spawn a task and
	// synchronous snapshot reads must work.
	assert!(tokio::runtime::Handle::try_current().is_err());

	let State = KeybindingState::default();

	assert_eq!(State.GetRevision(), 0);

	assert!(State.GetAllKeybindings().is_empty());

	assert_eq!(State.LookupKeybinding("cmd.a"), None);

	let Stamp = ResolvedKeybindingStamp { Revision:0, Modified:None, Length:0 };

	assert_eq!(State.GetResolvedCache(&Stamp), None);

	// Cloning shares the not-yet-started handle and snapshot; it spawns
	// nothing either.
	let Clone = State.clone();

	assert_eq!(Clone.GetRevision(), 0);

	assert!(Clone.GetAllKeybindings().is_empty());

	assert_eq!(Clone.LookupKeybinding("cmd.a"), None);
}

use crate::ApplicationState::State::FeatureState::Editor::Keybindings::{
	KeybindingState::Struct as KeybindingState,
	ResolvedKeybindingStamp::Struct as ResolvedKeybindingStamp,
};
