//! # SkyEmit::Notification::OpenExternal: open a URL in the system browser
//!
//! ## Contract
//!
//! - `Fn(<Params>, <Environment>)`: emits `sky://native/openExternal` with `{
//!   url }`.
//! - A missing or non-string `url` becomes `""` (mechanism: `Or`).
//!
//! ## Limits
//!
//! - Does not open the URL itself; the renderer hands it to the platform.
//! - Ignores the result of `emit`; a failed emit is not reported.
//!
//! Because: the renderer owns the platform hand-off rather than the extension
//! shelling out.

/// Ask the renderer to open `url` in the system browser.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {

	let _ = Environment.ApplicationHandle.emit(
		"sky://native/openExternal",

		json!({ "url": M!(Params |> Key("url") |> Texted |> Or("") |> Genic) }),
	);
}

use serde_json::{Value, json};

use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;
