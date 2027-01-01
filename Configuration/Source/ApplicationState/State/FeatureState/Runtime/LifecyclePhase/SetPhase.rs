//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::SetPhase: SetPhase

#[cfg(not(feature = "ReactorLifecycle"))]
impl RuntimeLifecyclePhaseRow {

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

#[cfg(feature = "ReactorLifecycle")]
impl RuntimeLifecyclePhaseRow {

	/// Advance the lifecycle phase through the owning reactor. Only advances
	/// forward - never backwards.
	///
	/// # Reactor mode
	///
	/// Under `ReactorLifecycle` this is an `async fn`: it sends a typed
	/// `SetPhase` command to the lifecycle reactor and awaits the reply sent
	/// after the new immutable snapshot is published and `PhaseNotify` waiters
	/// are woken. Lower or equal phases are ignored by the actor. The default
	/// mode signature is synchronous.
	pub async fn SetPhase(&self, NewPhase:Phase) {
		self.Handle.SetPhase(NewPhase).await;
	}
}

use std::sync::Arc;

use parking_lot::Mutex;

use tokio::sync::Notify;

use Common::IPC::SkyEvent;

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::{
		Phase::LifecyclePhasePhaseType as Phase,
		RuntimeLifecyclePhaseRow,
	},
	IPC::SkyEmit::LogSkyEmit,
	Lifecycle::{Eventually, Ready, Restored, Starting},
	dev_log,
};
