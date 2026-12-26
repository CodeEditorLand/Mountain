//! # LibraryMountain::Diagnostics::Emit::EmissionAllowed: build-constant emission gate

/// Whether Mountain's build-time telemetry constants allow OTLP emission
/// (the same `Capture`/`OTLP` constants and debug-assertions rule
/// `IPC::DevLog::EmitOTLPSpan` applies; the pipe itself is neutral).
#[cfg(feature = "Telemetry")]
pub(super) fn Fn() -> bool {

	if !cfg!(debug_assertions) {
		return false;
	}

	if matches!(Constants::Capture::Const, "false" | "0" | "off") {
		return false;
	}

	if matches!(Constants::OTLP::Const, "false" | "0" | "off") {
		return false;
	}

	true
}

#[cfg(feature = "Telemetry")]
use crate::Binary::Build::Support::Telemetry::Constants;
