//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::StartPowerMonitor: startup power monitor hook

use std::sync::Arc;

use super::Support::Power::EnsurePowerMonitor::Fn as EnsurePowerMonitor;

/// Startup hook: begins the OS power monitor before the first extension-host
/// service call. Idempotent.
pub fn Fn(
	State:Arc<
		crate::ApplicationState::State::ApplicationState::Struct,
	>,
) {
	EnsurePowerMonitor(State);
}
