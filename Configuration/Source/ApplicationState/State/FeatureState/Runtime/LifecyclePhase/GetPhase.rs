//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::GetPhase: GetPhase

impl Struct {
	/// Return the current lifecycle phase.
	pub fn GetPhase(&self) -> Phase { *self.CurrentPhase.lock() }
}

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
