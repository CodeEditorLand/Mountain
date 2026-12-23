//! # VSCodeAPI::window::createTreeView: the window.createTreeView tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/window/createTreeView`.
//! - `SURFACE`: `VSCodeAPI/window/createTreeView`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   sky://tree-view/create event instruction with viewId and options.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not register the view nor emit; the caller
//!   owns `RunTime.Environment` and performs both.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/Environment/TreeViewProvider/Registration.rs:46-112`
//! (`RegisterTreeDataProvider` inserts the view and emits `TreeViewCreate`).

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/window/createTreeView";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/window/createTreeView";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Environment/TreeViewProvider/Registration.rs:46 RegisterTreeDataProvider inserts the view state",
	"Configuration/Source/Environment/TreeViewProvider/Registration.rs:100 emits TreeViewCreate with options and viewId",
];

/// The relay event emitted for the view.
pub const EVENT:&str = "sky://tree-view/create";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (ViewID, Options) = match &Parsed {
		Value::Array(Items) => {
			(
				Items.first().cloned().unwrap_or(Value::Null),
				Items.get(1).cloned().unwrap_or(Value::Null),
			)
		},

		Value::Object(Map) => {
			(
				Map.get("viewId").cloned().unwrap_or(Value::Null),
				Map.get("options").cloned().unwrap_or(Value::Null),
			)
		},

		_ => (Value::Null, Value::Null),
	};

	Ok(json!({
		"event":EVENT,
		"payload":{
			"options":Options,
			"viewId":ViewID,
		},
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
