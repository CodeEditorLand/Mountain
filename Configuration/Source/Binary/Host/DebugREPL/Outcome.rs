//! # LibraryMountain::Binary::Host::DebugREPL::Outcome: decode an eval result payload
//!
//! ## Contract
//!
//! - `Decode(<Payload>) -> Result<(Value, bool), String>`: reads the page's
//!   eval envelope `{ok: true, value?, undefined?}` -> `Ok((value, undefined))`
//!   (a missing `value` is `null`); any other payload -> `Err(error text)`
//!   using `payload.error` when present, else a fixed fallback sentence.
//! - `MUST` decode identically on both result transports: the localhost HTTP
//!   callback (`Http`) and the CSP-safe Tauri relay command (`ResultCommand`)
//!   both call this one function (mechanism: single implementation).
//!
//! ## Limits
//!
//! - Never panics on arbitrary JSON: non-object payloads and wrong types decode
//!   as an error string.
//! - Does not validate the id or look up the callback slot; the caller does.

/// Decodes an eval result envelope into `(value, undefined)` or an error text.
pub fn Decode(Payload:&Value) -> Result<(Value, bool), String> {

	match Payload.get("ok").and_then(Value::as_bool) {
		Some(true) => {
			Ok((
				Payload.get("value").cloned().unwrap_or(Value::Null),

				Payload
					.get("undefined")
					.and_then(Value::as_bool)
					.unwrap_or(false),
			))
		},

		_ => {
			Err(Payload
				.get("error")
				.and_then(Value::as_str)
				.unwrap_or("eval failed (the page posted no error text)")
				.to_string())
		},
	}
}

use serde_json::Value;
