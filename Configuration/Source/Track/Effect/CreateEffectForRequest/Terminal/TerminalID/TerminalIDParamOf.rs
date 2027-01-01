//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::TerminalID::TerminalIDParamOf: terminal id payload reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> u64`: reads the terminal id from a named
//!   `terminalId`/`id`/`handle` field or positional index `0`.
//!
//! ## Limits
//!
//! - Falls back to `0` when the id is missing or unparseable.

/// Reads the terminal id from a named `terminalId`/`id`/`handle` field or
/// positional index `0`.
pub(crate) fn Fn(Parameters:&Value) -> u64 {

	if let Some(Raw) = Parameters
		.get("terminalId")
		.or_else(|| Parameters.get("id"))
		.or_else(|| Parameters.get("handle"))

	{
		if let Some(ID) = TerminalIDOf(Raw) {
			return ID;
		}
	}

	Parameters.get(0).and_then(TerminalIDOf).unwrap_or(0)
}

use serde_json::Value;

use super::TerminalIDOf::Fn as TerminalIDOf;
