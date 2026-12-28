//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::InstallAutoReply: InstallAutoReply

#[cfg(feature = "ReactorTerminalState")]
impl Struct {

	/// Installs an auto-reply rule through the registry reactor.
	///
	/// Applies the same precedence as the default closure path: a custom rule
	/// replaces a default rule with the same `Match` in place, a default rule
	/// never replaces an existing custom rule, and an unseen `Match` appends.
	pub async fn InstallAutoReply(&self, Rule:AutoReplyRule) {
		self.Reactor.InstallAutoReply(Rule).await;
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
