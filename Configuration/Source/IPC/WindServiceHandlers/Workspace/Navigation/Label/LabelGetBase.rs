//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Navigation::Label::LabelGetBase: last URI segment
//!
//! ## Contract
//!
//! - `Fn(Vec<Value>) -> Result<Value, String>`: returns the last `/`-separated
//!   segment of the URI in slot 0 as a JSON string.
//! - Refuses `Fn` ... `Arguments` ... when slot 0 is missing or not a string:
//!   `Err("label:getBase requires uri")` (mechanism: `Option::ok_or` on
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not strip `file://` or decode percent escapes; a trailing `/` yields
//!   an empty string.

/// Returns the last `/`-separated segment of the URI in slot 0.
///
/// # Errors
///
/// Returns `Err` when the first argument is missing or not a string.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let URI = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("label:getBase requires uri".to_string())?;

	let Base = URI.split('/').next_back().unwrap_or(URI);

	Ok(Value::String(Base.to_owned()))
}

use serde_json::Value;
