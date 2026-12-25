//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::GetPhase: GetPhase

impl Struct {
	/// Return the current lifecycle phase.
	pub fn GetPhase(&self) -> Phase { *self.CurrentPhase.lock() }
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
