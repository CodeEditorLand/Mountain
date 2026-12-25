//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase: Phase

/// Application lifecycle phases (mirrors VS Code LifecyclePhase), derived
/// from the generated `Lifecycle` consts.
pub type Type = u8;

use std::sync::Arc;

use parking_lot::Mutex;
use tokio::sync::Notify;
use Common::IPC::SkyEvent;

use crate::{
	IPC::SkyEmit::LogSkyEmit,
	Lifecycle::{Eventually, Ready, Restored, Starting},
	dev_log,
};
