//! # SkyEmit::OnDidReceiveMessage: relay a message a webview sent back
//!
//! ## What this is
//!
//! Emits `sky://webview/postMessage` carrying the panel handle and the message
//! text, so the renderer sees what the page posted.
//!
//! ## What it refuses
//!
//! - A silent binary: a `bytesMessage` is relayed as the literal `[binary]`, so
//!   the renderer learns a message arrived even though the payload is not text.

use FactoryMacro::T;
use serde_json::{Value, json};
use tauri::Emitter;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let Handle = Params.get("handle").and_then(|V| V.as_u64()).unwrap_or(0);

	let Message = T!(Params
		.get("stringMessage")
		.and_then(|V| V.as_str())
		.map(|S| S.to_string())
		.or_else(|| Params.get("bytesMessage").map(|_| "[binary]".to_string()))
		|> Default);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		"sky://webview/postMessage",
		json!({ "handle": Handle, "message": Message }),
	);
}
