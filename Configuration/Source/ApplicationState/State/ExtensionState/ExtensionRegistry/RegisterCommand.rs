//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::RegisterCommand: RegisterCommand

impl Struct {
	/// Registers a command.
	pub fn RegisterCommand(&self, name:String, handler:CommandHandler<Wry>) {
		let name_for_log = name.clone();

		let _ = self.CommandRegistry.insert(name, handler);

		dev_log!(
			"extensions",
			"[ExtensionRegistry] Command registered: {}",
			name_for_log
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
