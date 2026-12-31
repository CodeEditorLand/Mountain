//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::State::Table: backing storage

/// Backing storage for `Map`, initialised on first use.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table) static Static:OnceLock<Mutex<bbtree::unsync::BBTreeMap<String, ExtensionState::ContractExtensionState>>> = OnceLock::new();

use std::sync::OnceLock;

use parking_lot::Mutex;

use super::super::Contract::ExtensionState;
