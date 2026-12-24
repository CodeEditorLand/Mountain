//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::WithCommands: WithCommands

impl Struct {
	/// Executes a closure with access to the command registry.
	pub fn WithCommands<F, T>(&self, f:F) -> T
	where
		F: FnOnce(&BBTreeMap<String, CommandHandler<Wry>>) -> T, {
		f(&self.CommandRegistry)
	}
}

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use tauri::Wry;
use crate::Environment::CommandProvider::Types::CommandHandler::Enum as CommandHandler;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ExtensionRegistry::Struct;
