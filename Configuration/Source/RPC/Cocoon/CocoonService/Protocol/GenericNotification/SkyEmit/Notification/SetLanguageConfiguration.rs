//! # SkyEmit::Notification::SetLanguageConfiguration: forward a language configuration
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://language/configure` to `main`
//!   with `Params` unchanged.
//! - `MUST NOT` reshape or copy the payload (mechanism: `&Params` passed
//!   directly to `emit_to`).
//!
//! ## Limits
//!
//! - Does not validate the configuration shape.
//! - Ignores the result of `emit_to`; a failed emit is logged under `sky-emit`
//!   and is not reported to the caller.

/// Forward the language-configuration parameters to the renderer.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	if let Err(Error) = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://language/configure",

		&Params,
	) {
		crate::dev_log!(
			"sky-emit",

			"[SkyEmit] fail target=main channel={} error={}",

			"sky://language/configure",

			Error
		);
	}
}

use serde_json::Value;

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
