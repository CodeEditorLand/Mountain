//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty registry snapshot and spawns nothing. Reads are
	// synchronous from that snapshot.
	let State = TerminalState::default();

	assert_eq!(State.Count(), 0);

	assert!(!State.Contains(1));

	assert!(State.Get(1).is_none());

	assert!(State.GetAll().is_empty());

	assert!(State.GetArc(1).is_none());

	assert!(State.Identifiers().is_empty());

	assert!(State.ActiveIdentities().is_empty());

	assert_eq!(State.ReadAutoReplies(|Rules| Rules.len()), 0);

	// Cloning the handle outside a runtime shares the same empty snapshot.
	let Clone = State.clone();

	assert_eq!(Clone.Count(), 0);
}

use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState as TerminalState;
