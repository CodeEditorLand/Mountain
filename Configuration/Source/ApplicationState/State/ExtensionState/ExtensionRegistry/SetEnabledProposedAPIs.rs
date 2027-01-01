//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::SetEnabledProposedAPIs: SetEnabledProposedAPIs

#[cfg(not(feature = "ReactorRegistry"))]
impl ExtensionStateExtensionRegistryRow {

	/// Sets the enabled proposed APIs.
	///
	/// Default mode only: synchronous in-place map replacement. Under
	/// `ReactorRegistry` this is the `async fn` below, which awaits the state
	/// actor's reply sent after the new snapshot is published.
	pub fn SetEnabledProposedAPIs(&self, apis:BBTreeMap<String, Vec<String>>) {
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

#[cfg(feature = "ReactorRegistry")]
impl ExtensionStateExtensionRegistryRow {

	/// Sets the enabled proposed APIs.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it sends a typed
	/// `SetEnabledProposedAPIs` command to the state reactor, which replaces
	/// its owned map, publishes a new immutable snapshot and replies. The
	/// default mode signature is the synchronous in-place replacement.
	pub async fn SetEnabledProposedAPIs(
		&self,

		apis:BBTreeMap<String, Vec<String>>,
	) {
		let Count = apis.len();

		self.State.SetEnabledProposedAPIs(apis).await;

		dev_log!(
			"extensions",

			"[ExtensionRegistry] Enabled proposed APIs updated ({} entries)",

			Count
		);
	}
}

#[cfg(not(feature = "ReactorRegistry"))]
use std::{path::PathBuf, sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	}};

#[cfg(feature = "ReactorRegistry")]

#[cfg(not(feature = "ReactorRegistry"))]
use bbtree::unsync::BBTreeMap;

#[cfg(not(feature = "ReactorRegistry"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorRegistry"))]
use tauri::Wry;

use crate::{
	ApplicationState::State::ExtensionState::ExtensionRegistry::ExtensionStateExtensionRegistryRow,
	dev_log,
};

#[cfg(not(feature = "ReactorRegistry"))]
use crate::Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler;
