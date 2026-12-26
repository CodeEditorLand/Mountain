//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceReload::Lifecycle::EmitReloadPhase: emit reload lifecycle phase

/// Emits one `sky://exthost/debug-reload` lifecycle phase; emit failures are
/// logged only.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugService::DebugServiceReload) fn Fn<
	R:tauri::Runtime,

>(
	ApplicationHandle:&AppHandle<R>,

	Payload:Value,
) {

	match ApplicationHandle
		.emit(SkyEvent::Enum::ExtHostDebugReload.AsStr(), Payload)

	{
		Err(Error) => {
			dev_log!(
				"exthost",

				"warn: extensionhostdebugservice:reload emit failed: {}",

				Error
			);
		},

		Ok(_) => {},
	}
}

use serde_json::Value;

use tauri::{AppHandle, Emitter};

use Common::IPC::SkyEvent;

use crate::dev_log;
