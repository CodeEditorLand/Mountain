//! # LibraryMountain::ApplicationState::State::ApplicationState::SharedApplicationState: SharedApplicationState

/// Central, shared, thread-safe state for the entire Mountain application.
pub type Type = Arc<ApplicationState>;

use std::sync::Arc;

use parking_lot::{Mutex, RwLock};

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::{
		ApplicationState::Struct as ApplicationState,
		ConfigurationState::Struct as ConfigurationState,
		ExtensionState::State::Struct as ExtensionState,
		FeatureState::State::Struct as FeatureState,
		TestProviderState::Struct as TestProviderState,
		UIState::Struct as UIState,
		WorkspaceState::WorkspaceState::Struct as WorkspaceState,
	},
	dev_log,
};
