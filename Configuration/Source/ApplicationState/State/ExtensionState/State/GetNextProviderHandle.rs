//! # LibraryMountain::ApplicationState::State::ExtensionState::State::GetNextProviderHandle: GetNextProviderHandle

impl ExtensionStateStateRow {

	/// Gets the next available unique identifier for a provider registration.
	///
	/// Default mode only: delegates to the synchronous registry atomic. Under
	/// `ReactorRegistry` this is the `async fn` below, which awaits the
	/// registry's reactor-backed handle allocation.
	#[cfg(not(feature = "ReactorRegistry"))]
	pub fn GetNextProviderHandle(&self) -> u32 {
		self.Registry.GetNextProviderHandle()
	}

	/// Gets the next available unique identifier for a provider registration.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it awaits the registry's
	/// typed `NextProviderHandle` command. The default mode signature is the
	/// synchronous delegation above.
	#[cfg(feature = "ReactorRegistry")]
	pub async fn GetNextProviderHandle(&self) -> u32 {
		self.Registry.GetNextProviderHandle().await
	}
}

use std::sync::Arc;

use tokio::sync::Notify;

use crate::{
	ApplicationState::State::ExtensionState::{
		ExtensionRegistry,
		ProviderRegistration,
		ScannedExtensions,
		State::ExtensionStateStateRow,
	},
	dev_log,
};
