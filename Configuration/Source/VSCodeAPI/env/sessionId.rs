//! # VSCodeAPI::env::sessionId: the env.sessionId tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/env/sessionId`.
//! - `SURFACE`: `VSCodeAPI/env/sessionId`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: validates Args as JSON and
//!   returns the Environment:GetValue read instruction for key sessionId.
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
//! Configuration/Source/ProcessManagement/InitializationData.rs:441,1134.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/env/sessionId";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/env/sessionId";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/ProcessManagement/InitializationData.rs:441 window configuration sets sessionId from SessionID()",
	"Configuration/Source/ProcessManagement/InitializationData.rs:1134 telemetryInfo.sessionId uses SessionID()",
];

/// The environment key read by the instruction.
pub const KEY:&str = "sessionId";

/// The provider symbol the read instruction targets.
pub const PROVIDER:&str = "Environment:GetValue";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let _Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({ "key":KEY, "provider":PROVIDER }).to_string())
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
