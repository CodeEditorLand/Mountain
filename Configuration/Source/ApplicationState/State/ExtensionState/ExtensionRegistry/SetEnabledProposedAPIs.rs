//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::SetEnabledProposedAPIs: SetEnabledProposedAPIs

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
	/// Sets the enabled proposed APIs.
	pub fn SetEnabledProposedAPIs(&self, apis:HashMap<String, Vec<String>>) {
		let mut Keys = Vec::new();

		let _ = self.EnabledProposedAPIs.scan::<String, ()>(.., |Key, _| {
			Keys.push(Key.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Key in Keys {
			self.EnabledProposedAPIs.remove(&Key);
		}

		for (Key, Value) in apis {
			let _ = self.EnabledProposedAPIs.insert(Key, Value);
		}

		let mut Count = 0usize;

		let _ = self.EnabledProposedAPIs.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"extensions",
			"[ExtensionRegistry] Enabled proposed APIs updated ({} entries)",
			Count
		);
	}
}
