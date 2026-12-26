//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// Default mode is synchronous and needs no Tokio runtime.
	assert!(tokio::runtime::Handle::try_current().is_err());

	let State = KeybindingState::default();

	assert_eq!(State.GetRevision(), 0);

	assert!(State.GetAllKeybindings().is_empty());

	assert_eq!(State.LookupKeybinding("cmd.a"), None);

	let Stamp = ResolvedKeybindingStamp { Revision:0, Modified:None, Length:0 };

	assert_eq!(State.GetResolvedCache(&Stamp), None);

	// Every reader and writer works synchronously outside a runtime.
	State.AddKeybinding(
		"cmd.a".to_string(),

		"ctrl+a".to_string(),

		Some("editorFocus".to_string()),
	);

	assert_eq!(State.GetRevision(), 1);

	assert_eq!(State.LookupKeybinding("cmd.a"), Some("ctrl+a".to_string()));

	let Rules = serde_json::json!([{ "command":"cmd.a", "key":"ctrl+a" }]);

	let Stamp = ResolvedKeybindingStamp {
		Revision:State.GetRevision(),

		Modified:None,

		Length:0,
	};

	State.SetResolvedCache(Stamp, Rules.clone());

	assert_eq!(State.GetResolvedCache(&Stamp), Some(Rules.clone()));

	// A clone shares the same locked state.
	let Clone = State.clone();

	Clone.RemoveKeybinding("cmd.a");

	assert_eq!(State.GetRevision(), 2);

	assert_eq!(State.LookupKeybinding("cmd.a"), None);

	// The retained cache entry still matches its own old stamp, but a stamp
	// built from the new revision misses until the cache is rebuilt.
	assert_eq!(State.GetResolvedCache(&Stamp), Some(Rules));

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
