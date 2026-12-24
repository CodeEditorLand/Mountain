//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::State::Table: backing storage
//!

/// Backing storage for `Map`, initialised on first use.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table) static Static:OnceLock<Mutex<HashMap<String, ExtensionState::Struct>>> = OnceLock::new();

use std::{collections::HashMap, sync::OnceLock};

use parking_lot::Mutex;

use super::super::Contract::ExtensionState;
