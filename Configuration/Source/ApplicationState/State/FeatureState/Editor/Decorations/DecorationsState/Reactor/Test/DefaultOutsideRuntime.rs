//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: each handle starts
	// with an empty snapshot and spawns nothing.
	let State = DecorationsState::default();

	assert!(State.GetAll().is_empty());

	assert!(State.GetDecoration("file:///a.rs").is_none());

	assert!(!State.IsTypeKeyKnown("gitDecoration"));

	// Bare handles are equally safe outside a runtime until their first write.
	let Entries = EntryHandle::new();

	assert!(Entries.Read(|Map| Map.is_empty()));

	assert!(Entries.Snapshot().is_empty());

	let TypeKeys = TypeKeyHandle::new();

	assert!(TypeKeys.Snapshot().is_empty());

	assert!(!TypeKeys.contains("gitDecoration"));
}

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::{
	Reactor::{
		EntryHandle::Handle as EntryHandle,
		TypeKeyHandle::Handle as TypeKeyHandle,
	},
	DecorationsDecorationsState as DecorationsState,
};
