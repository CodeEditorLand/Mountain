//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::GetPhase: GetPhase

#[cfg(not(feature = "ReactorLifecycle"))]
impl RuntimeLifecyclePhaseRow {

	/// Return the current lifecycle phase.
	pub fn GetPhase(&self) -> Phase { *self.CurrentPhase.lock() }
}

#[cfg(feature = "ReactorLifecycle")]
impl RuntimeLifecyclePhaseRow {

	/// Return the current lifecycle phase.
	///
	/// # Reactor mode
	///
	/// Under `ReactorLifecycle` this stays synchronous: it borrows the latest
	/// published immutable `Arc<Snapshot>` with no mutex.
	pub fn GetPhase(&self) -> Phase { self.Handle.Phase() }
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
