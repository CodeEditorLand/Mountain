//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::AppendOutput: AppendOutput

#[cfg(feature = "ReactorTerminalState")]
impl TerminalsTerminalState {
	/// Buffers a pre-start PTY output chunk through the registry reactor, or
	/// reports the terminal's started bit.
	///
	/// Returns `Some(true)` when the terminal was already started (emit live),
	/// `Some(false)` when the chunk was appended to the bounded pending buffer,
	/// and `None` when `id` is absent (callers treat that as emit live,
	/// matching the default `unwrap_or(true)`).
	pub async fn AppendOutput(&self, id: u64, Chunk: &[u8]) -> Option<bool> {
		self.Reactor.AppendOutput(id, Chunk.to_vec()).await
	}
}

use std::sync::Arc;

#[cfg(not(feature = "ReactorTerminalState"))]
#[cfg(not(feature = "ReactorTerminalState"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState,
	},
	dev_log,
};
