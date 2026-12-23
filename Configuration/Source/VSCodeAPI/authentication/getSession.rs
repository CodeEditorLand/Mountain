//! # VSCodeAPI::authentication::getSession: the authentication.getSession tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/authentication/getSession`.
//! - `SURFACE`: `VSCodeAPI/authentication/getSession`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   Cocoon ExtHostAuthentication getSession proxy instruction.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication.rs:
//! 67-96.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/authentication/getSession";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/authentication/getSession";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication.rs:67 Authentication.GetSession arm",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication.rs:75 ProxyCocoon ExtHostAuthentication getSession with 5000 ms timeout",
];

/// The provider symbol the proxy instruction targets.
pub const PROVIDER:&str = "Cocoon";

/// The Vine target that owns the extension host.
pub const TARGET:&str = "ExtHostAuthentication";

/// The Cocoon method invoked.
pub const METHOD:&str = "getSession";

/// The proxy timeout in milliseconds.
pub const TIMEOUT_MS:u64 = 5_000;

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (ProviderID, Scopes, Options) = match &Parsed {
		Value::Array(Items) => {
			(
				Items.first().cloned().unwrap_or(Value::Null),
				Items.get(1).cloned().unwrap_or_else(|| json!([])),
				Items.get(2).cloned().unwrap_or_else(|| json!({})),
			)
		},

		Value::Object(Map) => {
			(
				Map.get("providerId")
					.or_else(|| Map.get("providerID"))
					.cloned()
					.unwrap_or(Value::Null),
				Map.get("scopes").cloned().unwrap_or_else(|| json!([])),
				Map.get("options").cloned().unwrap_or_else(|| json!({})),
			)
		},

		_ => (Value::Null, json!([]), json!({})),
	};

	Ok(json!({
		"method":METHOD,
		"params":[ProviderID, Scopes, Options],
		"provider":PROVIDER,
		"target":TARGET,
		"timeoutMs":TIMEOUT_MS,
		"via":"Vine",
	})
	.to_string())
}

/// Tile implementation of the generated `Surface` contract.
#[cfg(feature = "Water_Generated")]
pub struct Tile;

#[cfg(feature = "Water_Generated")]
impl crate::Generated::Index::Contract::Surface for Tile {
	const TILE:&'static str = self::TILE;

	const SURFACE:&'static str = self::SURFACE;

	fn Handle(&self, Args:&str) -> Result<String, String> { Resolve(Args) }
}
