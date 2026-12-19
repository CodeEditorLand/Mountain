//! # Mountain::IPC::DevLog::EmitOTLPSpan
//!
//! ## What this is
//!
//! Fire-and-forget OTLP span exporter: debug builds only, honouring the
//! `Capture` and `Otlp` toggles; the span itself is posted by the shared
//! `Console::Telemetry` exporter (service `land-editor-mountain`, scope
//! `land.mountain`).
//!
//! ## What it refuses
//!
//! - Release builds, disabled toggles: the span is dropped.

use crate::Binary::Build::PostHogPlugin::Constants;

pub fn Fn(Name:&str, StartNano:u64, EndNano:u64, Attributes:&[(&str, &str)]) {
	if !cfg!(debug_assertions) {
		return;
	}

	if matches!(Constants::Capture::Const, "false" | "0" | "off") {
		return;
	}

	if matches!(Constants::OTLP::Const, "false" | "0" | "off") {
		return;
	}

	Console::Telemetry::Span_Gated(
		Name,
		"mountain",
		StartNano,
		EndNano,
		Attributes,
		None,
		true,
	);
}
