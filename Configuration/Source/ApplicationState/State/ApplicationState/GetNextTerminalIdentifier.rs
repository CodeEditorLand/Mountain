//! # LibraryMountain::ApplicationState::State::ApplicationState::GetNextTerminalIdentifier: GetNextTerminalIdentifier

impl StateApplicationState {

	/// Gets the next available unique identifier for a terminal instance.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn GetNextTerminalIdentifier(&self) -> u64 {
		self.Feature.GetNextTerminalIdentifier()
	}

	/// Allocates the next available unique identifier for a terminal instance
	/// through the terminal registry reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTerminalState` this is an `async fn` awaiting the registry
	/// actor's allocation reply. The default mode signature is synchronous.
	#[cfg(feature = "ReactorTerminalState")]
	pub async fn GetNextTerminalIdentifier(&self) -> u64 {
		self.Feature.GetNextTerminalIdentifier().await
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
