//! # VSCodeAPI::workspace::applyEdit: the workspace.applyEdit tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/workspace/applyEdit`.
//! - `SURFACE`: `VSCodeAPI/workspace/applyEdit`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Relay(Args) -> Result<String, String>`: parses JSON call arguments
//!   (`{"uri": uri, "edits": [...]}`, `[{"uri": uri, "edits": [...]}]` or
//!   `[uri, edits]`) and returns the relay instruction
//!   `{"event":"sky://editor/applyEdits","payload":{"edits":edits,"uri":uri}}`;
//!   a missing URI becomes `""` and a missing edit list becomes `[]`.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Relay`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not emit the Tauri event; the caller owns the
//!   `AppHandle` and performs the emit.
//! - Does not convert a `WorkspaceEdit` DTO into per-URI edits; the caller
//!   supplies the already-normalized `{uri, edits}` shape the Cocoon handlers
//!   accept.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/RPC/CocoonService/Workspace/ApplyEdit.rs:72`
//! (`Fn` emits `sky://editor/applyEdits` with `{edits, uri}` and returns
//! `success: true`), `Configuration/Source/RPC/CocoonService/GenericRequest/
//! WindowDialogs/ApplyEdit.rs:39` (same emit for the generic `applyEdit`
//! route) and `Configuration/Source/Track/Effect/CreateEffectForRequest/
//! Workspace.rs:99` (`sky://workspace/applyEdit` round-trip for the bare
//! `applyEdit` method).

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/workspace/applyEdit";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/workspace/applyEdit";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 3] = [
	"Configuration/Source/RPC/CocoonService/Workspace/ApplyEdit.rs:72 Fn emits sky://editor/applyEdits with {edits, uri}",
	"Configuration/Source/RPC/CocoonService/GenericRequest/WindowDialogs/ApplyEdit.rs:39 Fn emits sky://editor/applyEdits with {edits, uri}",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs:99 applyEdit round-trips through sky://workspace/applyEdit",
];

/// The relay event emitted for one apply-edit call.
pub const EVENT:&str = "sky://editor/applyEdits";

/// Extracts a URI string from a string or nested URI object.
fn Uri_Of(Value_:Option<&Value>) -> Option<String> {
	match Value_? {
		Value::String(Text) => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("value")
				.or_else(|| Object.get("external"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Extracts `(uri, edits)` from JSON call arguments.
fn Parts_Of(Args:&Value) -> (String, Value) {
	match Args {
		Value::Array(Items) => {
			match Items.first() {
				Some(Value::Object(Object)) => {
					(
						Uri_Of(Object.get("uri")).unwrap_or_default(),
						Object
							.get("edits")
							.cloned()
							.unwrap_or_else(|| json!([])),
					)
				},

				Some(Value::String(URI)) => {
					(
						URI.clone(),
						Items.get(1).cloned().unwrap_or_else(|| json!([])),
					)
				},

				_ => (String::new(), json!([])),
			}
		},

		Value::Object(Object) => {
			(
				Uri_Of(Object.get("uri")).unwrap_or_default(),
				Object.get("edits").cloned().unwrap_or_else(|| json!([])),
			)
		},

		_ => (String::new(), json!([])),
	}
}

/// The pure apply-edit relay decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:<message>` when `Args` is not valid JSON.
pub fn Relay(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (URI, Edits) = Parts_Of(&Parsed);

	Ok(json!({
		"event":EVENT,
		"payload":{ "edits":Edits, "uri":URI },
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
