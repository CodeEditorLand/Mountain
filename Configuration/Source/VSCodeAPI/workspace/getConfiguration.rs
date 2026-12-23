//! # VSCodeAPI::workspace::getConfiguration: the workspace.getConfiguration tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/workspace/getConfiguration`.
//! - `SURFACE`: `VSCodeAPI/workspace/getConfiguration`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses JSON call arguments
//!   (`[key]`, `{"key": key}` or `{"0": key}`) and returns the read instruction
//!   `{"provider":"Configuration:GetConfigurationValue","key":key,"overrides":
//!   {}}`; an absent or `null` key returns the whole-configuration read
//!   (`"key":null`), matching the recorded observation `[] -> {}` for
//!   `workspace.getConfiguration()` with no section.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses a non-string key with `Configuration key must be a string` and
//!   non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not call the configuration provider; the
//!   caller owns `RunTime.Environment` and performs the read.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/IPC/WindServiceHandlers/Configuration/Get.rs:39-68`
//! (`Fn`, slot-0 key read through the `VSCodeAPI` tile and
//! `Configuration::Provider::Trait`) and routed at
//! `Configuration/Source/IPC/WindServiceHandlers/Configuration/Router.rs:81-94`
//! plus `Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs:3425`.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/workspace/getConfiguration";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/workspace/getConfiguration";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 3] = [
	"Configuration/Source/IPC/WindServiceHandlers/Configuration/Get.rs:39 Fn reads slot-0 key via the getConfiguration tile and Configuration::Provider::Trait",
	"Configuration/Source/IPC/WindServiceHandlers/Configuration/Router.rs:81 route(Configuration_Get|Configuration_Get_Value|Configuration_Lookup)",
	"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs:3425 command.starts_with(\"configuration:\") routes through Configuration::Router::route",
];

/// The provider symbol the read instruction targets.
pub const PROVIDER:&str = "Configuration:GetConfigurationValue";

/// Extracts the key argument from JSON call arguments.
fn Key_Of(Args:&Value) -> Option<&Value> {
	match Args {
		Value::Array(Items) => Items.first(),

		Value::Object(Map) => Map.get("key").or_else(|| Map.get("0")),

		_ => None,
	}
}

/// The pure configuration-read instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args` and `Configuration key must be a
/// string` when a key is supplied but is not a string.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	match Key_Of(&Parsed) {
		None => Ok(
			json!({ "key":Value::Null, "overrides":{}, "provider":PROVIDER })
				.to_string(),
		),

		Some(Value::Null) => Ok(
			json!({ "key":Value::Null, "overrides":{}, "provider":PROVIDER })
				.to_string(),
		),

		Some(Value::String(Key)) => {
			Ok(json!({ "key":Key, "overrides":{}, "provider":PROVIDER })
				.to_string())
		},

		Some(_) => Err("Configuration key must be a string".to_string()),
	}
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
