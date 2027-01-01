//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::with_auto_replies: with_auto_replies

impl TerminalsTerminalState {
	/// Runs `f` with the auto-reply rules for mutation while `Inner` is
	/// locked.
	pub fn with_auto_replies<R>(
		&self,

		f: impl FnOnce(&mut Vec<AutoReplyRule>) -> R,
	) -> R {
		let mut Guard = self.Inner.lock();

		f(&mut Guard.AutoReplies)
	}
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::{
			AutoReplyRule::TerminalsAutoReplyRule as AutoReplyRule,
			TerminalState::TerminalsTerminalState,
		},
	},
	dev_log,
};
