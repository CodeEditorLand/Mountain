//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetWebSocketConfig: WebSocket endpoints
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns `{ "port", "secret",
//!   "mountainPort", "mountainSecret" }`; `port` and `secret` come from
//!   `CocoonManagement::WebSocket::{WSPort::Fn, WSSecretHex::Fn}`,
//!   `mountainPort` is `MountainWebSocketPort` parsed as `u16`, and
//!   `mountainSecret` is `MountainWebSocketSecret`.
//! - Refuses a missing or unparseable `MountainWebSocketPort` when ... falls
//!   back to `0` (mechanism: `parse::<u16>().ok().unwrap_or(0)`).
//! - Refuses a missing `MountainWebSocketSecret` when ... falls back to `""`
//!   (mechanism: `Default` on `Option<String>`).
//!
//! ## Limits
//!
//! - Does not validate the secret's encoding or non-emptiness.
//! - Reads the environment variables on every call, not once at startup.
//! - Always `Ok`, never `Err`.

/// Returns the Cocoon and Mountain WebSocket port/secret pairs.
pub async fn Fn() -> Result<Value, String> {

	use crate::ProcessManagement::CocoonManagement::WebSocket::{
		WSPort::Fn as WSPort,
		WSSecretHex::Fn as WSSecretHex,
	};

	Ok(json!({
		"mountainPort": Hosted::Environment::Read::String("MountainWebSocketPort")
		.and_then(|P| P.parse::<u16>().ok())
		.unwrap_or(0),
		"mountainSecret": M!(Hosted::Environment::Read::String("MountainWebSocketSecret") |> Default),
		"port": WSPort(),
		"secret": WSSecretHex(),
	}))
}

use serde_json::{Value, json};
