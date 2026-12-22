//! # VSCodeAPI::window::showWarningMessage: the window.showWarningMessage tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/window/showWarningMessage`.
//! - `SURFACE`: `VSCodeAPI/window/showWarningMessage`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses JSON call arguments
//!   (`[message, ...items]`, `{"message": message, "items": [...]}` or `{"0":
//!   message}`) and returns the warning instruction
//!   `{"provider":"UserInterface:ShowMessage","severity":"warning","message":
//!   message,"items":itemsOrNull,"success":true}`.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not call `Environment.ShowMessage` nor emit
//!   `sky://notification/show`; the caller owns the provider and the emit.
//! - A non-string message becomes the empty string, matching
//!   `UI::NotificationShow::ArgString`.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/RPC/CocoonService/Window/ShowWarningMessage.rs:26`
//! (`Fn` forwards `Request.message` and optional `Request.items` to
//! `Environment.ShowMessage(Severity::Warning, ...)` and returns
//! `success: true`), `Configuration/Source/RPC/CocoonService/GenericRequest/
//! Dispatcher.rs:251` (`showWarningMessage` route) and
//! `Configuration/Source/RPC/CocoonService/GenericRequest/WindowDialogs/
//! ShowMessage.rs:30` (shared message/items extraction).

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/window/showWarningMessage";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/window/showWarningMessage";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 3] = [
	"Configuration/Source/RPC/CocoonService/Window/ShowWarningMessage.rs:26 Fn forwards message+items to Environment.ShowMessage(Severity::Warning)",
	"Configuration/Source/RPC/CocoonService/GenericRequest/Dispatcher.rs:251 showWarningMessage route (Severity::Warning)",
	"Configuration/Source/RPC/CocoonService/GenericRequest/WindowDialogs/ShowMessage.rs:30 Fn extracts message/items and calls Environment.ShowMessage(Severity, Message, Item)",
];

/// The provider symbol the message instruction targets.
pub const PROVIDER:&str = "UserInterface:ShowMessage";

/// The severity forwarded to the provider.
pub const SEVERITY:&str = "warning";

/// Extracts `(message, items)` from JSON call arguments.
fn Parts_Of(Args:&Value) -> (String, Value) {
	match Args {
		Value::Array(Items) => {
			let Rest:Vec<Value> = Items.iter().skip(1).cloned().collect();

			(
				Items.first().and_then(Value::as_str).unwrap_or("").to_string(),
				if Rest.is_empty() { Value::Null } else { Value::Array(Rest) },
			)
		},

		Value::Object(Object) => {
			let Items = Object.get("items").cloned().unwrap_or(Value::Null);

			(
				Object
					.get("message")
					.or_else(|| Object.get("0"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Items,
			)
		},

		_ => (String::new(), Value::Null),
	}
}

/// The pure warning-message instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (Message, Items) = Parts_Of(&Parsed);

	Ok(json!({
		"items":Items,
		"message":Message,
		"provider":PROVIDER,
		"severity":SEVERITY,
		"success":true,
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
