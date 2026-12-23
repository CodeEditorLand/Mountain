//! # CreateEffectForRequest::MainThread::Utilities: shared MainThread family helpers
//!
//! ## Contract
//!
//! - `KeyText(&Value) -> String`: reads a handle-ish value (string, number,
//!   boolean or `{ external/value/path/fsPath/id/handle/sessionResource/
//!   resource }`) into its string form; the union of the fallbacks the chat,
//!   language-model, notebook, testing and service families used to carry
//!   separately.
//! - `KeyAt(&Value, usize) -> String`: reads the positional argument at `Index`
//!   as text through `KeyText`.
//! - `ValueAt(&Value, usize) -> Value`: reads the positional argument at
//!   `Index` as an owned value (`null` when absent).
//! - `NowMillis() -> u64`: current wall-clock time in milliseconds since the
//!   Unix epoch.
//! - `HandleValue(&str) -> Value`: converts a stored provider handle key into
//!   the numeric handle the vanilla ext-host maps expect, keeping the raw text
//!   for non-numeric keys.
//! - `ReverseRequest(&Arc<ApplicationRunTime>, &str, Value, u64) ->
//!   Result<Value, String>`: sends one `cocoon-main` reverse request with a raw
//!   ext-host method name and formats a transport failure as `<Method>:
//!   <error>`.
//!
//! ## Limits
//!
//! - The helpers are pure formatting/transport shims; they hold no state and
//!   never log or persist values.
//! - `KeyText` is intentionally a superset of the former per-family readers: a
//!   value carrying only `fsPath`, `sessionResource` or `resource` now yields
//!   that fallback instead of an empty string.
//! - `ReverseRequest` is the non-cancellable form used by the language-model
//!   and notebook families; the cancellable variant stays with the
//!   language-model settings-search flow.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Reads a handle-ish value (string, number, boolean or an object carrying one
/// of the known key fields) into its string form.
pub fn KeyText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("id"))
				.or_else(|| Object.get("handle"))
				.or_else(|| Object.get("sessionResource"))
				.or_else(|| Object.get("resource"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads the positional argument at `Index` as text.
pub fn KeyAt(Parameters:&Value, Index:usize) -> String {
	KeyText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

/// Reads the positional argument at `Index` as an owned value.
pub fn ValueAt(Parameters:&Value, Index:usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

/// Current wall-clock time in milliseconds since the Unix epoch.
pub fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Converts an ext-host registry key to the numeric handle the vanilla RPC
/// expects, keeping the raw text for non-numeric keys.
pub fn HandleValue(Text:&str) -> Value {
	match Text.parse::<u64>() {
		Ok(Number) => json!(Number),

		Err(_) => json!(Text),
	}
}

/// Sends one reverse request to the extension host with a raw ext-host method
/// name (`ExtHostEmbeddings$provideEmbeddings`, ...) and returns its reply.
pub async fn ReverseRequest(
	run_time:&Arc<ApplicationRunTime>,

	Method:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, String> {
	let _ = run_time;

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		Method.to_string(),
		Parameters,
		Timeout,
	)
	.await
	.map_err(|Error| format!("{}: {:?}", Method, Error))
}
