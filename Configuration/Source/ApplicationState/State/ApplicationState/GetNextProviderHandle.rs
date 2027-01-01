//! # LibraryMountain::ApplicationState::State::ApplicationState::GetNextProviderHandle: GetNextProviderHandle

impl StateApplicationState {

	/// Gets the next available unique identifier for a provider registration.
	///
	/// Default mode only: delegates to the synchronous extension-state wrapper.
	/// Under `ReactorRegistry` this is the `async fn` below, which awaits the
	/// reactor-backed handle allocation.
	#[cfg(not(feature = "ReactorRegistry"))]
	pub fn GetNextProviderHandle(&self) -> u32 {
		self.Extension.GetNextProviderHandle()
	}

	/// Gets the next available unique identifier for a provider registration.
	///
	/// # Reactor mode
	///
	/// Under `ReactorRegistry` this is an `async fn`: it awaits the extension
	/// state wrapper, which sends a typed `NextProviderHandle` command to the
	/// registry state reactor. The default mode signature is the synchronous
	/// delegation above.
	#[cfg(feature = "ReactorRegistry")]
	pub async fn GetNextProviderHandle(&self) -> u32 {
		self.Extension.GetNextProviderHandle().await
	}
}

use std::sync::Arc;

use parking_lot::{Mutex, RwLock};

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::{
		ApplicationState::StateApplicationState,
		ConfigurationState::StateConfigurationState as ConfigurationState,
		ExtensionState::State::ExtensionStateStateRow as ExtensionState,
		FeatureState::State::FeatureStateStateRow as FeatureState,
		TestProviderState::StateTestProviderState as TestProviderState,
		UIState::StateUIState as UIState,
		WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow as WorkspaceState,
	},
	dev_log,
};
