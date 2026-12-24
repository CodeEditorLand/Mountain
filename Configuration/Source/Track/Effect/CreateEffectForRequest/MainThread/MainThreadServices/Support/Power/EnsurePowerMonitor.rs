//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::EnsurePowerMonitor: power monitor starter

use std::sync::Arc;

use super::MonitorPowerEvents::Fn as MonitorPowerEvents;

/// Starts the power monitor once for the process. Safe to call from any
/// `MainThreadServices` effect or from the startup hook; the Tauri async
/// runtime owns the monitor task.
pub(crate) fn Fn(
	State:Arc<
		crate::ApplicationState::State::ApplicationState::Struct,
	>,
) {
	static Started:std::sync::atomic::AtomicBool =
		std::sync::atomic::AtomicBool::new(false);

	if Started.swap(true, std::sync::atomic::Ordering::SeqCst) {
		return;
	}

	let _ = tauri::async_runtime::spawn(MonitorPowerEvents(State));
}
