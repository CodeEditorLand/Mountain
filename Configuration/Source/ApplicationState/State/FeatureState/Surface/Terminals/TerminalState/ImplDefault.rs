//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorTerminalState"))]
impl Default for TerminalsTerminalState {
	fn default() -> Self {
		dev_log!(
			"terminal",
			"[TerminalState] Initializing default terminal state..."
		);

		Self {
			Inner: Arc::new(Mutex::new(Terminals {
				ActiveTerminals: BBTreeMap::new(),

				AutoReplies: Vec::new(),

				NextTerminalIdentifier: 1,

				RevivedIDMap: BBTreeMap::new(),
			})),
		}
	}
}

/// `ReactorTerminalState` mode: the handle starts with an empty registry
/// snapshot (identifier counter at 1) and spawns nothing, so `default()` stays
/// valid outside a Tokio runtime; the actor starts lazily on the first async
/// write.
#[cfg(feature = "ReactorTerminalState")]
impl Default for TerminalsTerminalState {
	fn default() -> Self {
		dev_log!(
			"terminal",
			"[TerminalState] Initializing default terminal state..."
		);

		Self { Reactor: super::Reactor::Handle::Handle::new() }
	}
}

use std::sync::Arc;

#[cfg(not(feature = "ReactorTerminalState"))]
use bbtree::BBTreeMap;
#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::{
			TerminalState::TerminalsTerminalState,
			Terminals::TerminalsTerminals as Terminals,
		},
	},
	dev_log,
};
