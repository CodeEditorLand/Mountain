//! # LibraryMountain::ApplicationState::State::ApplicationState::ImplDefault: ImplDefault

impl Default for Struct {

	fn default() -> Self {
		dev_log!(
			"lifecycle",

			"[ApplicationState] Initializing default application state..."
		);

		Self {
			Configuration:Default::default(),

			Extension:Default::default(),

			Feature:Default::default(),

			GlobalMementoPath:Arc::new(Mutex::new(Default::default())),

			TestProviderState:Arc::new(RwLock::new(TestProviderState::new())),

			UI:Default::default(),

			WorkSpaceMementoPath:Arc::new(Mutex::new(None)),

			Workspace:Default::default(),
		}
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
