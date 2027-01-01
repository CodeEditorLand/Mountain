//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::Terminals: Terminals

/// State carried behind the single `TerminalState` mutex.
pub struct TerminalsTerminals {
	/// Active terminals organized by ID.
	pub ActiveTerminals: BBTreeMap<u64, Arc<Mutex<TerminalStateDTO>>>,

	/// Map from old (pre-reload) terminal ID to newly assigned ID.
	/// Populated by `localPty:reviveTerminalProcesses`; consumed by
	/// `localPty:getRevivedPtyNewID`. Each entry is popped on first
	/// read so the map stays small across reloads.
	pub RevivedIDMap: BBTreeMap<u64, u64>,

	/// Auto-reply rules installed via `localPty:installAutoReply`.
	/// Shared across all terminals for the session. The PTY output
	/// reader in `Common::Services::Surface::Terminal::Provider::Trait` checks
	/// every output chunk against these rules and writes the answer back when
	/// a match is found.
	pub AutoReplies: Vec<AutoReplyRule>,

	/// Counter for generating unique terminal identifiers.
	pub NextTerminalIdentifier: u64,
}

use std::sync::Arc;

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::{
		DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
		State::FeatureState::Surface::Terminals::AutoReplyRule::TerminalsAutoReplyRule as AutoReplyRule,
	},
	dev_log,
};
