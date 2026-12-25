//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState: NavigationHistoryState

/// Tracks the editor navigation history stack (back/forward).
/// Implements a cursor-based navigation stack where `Index` points to the
/// current position. GoBack decrements the index; GoForward increments it.
/// Pushing a new entry truncates forward history.
#[derive(Clone)]
pub struct Struct {
	/// The stack and its cursor under one lock.
	Inner:Arc<Mutex<History>>,
}

pub mod ImplDefault;

pub mod CanGoBack;

pub mod CanGoForward;

pub mod GoBack;

pub mod GoForward;

pub mod Push;

pub mod Clear;

pub mod GetStack;

#[cfg(test)]
impl Struct {
	/// Test-only access to the shared history guard for invariant checks.
	pub(crate) fn Test_Inner(&self) -> &Arc<Mutex<History>> { &self.Inner }
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct as History,
	dev_log,
};
