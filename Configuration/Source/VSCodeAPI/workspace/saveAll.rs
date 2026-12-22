//! # VSCodeAPI::workspace::saveAll: the workspace.saveAll tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/workspace/saveAll`.
//! - `SURFACE`: `VSCodeAPI/workspace/saveAll`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Relay(Args) -> Result<String, String>`: parses JSON call arguments
//!   (`[includeUntitled]`, `{"includeUntitled": bool}` or `{"0": bool}`) and
//!   returns the relay instruction
//!   `{"event":"sky://editor/saveAll","payload":{"includeUntitled":bool}}`; a
//!   missing or non-boolean flag becomes `false`.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Relay`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not emit the Tauri event; the caller owns the
//!   `AppHandle` and performs the emit.
//! - Does not wait for documents to be written; delivery only.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/RPC/CocoonService/Workspace/SaveAll.rs:28`
//! (`Fn` emits `sky://editor/saveAll` with `{includeUntitled}` and returns
//! `success: true`), `Configuration/Source/RPC/CocoonService/GenericRequest/
//! WindowDialogs/SaveAll.rs:27` (same emit for the generic `saveAll` route)
//! and `Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs:
//! 405` (`saveAll` routes through `sky://workspace/saveAll`).

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/workspace/saveAll";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/workspace/saveAll";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 3] = [
	"Configuration/Source/RPC/CocoonService/Workspace/SaveAll.rs:28 Fn emits sky://editor/saveAll with {includeUntitled}",
	"Configuration/Source/RPC/CocoonService/GenericRequest/WindowDialogs/SaveAll.rs:27 Fn emits sky://editor/saveAll with {includeUntitled}",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs:405 saveAll routes through sky://workspace/saveAll",
];

/// The relay event emitted for one save-all call.
pub const EVENT:&str = "sky://editor/saveAll";

/// Extracts the include-untitled flag from JSON call arguments.
fn Include_Of(Args:&Value) -> bool {
	match Args {
		Value::Array(Items) => {
			Items.first().and_then(Value::as_bool).unwrap_or(false)
		},

		Value::Object(Object) => {
			Object
				.get("includeUntitled")
				.or_else(|| Object.get("0"))
				.and_then(Value::as_bool)
				.unwrap_or(false)
		},

		_ => false,
	}
}

/// The pure save-all relay decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:<message>` when `Args` is not valid JSON.
pub fn Relay(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let IncludeUntitled = Include_Of(&Parsed);

	Ok(json!({
		"event":EVENT,
		"payload":{ "includeUntitled":IncludeUntitled },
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

	fn Handle(&self, Args:&str) -> Result<String, String> { Relay(Args) }
}
