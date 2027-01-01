//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::StartPowerMonitor: startup power monitor hook

/// Startup hook: begins the OS power monitor before the first extension-host
/// service call. Idempotent.
pub fn Fn(
	State: Arc<
		crate::ApplicationState::State::ApplicationState::StateApplicationState,
	>,
) {
	EnsurePowerMonitor(State);
}

use std::sync::Arc;

use super::Support::Power::EnsurePowerMonitor::Fn as EnsurePowerMonitor;
