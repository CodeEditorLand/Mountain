//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::with_auto_replies: with_auto_replies

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::AutoReplyRule::Struct as AutoReplyRule;

impl Struct {
	/// Runs `f` with the auto-reply rules for mutation while `Inner` is
	/// locked.
	pub fn with_auto_replies<R>(
		&self,

		f:impl FnOnce(&mut Vec<AutoReplyRule>) -> R,
	) -> R {
		let mut Guard = self.Inner.lock();

		f(&mut Guard.AutoReplies)
	}
}
