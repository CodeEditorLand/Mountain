//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"lifecycle",
			"[LifecyclePhaseState] Initializing default lifecycle state \
			 (phase Starting)..."
		);

		Self {
			CurrentPhase:Arc::new(Mutex::new(Starting)),

			PhaseNotify:Arc::new(Notify::new()),
		}
	}
}

use std::sync::Arc;

use parking_lot::Mutex;
use tokio::sync::Notify;
use Common::IPC::SkyEvent;

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Struct,
	IPC::SkyEmit::LogSkyEmit,
	Lifecycle::{Eventually, Ready, Restored, Starting},
	dev_log,
};
