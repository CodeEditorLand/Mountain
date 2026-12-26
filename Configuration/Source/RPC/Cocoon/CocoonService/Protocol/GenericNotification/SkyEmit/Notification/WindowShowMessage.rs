//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::WindowShowMessage: fire-and-forget toast
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://notification/show` to `main`
//!   with `Params` unchanged.
//! - `MUST NOT` reshape or copy the payload (mechanism: `&Params` passed
//!   directly to `emit_to`).
//!
//! ## Limits
//!
//! - Does not validate the payload shape (`message`, `severity`, `items`).
//! - Ignores the result of `emit_to`; a failed emit is not reported.
//!
//! Because: `window.showMessage` is the fire-and-forget toast; the
//! capitalised `Window.ShowMessage` round-trip request stays on the request
//! path.

/// Show a fire-and-forget notification through `sky://notification/show`.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let _ = Environment.ApplicationHandle.emit_to(
		"main",

		"sky://notification/show",

		&Params,
	);
}

use serde_json::Value;

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
