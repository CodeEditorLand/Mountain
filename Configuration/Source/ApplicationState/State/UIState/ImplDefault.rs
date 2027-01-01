//! # LibraryMountain::ApplicationState::State::UIState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorUIState"))]
impl Default for StateUIState {

	fn default() -> Self {
		dev_log!("window", "[UIState] Initializing default UI state...");

		Self {
			PendingUserInterfaceRequest:Arc::new(Mutex::new(BBTreeMap::new())),
		}
	}
}

/// `ReactorUIState` mode: the state gets one handle with an empty id snapshot.
/// No task is spawned here, so `default()` stays valid outside a Tokio runtime;
/// the actor starts lazily on the first async write.
#[cfg(feature = "ReactorUIState")]
impl Default for StateUIState {

	fn default() -> Self {
		dev_log!("window", "[UIState] Initializing default UI state...");

		Self {
			PendingUserInterfaceRequest:super::Reactor::Handle::Handle::new(),
		}
	}
}

#[cfg(not(feature = "ReactorUIState"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorUIState"))]
use bbtree::unsync::BBTreeMap;

#[cfg(not(feature = "ReactorUIState"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorUIState"))]
use Common::Error::Common as Error_Common;

use crate::{ApplicationState::State::UIState::StateUIState, dev_log};
