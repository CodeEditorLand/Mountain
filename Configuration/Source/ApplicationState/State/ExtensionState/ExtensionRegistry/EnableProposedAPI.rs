//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::EnableProposedAPI: EnableProposedAPI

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
	/// Appends a proposed API name to an extension's enabled list.
	pub fn EnableProposedAPI(&self, extension_id:String, api_name:String) {
		let _ = self.EnabledProposedAPIs.update_or_insert(
			extension_id,
			Vec::new(),
			|_, List, _| {
				List.push(api_name);
			},
		);

		dev_log!("extensions", "[ExtensionRegistry] Proposed API enabled");
	}
}
