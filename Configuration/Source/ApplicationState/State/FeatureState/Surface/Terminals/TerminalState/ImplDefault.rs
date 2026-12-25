//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::ImplDefault: ImplDefault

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::{
			TerminalState::Struct,
			Terminals::Struct as Terminals,
		},
	},
	dev_log,
};
