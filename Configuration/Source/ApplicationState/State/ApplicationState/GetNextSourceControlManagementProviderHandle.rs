//! # LibraryMountain::ApplicationState::State::ApplicationState::GetNextSourceControlManagementProviderHandle: GetNextSourceControlManagementProviderHandle

#[cfg(not(feature = "ReactorDiagnostics"))]
impl Struct {
	/// Gets the next available unique identifier for an SCM provider.
	pub fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.Feature.GetNextSourceControlManagementProviderHandle()
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl Struct {
	/// Gets the next available unique identifier for an SCM provider.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn` delegating to the
	/// feature-state handle counter reactor.
	pub async fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.Feature.GetNextSourceControlManagementProviderHandle().await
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
