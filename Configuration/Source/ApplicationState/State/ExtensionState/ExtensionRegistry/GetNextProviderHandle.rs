//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::GetNextProviderHandle: GetNextProviderHandle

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
	/// Gets the next available unique identifier for a provider registration.
	pub fn GetNextProviderHandle(&self) -> u32 {
		let current = self.NextProviderHandle.load(AtomicOrdering::Relaxed);

		if current > u32::MAX / 2 {
			dev_log!(
				"extensions",
				"warn: [ExtensionRegistry] GetNextProviderHandle near \
				 overflow ({}); wrap is about to degenerate IDs",
				current
			);
		}

		self.NextProviderHandle.fetch_add(1, AtomicOrdering::Relaxed)
	}
}
