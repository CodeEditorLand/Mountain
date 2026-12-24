//! # LibraryMountain::ApplicationState::State::ApplicationState::ImplDefault: ImplDefault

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
