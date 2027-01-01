//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::GetCommands: GetCommands

impl ExtensionStateExtensionRegistryRow {
	/// Gets all registered commands.
	pub fn GetCommands(&self) -> BBTreeMap<String, CommandHandler<Wry>> {
		self.WithCommands(|commands| {
			commands.range_cloned::<String, _>(..).collect()
		})
	}
}

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

use bbtree::unsync::BBTreeMap;
use parking_lot::Mutex;
use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow,
	Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler,
	dev_log,
};
