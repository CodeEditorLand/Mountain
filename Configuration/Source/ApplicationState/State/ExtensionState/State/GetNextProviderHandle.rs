//! # LibraryMountain::ApplicationState::State::ExtensionState::State::GetNextProviderHandle: GetNextProviderHandle

impl Struct {
	/// Gets the next available unique identifier for a provider registration.
	pub fn GetNextProviderHandle(&self) -> u32 {
		self.Registry.GetNextProviderHandle()
	}
}

use std::sync::Arc;

use tokio::sync::Notify;

use crate::{
	ApplicationState::State::ExtensionState::{
		ExtensionRegistry,
		ProviderRegistration,
		ScannedExtensions,
		State::Struct,
	},
	dev_log,
};
