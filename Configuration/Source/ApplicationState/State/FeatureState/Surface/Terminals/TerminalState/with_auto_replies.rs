//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::with_auto_replies: with_auto_replies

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::{
			AutoReplyRule::Struct as AutoReplyRule,
			TerminalState::Struct,
		},
	},
	dev_log,
};
