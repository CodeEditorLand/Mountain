//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::SecurityIncident: report a security incident
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://security/incident` to `main`
//!   with `Params` unchanged.
//! - `MUST NOT` reshape or copy the payload (mechanism: `&Params` passed
//!   directly to `emit_to`).
//!
//! ## Limits
//!
//! - Does not validate or redact the incident payload.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Forward a security-incident report to the renderer.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://security/incident",

		&Params,
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://security/incident",

			Error
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
