//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::GetNextProviderHandle: GetNextProviderHandle

#[cfg(not(feature = "ReactorRegistry"))]
impl ExtensionStateExtensionRegistryRow {

	/// Gets the next available unique identifier for a provider registration.
	///
	/// Default mode only: synchronous relaxed atomic fetch-add. Under
	/// `ReactorRegistry` this is the `async fn` below, which awaits the state
	/// actor's reply carrying the pre-increment value.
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

#[cfg(feature = "ReactorRegistry")]
impl ExtensionStateExtensionRegistryRow {

	/// Gets the next available unique identifier for a provider registration.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it sends a typed
	/// `NextProviderHandle` command to the state reactor, which owns the
	/// counter, increments it with wrapping arithmetic and replies with the
	/// pre-increment value. The default mode signature is the synchronous
	/// atomic fetch-add.
	pub async fn GetNextProviderHandle(&self) -> u32 {
		let current = self.State.NextProviderHandle().await;

		if current > u32::MAX / 2 {
			dev_log!(
				"extensions",

				"warn: [ExtensionRegistry] GetNextProviderHandle near \
				 overflow ({}); wrap is about to degenerate IDs",
				current
			);
		}

		current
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
