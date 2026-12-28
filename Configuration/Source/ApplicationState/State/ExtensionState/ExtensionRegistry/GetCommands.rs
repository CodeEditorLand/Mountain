//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::GetCommands: GetCommands

impl Struct {

	/// Gets all registered commands.
	pub fn GetCommands(&self) -> HashMap<String, CommandHandler<Wry>> {
		self.WithCommands(|commands| {
			commands.range_cloned::<String, _>(..).collect()
		})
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
