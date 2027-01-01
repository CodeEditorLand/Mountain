//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Phase: Phase

/// Application lifecycle phases (mirrors VS Code LifecyclePhase), derived
/// from the generated `Lifecycle` consts.
pub type LifecyclePhasePhaseType = u8;

/// Human-readable label for a lifecycle phase number.
///
/// The generated `Lifecycle` consts are `Starting`, `Ready`, `Restored` and
/// `Eventually`; any other value (including an unknown phase above 4) is
/// labelled `"Unknown"`.
pub fn Label(Phase:LifecyclePhasePhaseType) -> &'static str {

	match Phase {
		Starting => "Starting",

		Ready => "Ready",

		Restored => "Restored",

		Eventually => "Eventually",

		_ => "Unknown",
	}
}

use std::sync::Arc;

use parking_lot::Mutex;

use tokio::sync::Notify;

use Common::IPC::SkyEvent;

use crate::{
	IPC::SkyEmit::LogSkyEmit,
	Lifecycle::{Eventually, Ready, Restored, Starting},
	dev_log,
};
