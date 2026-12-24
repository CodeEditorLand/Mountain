//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Test::AssertInvariant: AssertInvariant

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct as History;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct as NavigationHistoryState;

/// The cursor always names an entry when the stack is non-empty, and is 0
/// when the stack is empty.
pub(crate) fn Fn(State:&NavigationHistoryState) {
	let History = State.Test_Inner().lock();

	if History.Stack.is_empty() {
		assert_eq!(History.Index, 0);
	} else {
		assert!(History.Index < History.Stack.len());
	}
}
