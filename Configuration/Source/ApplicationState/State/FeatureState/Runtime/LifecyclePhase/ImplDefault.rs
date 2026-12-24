//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::ImplDefault: ImplDefault

use std::sync::Arc;
use parking_lot::Mutex;
use tokio::sync::Notify;
use Common::IPC::SkyEvent;
use crate::IPC::SkyEmit::LogSkyEmit;
use crate::Lifecycle::Eventually;
use crate::Lifecycle::Ready;
use crate::Lifecycle::Restored;
use crate::Lifecycle::Starting;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Struct;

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
