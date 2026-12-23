//! # VSCodeAPI::workspace::updateWorkspaceFolders: the workspace.updateWorkspaceFolders tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/workspace/updateWorkspaceFolders`.
//! - `SURFACE`: `VSCodeAPI/workspace/updateWorkspaceFolders`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   Workspace:UpdateWorkspaceFolders instruction with additions and removals.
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
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs:
//! 211-303.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/workspace/updateWorkspaceFolders";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/workspace/updateWorkspaceFolders";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs:211 updateWorkspaceFolders reads additions and removals",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs:295 UpdateWorkSpaceFoldersAndNotify replaces the folder list",
];

/// The provider symbol the instruction targets.
pub const PROVIDER:&str = "Workspace:UpdateWorkspaceFolders";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let Payload = match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		_ => Parsed.clone(),
	};

	let Additions = Payload.get("additions").cloned().unwrap_or(Value::Null);

	let Removals = Payload.get("removals").cloned().unwrap_or(Value::Null);

	Ok(json!({
		"additions":Additions,
		"provider":PROVIDER,
		"removals":Removals,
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
