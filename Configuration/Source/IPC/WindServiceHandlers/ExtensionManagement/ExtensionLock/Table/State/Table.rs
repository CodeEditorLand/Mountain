//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::State::Table: backing storage
//!

use std::{collections::HashMap, sync::OnceLock};

use parking_lot::Mutex;

use super::super::Contract::ExtensionState;

/// Backing storage for `Map`, initialised on first use.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table) static Static:OnceLock<Mutex<HashMap<String, ExtensionState::Struct>>> = OnceLock::new();
