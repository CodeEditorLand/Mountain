//! # LibraryMountain::Diagnostics::Emit::EmitSpan: OTLP span emission

/// Emit one completed OTLP span only when `Name` resolves to a generated
/// `Common::Generated::TelemetrySchema::Event` row; unknown event names are
/// refused before the runtime and build gates run.
#[cfg(feature = "Telemetry")]
pub fn Checked(Name:&str, StartNano:u64, Attributes:&[(&str, &str)]) {

	if Common::Generated::TelemetrySchema::Event::Resolve(Name).is_none() {
		return;
	}

	Fn(Name, StartNano, Attributes);
}

/// Emit one completed OTLP span through the host-neutral Console pipe.
#[cfg(feature = "Telemetry")]
pub fn Fn(Name:&str, StartNano:u64, Attributes:&[(&str, &str)]) {

	if !crate::Diagnostics::Gate::TelemetryEnabled::Fn(Name)

		|| !super::EmissionAllowed::Fn()

	{
		return;
	}

	Console::Telemetry::Emit::Traces::Span_Gated::Fn(
		Name,

		"mountain",

		StartNano,

		DevLogNowNano::Fn(),

		Attributes,

		None,

		true,
	);
}

#[cfg(feature = "Telemetry")]
use crate::IPC::DevLog::NowNano as DevLogNowNano;
