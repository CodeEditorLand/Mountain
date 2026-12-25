//! # LibraryMountain::ApplicationState::State::ApplicationState::GetNextTerminalIdentifier: GetNextTerminalIdentifier

impl Struct {
	/// Gets the next available unique identifier for a terminal instance.
	pub fn GetNextTerminalIdentifier(&self) -> u64 {
		self.Feature.GetNextTerminalIdentifier()
	}
}

use std::sync::Arc;

use parking_lot::{Mutex, RwLock};
use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::{
		ApplicationState::Struct,
		ConfigurationState::Struct as ConfigurationState,
		ExtensionState::State::Struct as ExtensionState,
		FeatureState::State::Struct as FeatureState,
		TestProviderState::Struct as TestProviderState,
		UIState::Struct as UIState,
		WorkspaceState::WorkspaceState::Struct as WorkspaceState,
	},
	dev_log,
};
