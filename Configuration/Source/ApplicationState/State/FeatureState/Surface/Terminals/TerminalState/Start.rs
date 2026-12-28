//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Start: Start

#[cfg(feature = "ReactorTerminalState")]
impl Struct {

	/// Marks the terminal started and returns its identity plus replay bytes
	/// under the registry actor's atomic started/pending handoff.
	///
	/// Returns `None` when `id` is absent; callers fall back to
	/// `("terminal", 0, Vec::new())` exactly like the default `unwrap_or_else`.
	pub async fn Start(&self, id:u64) -> Option<StartOutcome> {
		self.Reactor.Start(id).await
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
		State::FeatureState::Surface::Terminals::TerminalState::{
			Reactor::StartOutcome::Struct as StartOutcome,
			Struct,
		},
	},
	dev_log,
};
