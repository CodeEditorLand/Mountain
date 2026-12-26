//! # LibraryMountain::RunTime::Shutdown::ShutdownCocoonWithRetry::EmitExtHostPhase: lifecycle emit
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Phase, Forced)`: emits one ext-host lifecycle phase
//!   on the existing `sky://exthost/debug-close` channel.
//!
//! ## Limits
//!
//! - An emit failure is logged and never fails shutdown.

/// Emits one ext-host lifecycle phase on the existing
/// `sky://exthost/debug-close` channel; an emit failure is logged and never
/// fails shutdown.
pub(super) fn Fn<R:tauri::Runtime>(
	ApplicationHandle:&tauri::AppHandle<R>,

	Phase:&str,

	Forced:bool,
) {

	let Payload = serde_json::json!({
		"forced": Forced,
		"phase": Phase,
		"reason": "quit",
		"sidecar": SideCarIdentifier::Const,
	});

	if let Err(Error) = ApplicationHandle
		.emit(SkyEvent::Enum::ExtHostDebugClose.AsStr(), Payload)

	{
		dev_log!(
			"lifecycle",

			"warn: [ApplicationRunTime] ext-host lifecycle emit failed: {}",

			Error
		);
	}
}

use Common::IPC::SkyEvent;

use tauri::Emitter;

use super::SideCarIdentifier;

use crate::dev_log;
