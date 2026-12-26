//! # LibraryMountain::Diagnostics::Gate::TelemetryEnabled: telemetry runtime gate

/// Runtime gate for `otel_span!` / `otel_event!`.
///
/// Requires the `Telemetry` feature, debug assertions, and a `Trace` value
/// that selects the span's tag (or `all`/`otel`/`telemetry`); an unset
/// `Trace` allows emission.
#[cfg(feature = "Telemetry")]
pub fn Fn(Name:&str) -> bool {

	if !cfg!(feature = "Telemetry") || !cfg!(debug_assertions) {
		return false;
	}

	super::TraceAllows::Fn(super::SpanTag::Fn(Name), true)

		|| super::TraceAllows::Fn(Name, false)
}
