//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::WithCommands: WithCommands

impl Struct {
	/// Executes a closure with access to the command registry.
	pub fn WithCommands<F, T>(&self, f:F) -> T
	where
		F: FnOnce(&BBTreeMap<String, CommandHandler<Wry>>) -> T, {
		f(&self.CommandRegistry)
	}
}

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

use bbtree::BBTreeMap;
use parking_lot::Mutex;
use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::Struct,
	Environment::CommandProvider::Types::CommandHandler::Enum as CommandHandler,
	dev_log,
};
