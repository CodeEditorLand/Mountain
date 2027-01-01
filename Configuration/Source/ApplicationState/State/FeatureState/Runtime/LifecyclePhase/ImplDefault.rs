//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorLifecycle"))]
impl Default for RuntimeLifecyclePhaseRow {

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

/// `ReactorLifecycle` mode: one handle with the `Starting` snapshot and the
/// shared `PhaseNotify` handle. No task is spawned here, so `default()` stays
/// valid outside a Tokio runtime; the actor starts lazily on the first async
/// write.
#[cfg(feature = "ReactorLifecycle")]
impl Default for RuntimeLifecyclePhaseRow {

	fn default() -> Self {
		dev_log!(
			"lifecycle",

			"[LifecyclePhaseState] Initializing default lifecycle state \
			 (phase Starting)..."
		);

		let Handle = super::Reactor::Handle::Handle::new();

		let PhaseNotify = Handle.Notify();

		Self { Handle, PhaseNotify }
	}
}

use std::sync::Arc;

use parking_lot::Mutex;

use tokio::sync::Notify;

use Common::IPC::SkyEvent;

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::RuntimeLifecyclePhaseRow,
	IPC::SkyEmit::LogSkyEmit,
	Lifecycle::{Eventually, Ready, Restored, Starting},
	dev_log,
};
