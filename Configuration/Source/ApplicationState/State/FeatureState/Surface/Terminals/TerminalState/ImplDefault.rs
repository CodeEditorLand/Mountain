//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::ImplDefault: ImplDefault

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::Terminals::Struct as Terminals;

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"terminal",
			"[TerminalState] Initializing default terminal state..."
		);

		Self {
			Inner:Arc::new(Mutex::new(Terminals {
				ActiveTerminals:BBTreeMap::new(),

				AutoReplies:Vec::new(),

				NextTerminalIdentifier:1,

				RevivedIDMap:BBTreeMap::new(),
			})),
		}
	}
}
