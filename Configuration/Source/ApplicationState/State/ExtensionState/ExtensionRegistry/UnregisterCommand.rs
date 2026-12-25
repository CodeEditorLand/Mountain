//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::UnregisterCommand: UnregisterCommand

impl Struct {
	/// Unregisters a command.
	pub fn UnregisterCommand(&self, name:&str) {
		self.CommandRegistry.remove(name);

		dev_log!(
			"extensions",
			"[ExtensionRegistry] Command unregistered: {}",
			name
		);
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
