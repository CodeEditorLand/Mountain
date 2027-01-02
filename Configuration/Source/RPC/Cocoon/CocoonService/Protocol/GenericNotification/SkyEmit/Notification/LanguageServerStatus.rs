//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::LanguageServerStatus: forwards a language-server status update to the renderer
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://language/server-status` to
//!   `main` with `Params` unchanged.
//! - `MUST NOT` reshape or copy the payload (mechanism: `&Params` passed
//!   directly to `emit_to`).
//!
//! ## Limits
//!
//! - Does not validate the payload shape (`languageId`, `state`, `detail`).
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Forward a language-server status update to the renderer.
pub fn Fn(Params: Value, Environment: &MountainEnvironment) {
	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://language/server-status",
		&Params,
	) {
		crate::dev_log!(
			"sky-emit",
			"[SkyEmit] fail target=main channel={} error={}",
			"sky://language/server-status",
			Error
		);
	}
}

use serde_json::Value;
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
