//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::ReadAutoReplies: ReadAutoReplies

impl Struct {

	/// Runs `Access` with the session-wide auto-reply rules.
	///
	/// Synchronous in both modes. Default mode locks the shared state for the
	/// duration of `Access`; `ReactorTerminalState` mode borrows the rules from
	/// the latest immutable snapshot without taking a mutex.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn ReadAutoReplies<R>(
		&self,

		Access:impl FnOnce(&[AutoReplyRule]) -> R,
	) -> R {
		let Guard = self.Inner.lock();

		Access(&Guard.AutoReplies)
	}

	/// Runs `Access` with the session-wide auto-reply rules from the latest
	/// immutable snapshot.
	#[cfg(feature = "ReactorTerminalState")]
	pub fn ReadAutoReplies<R>(
		&self,

		Access:impl FnOnce(&[AutoReplyRule]) -> R,
	) -> R {
		self.Reactor.Read(|Snapshot| Access(&Snapshot.AutoReplies))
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
		State::FeatureState::Surface::Terminals::{
			AutoReplyRule::Struct as AutoReplyRule,
			TerminalState::Struct,
		},
	},
	dev_log,
};
