//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::SetPhase: SetPhase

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

use std::sync::Arc;

use parking_lot::Mutex;
use tokio::sync::Notify;
use Common::IPC::SkyEvent;

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::{
		Phase::Type as Phase,
		Struct,
	},
	IPC::SkyEmit::LogSkyEmit,
	Lifecycle::{Eventually, Ready, Restored, Starting},
	dev_log,
};
