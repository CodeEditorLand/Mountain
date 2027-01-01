//! # LibraryMountain::IPC::DevLog::EmitOTLPSpan: gated OTLP span emission
//!
//! ## Contract
//!
//! - `Fn(Name, StartNano, EndNano, Attributes)`: posts a span through
//!   `Console::Telemetry::Span_Gated` with service `"mountain"` when debug
//!   assertions are on and both `Constants::Capture` and `Constants::OTLP` are
//!   not `"false"`, `"0"` or `"off"`.
//! - Refuses to emit in release builds (mechanism: `!cfg!(debug_assertions)`
//!   early return).
//! - Refuses to emit when capture or OTLP is disabled (mechanism: `matches!`
//!   early returns).
//!
//! ## Limits
//!
//! - Fire-and-forget: no span handle or delivery result is returned, and
//!   exporter failures are not observed here.
//! - Does not check `Trace` tags; only `Capture`, `OTLP` and `debug_assertions`
//!   gate it.

/// Emit one completed span if capture, OTLP and debug assertions allow it.
pub fn Fn(
	Name: &str,

	StartNano: u64,

	EndNano: u64,

	Attributes: &[(&str, &str)],
) {
	if !cfg!(debug_assertions) {
		return;
	}

	if matches!(Constants::Capture::Const, "false" | "0" | "off") {
		return;
	}

	if matches!(Constants::OTLP::Const, "false" | "0" | "off") {
		return;
	}

	Console::Telemetry::Emit::Traces::Span_Gated::Fn(
		Name, "mountain", StartNano, EndNano, Attributes, None, true,
	);
}

use crate::Binary::Build::Support::Telemetry::Constants;
