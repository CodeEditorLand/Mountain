//! # LibraryMountain::ApplicationState::State::ApplicationState::GetNextSourceControlManagementProviderHandle: GetNextSourceControlManagementProviderHandle

use std::sync::Arc;
use parking_lot::Mutex;
use parking_lot::RwLock;
use Common::Error::Common as Error_Common;
use crate::ApplicationState::State::ConfigurationState::Struct as ConfigurationState;
use crate::ApplicationState::State::ExtensionState::State::Struct as ExtensionState;
use crate::ApplicationState::State::FeatureState::State::Struct as FeatureState;
use crate::ApplicationState::State::TestProviderState::Struct as TestProviderState;
use crate::ApplicationState::State::UIState::Struct as UIState;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct as WorkspaceState;
use crate::dev_log;
use crate::ApplicationState::State::ApplicationState::Struct;

impl Struct {
	/// Gets the next available unique identifier for an SCM provider.
	pub fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.Feature.GetNextSourceControlManagementProviderHandle()
	}
}
