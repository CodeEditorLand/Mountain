//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::SetPhase: SetPhase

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
use crate::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase::Type as Phase;

impl Struct {
	/// Advance the lifecycle phase. Only advances forward - never backwards.
	pub fn SetPhase(&self, NewPhase:Phase) {
		let mut Guard = self.CurrentPhase.lock();

		if NewPhase > *Guard {
			dev_log!(
				"lifecycle",
				"[LifecyclePhaseState] Phase advanced: {} → {}",
				*Guard,
				NewPhase
			);

			*Guard = NewPhase;

			// Wake all `LifecycleWhenPhase` waiters immediately.
			self.PhaseNotify.notify_waiters();
		}
	}
}
