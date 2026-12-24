//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::GetCommands: GetCommands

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

impl Struct {
	/// Gets all registered commands.
	pub fn GetCommands(&self) -> HashMap<String, CommandHandler<Wry>> {
		self.WithCommands(|commands| {
			commands.range_cloned::<String, _>(..).collect()
		})
	}
}
