//! # LibraryMountain::Diagnostics::Emit::EmitEvent: OTLP event emission

/// Emit one point-in-time event as a zero-duration OTLP span through the
/// host-neutral Console pipe.
#[cfg(feature = "Telemetry")]
pub fn Fn(Name:&str, Attributes:&[(&str, &str)]) {
	if !crate::Diagnostics::Gate::TelemetryEnabled::Fn(Name)
		|| !super::EmissionAllowed::Fn()
	{
		return;
	}

	Console::Telemetry::Emit::Events::Event_Gated::Fn(
		Name,
		"mountain",
		Attributes,
		true,
	);
}
