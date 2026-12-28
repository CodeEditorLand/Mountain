//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::GetEnabledProposedAPIs: GetEnabledProposedAPIs

impl Struct {

	/// Gets all enabled proposed APIs.
	///
	/// Synchronous in both modes. Default mode reads the shared map; reactor
	/// mode clones out of the latest immutable registry snapshot.
	pub fn GetEnabledProposedAPIs(&self) -> HashMap<String, Vec<String>> {
		#[cfg(feature = "ReactorRegistry")]
		{
			self.State.Read(|Snapshot| Snapshot.EnabledProposedAPIs.clone())
		}

		#[cfg(not(feature = "ReactorRegistry"))]
		{
			self.EnabledProposedAPIs.range_cloned::<String, _>(..).collect()
		}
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
