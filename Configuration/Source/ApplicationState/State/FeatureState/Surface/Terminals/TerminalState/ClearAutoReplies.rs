//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::ClearAutoReplies: ClearAutoReplies

#[cfg(feature = "ReactorTerminalState")]
impl Struct {

	/// Clears every session-wide auto-reply rule through the registry reactor.
	pub async fn ClearAutoReplies(&self) {
		self.Reactor.ClearAutoReplies().await;
	}
}

use std::{collections::HashMap, sync::Arc};

#[cfg(not(feature = "ReactorTerminalState"))]
use bbtree::BBTreeMap;

#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::Struct,
	},
	dev_log,
};
