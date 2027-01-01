//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::ResetProviderHandle: ResetProviderHandle
//!
//! ## Contract
//!
//! - `ResetProviderHandle()`: resets the provider-handle counter to its initial
//!   value `1`, so a fresh extension-host session allocates provider handles
//!   from the same starting point as the first session. Called before a fresh
//!   extension host is launched together with the provider table clear, so old
//!   and new provider handles never share a table.
//! - Default mode only: synchronous relaxed atomic store. Under
//!   `ReactorRegistry` this is an `async fn` that sends the typed
//!   `ResetProviderHandle` command to the state reactor and awaits the reply.
//!
//! ## Limits
//!
//! - Resetting while providers from the old session are still registered would
//!   alias handles; callers clear `ProviderRegistration` in the same boundary.

#[cfg(not(feature = "ReactorRegistry"))]
impl ExtensionStateExtensionRegistryRow {

	/// Resets the provider-handle counter to `1`.
	///
	/// Default mode only: synchronous relaxed atomic store.
	pub fn ResetProviderHandle(&self) {
		self.NextProviderHandle.store(1, AtomicOrdering::Relaxed);

		dev_log!(
			"extensions",

			"[ExtensionRegistry] Provider handle counter reset for a fresh \
			 extension-host session"
		);
	}
}

#[cfg(feature = "ReactorRegistry")]
impl ExtensionStateExtensionRegistryRow {

	/// Resets the provider-handle counter to `1` through the owning actor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it sends a typed
	/// `ResetProviderHandle` command to the state reactor and awaits the reply.
	pub async fn ResetProviderHandle(&self) {
		self.State.ResetProviderHandle().await;

		dev_log!(
			"extensions",

			"[ExtensionRegistry] Provider handle counter reset for a fresh \
			 extension-host session"
		);
	}
}

#[cfg(not(feature = "ReactorRegistry"))]
use std::{path::PathBuf, sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	}};

#[cfg(not(feature = "ReactorRegistry"))]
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
