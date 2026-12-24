//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::State::Registry: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use super::super::Types::State::Struct as State;
use self::Const as Registry;
/// Process-global scheme/handle table.
pub(in crate::Environment::Workspace::FileSystemProvider::Registry) static Const:Lazy<RwLock<State>> =
	Lazy::new(|| RwLock::new(State::default()));
