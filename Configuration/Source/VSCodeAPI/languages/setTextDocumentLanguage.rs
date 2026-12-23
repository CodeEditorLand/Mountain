//! # VSCodeAPI::languages::setTextDocumentLanguage: the languages.setTextDocumentLanguage tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/languages/setTextDocumentLanguage`.
//! - `SURFACE`: `VSCodeAPI/languages/setTextDocumentLanguage`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   sky://languages/setDocumentLanguage event instruction with uri and
//!   languageId.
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
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Languages.rs:
//! 240-261.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/languages/setTextDocumentLanguage";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/languages/setTextDocumentLanguage";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Languages.rs:241 changeLanguage reads the resource and languageId",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Languages.rs:252 emits sky://languages/setDocumentLanguage",
];

/// The relay event emitted for the document language.
pub const EVENT:&str = "sky://languages/setDocumentLanguage";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (URI, LanguageID) = match &Parsed {
		Value::Array(Items) => {
			(
				Items.first().cloned().unwrap_or(Value::Null),
				Items.get(1).and_then(Value::as_str).unwrap_or("").to_string(),
			)
		},

		Value::Object(Map) => {
			(
				Map.get("uri").cloned().unwrap_or(Value::Null),
				Map.get("languageId")
					.or_else(|| Map.get("language"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			)
		},

		_ => (Value::Null, String::new()),
	};

	Ok(json!({
		"event":EVENT,
		"payload":{
			"languageId":LanguageID,
			"uri":URI,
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
