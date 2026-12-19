//! # SkyEmit::OpenExternal: open a URL in the system browser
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

use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Ask the renderer to open `url` in the system browser.
pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let URLString = M!(Params |> Key("url") |> Texted |> Or("") |> Genic);

	let _ = Environment
		.ApplicationHandle
		.emit("sky://native/openExternal", json!({ "url": URLString }));
}
