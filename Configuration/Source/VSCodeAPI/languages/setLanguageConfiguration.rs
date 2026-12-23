//! # VSCodeAPI::languages::setLanguageConfiguration: the languages.setLanguageConfiguration tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/languages/setLanguageConfiguration`.
//! - `SURFACE`: `VSCodeAPI/languages/setLanguageConfiguration`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   sky://language/configure event instruction with language and
//!   configuration.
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
//! 191-238.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/languages/setLanguageConfiguration";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/languages/setLanguageConfiguration";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 3] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Languages.rs:194 setLanguageConfiguration extracts languageId and configuration",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Languages.rs:227 emits sky://language/configure",
	"Configuration/Source/RPC/CocoonService/GenericNotification/SkyEmit/SetLanguageConfiguration.rs:24 emits sky://language/configure",
];

/// The relay event emitted for the configuration.
pub const EVENT:&str = "sky://language/configure";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (LanguageID, Configuration) = match &Parsed {
		Value::Object(Map) => {
			(
				Map.get("languageId")
					.or_else(|| Map.get("language"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Map.get("configuration").cloned().unwrap_or(Value::Null),
			)
		},

		Value::Array(Items) => {
			(
				Items.get(1).and_then(Value::as_str).unwrap_or("").to_string(),
				Items.get(2).cloned().unwrap_or(Value::Null),
			)
		},

		_ => (String::new(), Value::Null),
	};

	Ok(json!({
		"event":EVENT,
		"payload":{
			"configuration":Configuration,
			"language":LanguageID,
			"languageId":LanguageID,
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
