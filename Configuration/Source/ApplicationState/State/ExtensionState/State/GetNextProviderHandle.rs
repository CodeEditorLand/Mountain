//! # LibraryMountain::ApplicationState::State::ExtensionState::State::GetNextProviderHandle: GetNextProviderHandle

use std::sync::Arc;
use tokio::sync::Notify;
use crate::ApplicationState::State::ExtensionState::ExtensionRegistry;
use crate::ApplicationState::State::ExtensionState::ProviderRegistration;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::State::Struct;

impl Struct {
	/// Gets the next available unique identifier for a provider registration.
	pub fn GetNextProviderHandle(&self) -> u32 {
		self.Registry.GetNextProviderHandle()
	}
}
