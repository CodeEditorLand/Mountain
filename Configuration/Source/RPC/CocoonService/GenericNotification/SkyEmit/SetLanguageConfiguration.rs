//! # SkyEmit::SetLanguageConfiguration: forward a language configuration
//!
//! ## What this is
//!
//! Emits `sky://language/configure` carrying the extension's parameters
//! verbatim, so the renderer applies the configuration the extension declared.
//!
//! ## What it refuses
//!
//! - A re-shaped payload: the params pass through unchanged, so the renderer
//!   sees exactly what the extension sent rather than a reconstruction.

use serde_json::Value;
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://language/configure",
		&Params,
	);
}
