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

use serde_json::{Value, json};
use tauri::Emitter;
use CommonLibrary::IPC::SkyEvent;

use crate::Environment::MountainEnvironment::MountainEnvironment;

pub fn Fn(Params:Value, Environment:&MountainEnvironment) {
	let Handle = M!(Params |> Key("handle") |> Numbered |> Or(0));

	let Message = M!(
		Params
			|> Key("stringMessage")
			|> Texted
			|> Map(|S| S.to_string())
			|> Or_Else(|| M!(Params
				|> Key("bytesMessage")
				|> Map(|_| String::from("[binary]"))))
			|> Default
	);

	let _ = Environment.ApplicationHandle.emit_to(
		"main",
		SkyEvent::Enum::WebviewPostMessage.AsStr(),
		json!({ "handle": Handle, "message": Message }),
	);
}
