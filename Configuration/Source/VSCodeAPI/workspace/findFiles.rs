//! # VSCodeAPI::workspace::findFiles: the workspace.findFiles tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/workspace/findFiles`.
//! - `SURFACE`: `VSCodeAPI/workspace/findFiles`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   Workspace:FindFiles instruction with pattern and options.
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
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Search.rs:67-148.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/workspace/findFiles";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/workspace/findFiles";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 3] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Search.rs:67 findFiles accepts object, array or bare pattern",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Search.rs:113 a null pattern returns an empty array",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Search.rs:132 delegates to FindFilesInWorkSpace",
];

/// The provider symbol the instruction targets.
pub const PROVIDER:&str = "Workspace:FindFiles";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (Pattern, Options) = match &Parsed {
		Value::Object(Map) => {
			(
				Map.get("pattern").cloned().unwrap_or(Value::Null),
				Map.get("options").cloned().unwrap_or(Value::Null),
			)
		},

		Value::Array(Items) => {
			(
				Items.first().cloned().unwrap_or(Value::Null),
				Items.get(1).cloned().unwrap_or(Value::Null),
			)
		},

		_ => (Parsed.clone(), Value::Null),
	};

	Ok(json!({
		"options":Options,
		"pattern":Pattern,
		"provider":PROVIDER,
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
