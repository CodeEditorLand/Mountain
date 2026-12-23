//! # VSCodeAPI::authentication::getAccounts: the authentication.getAccounts tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/authentication/getAccounts`.
//! - `SURFACE`: `VSCodeAPI/authentication/getAccounts`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   Cocoon ExtHostAuthentication getAccounts proxy instruction.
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
//! 98-121.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/authentication/getAccounts";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/authentication/getAccounts";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication.rs:98 Authentication.GetAccounts arm",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication.rs:102 ProxyCocoon ExtHostAuthentication getAccounts with 5000 ms timeout",
];

/// The provider symbol the proxy instruction targets.
pub const PROVIDER:&str = "Cocoon";

/// The Vine target that owns the extension host.
pub const TARGET:&str = "ExtHostAuthentication";

/// The Cocoon method invoked.
pub const METHOD:&str = "getAccounts";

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

	let ProviderID = match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		Value::Object(Map) => {
			Map.get("providerId")
				.or_else(|| Map.get("providerID"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	};

	Ok(json!({
		"method":METHOD,
		"params":[ProviderID],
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
