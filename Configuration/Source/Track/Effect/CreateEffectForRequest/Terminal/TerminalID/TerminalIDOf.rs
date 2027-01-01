//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::TerminalID::TerminalIDOf: raw terminal id parser
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<u64>`: parses a terminal id from a number or a
//!   `terminal:<id>` / `<prefix>:<id>` string; anything unparsable is `None`.
//!
//! ## Limits
//!
//! - Does not reject a missing or malformed id; callers fall back to `0`.

/// Parses a terminal id from a number or a `terminal:<id>` / `<prefix>:<id>`
/// string; anything unparsable is `None`.
pub(crate) fn Fn(Raw:&Value) -> Option<u64> {

	match Raw {
		Value::Number(Number) => Number.as_u64(),

		Value::String(Text) => {
			Text.rsplit(':').next().unwrap_or(Text.as_str()).parse::<u64>().ok()
		},

		_ => None,
	}
}

use serde_json::Value;
