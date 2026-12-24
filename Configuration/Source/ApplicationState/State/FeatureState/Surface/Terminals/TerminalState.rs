//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState: TerminalState

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::Terminals::Struct as Terminals;

/// Active terminals state containing terminals by ID with next identifier
/// counter.
#[derive(Clone)]
pub struct Struct {
	/// Single mutex guarding every terminal-state invariant.
	Inner:Arc<Mutex<Terminals>>,
}

pub mod ImplDefault;
pub mod with_active;
pub mod with_active_mut;
pub mod with_revived;
pub mod with_auto_replies;
pub mod GetNextTerminalIdentifier;
pub mod GetAll;
pub mod Get;
pub mod GetArc;
pub mod AddOrUpdate;
pub mod Remove;
pub mod Clear;
pub mod Count;
pub mod Contains;
