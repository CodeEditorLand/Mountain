//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::State::Registry: process-global scheme/handle table

/// Process-global scheme/handle table.
pub(crate) static Const: Lazy<RwLock<State>> =
	Lazy::new(|| RwLock::new(State::default()));

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
use super::super::Types::State::TypesStateRow as State;
use self::Const as Registry;
