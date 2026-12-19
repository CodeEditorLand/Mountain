//! # Mountain::IPC::WindServiceHandlers::NativeHost::GetWebSocketConfig: WebSocket endpoints
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: returns `{ "port", "secret",
//!   "mountainPort", "mountainSecret" }`; `port` and `secret` come from
//!   `CocoonManagement::{WSPort, WSSecretHex}`, `mountainPort` is
//!   `MountainWebSocketPort` parsed as `u16`, and `mountainSecret` is
//!   `MountainWebSocketSecret`.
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

use serde_json::{Value, json};

/// Returns the Cocoon and Mountain WebSocket port/secret pairs.
pub async fn Fn() -> Result<Value, String> {
	use crate::ProcessManagement::CocoonManagement::{WSPort, WSSecretHex};

	let MountainPort = std::env::var("MountainWebSocketPort")
		.ok()
		.and_then(|P| P.parse::<u16>().ok())
		.unwrap_or(0);

	let MountainSecret =
		M!(std::env::var("MountainWebSocketSecret").ok() |> Default);

	Ok(json!({
		"mountainPort": MountainPort,
		"mountainSecret": MountainSecret,
		"port": WSPort(),
		"secret": WSSecretHex(),
	}))
}
