//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugServiceClose::Contract::EmitClosePhase: emit close lifecycle phase

/// Emits one `sky://exthost/debug-close` lifecycle phase; emit failures are
/// logged only.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::DebugService::DebugServiceClose) fn Fn<
	R:tauri::Runtime,

>(
	ApplicationHandle:&AppHandle<R>,

	Payload:Value,
) {

	match ApplicationHandle
		.emit(SkyEvent::Enum::ExtHostDebugClose.AsStr(), Payload)

	{
		Err(Error) => {
			dev_log!(
				"exthost",

				"warn: extensionhostdebugservice:close emit failed: {}",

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
