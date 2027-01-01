//! # LibraryMountain::Diagnostics::Macro::OTelSpan: otel_span! macro

/// Emit an OTLP span for a completed operation; compiled out unless
/// `feature = "Telemetry"` and `debug_assertions` are both on. The runtime
/// emitter refuses release builds, so gating the expansion too strips the
/// attribute expressions and call before codegen.
///
/// The three-argument form passes attributes; the two-argument form passes an
/// empty slice. The name is validated against the generated
/// `Common::Generated::TelemetrySchema::Event` table before emission, so an
/// unknown event is refused. Usage:
/// `otel_span!(Common::Generated::TelemetrySchema::Event::MountainTileDispatch.
/// ID(), Start,
/// &[(Common::Generated::TelemetrySchema::OTelAttributes::TileSurface,
/// Surface)]);`
#[macro_export]
macro_rules! otel_span {

	($Name:expr, $Start:expr, $Attrs:expr) => {{
		#[cfg(all(feature = "Telemetry", debug_assertions))]
		{
			$crate::Diagnostics::Emit::EmitSpan::Checked($Name, $Start, $Attrs);
		}
	}};

	($Name:expr, $Start:expr) => {{
		#[cfg(all(feature = "Telemetry", debug_assertions))]
		{
			$crate::Diagnostics::Emit::EmitSpan::Checked($Name, $Start, &[]);
		}
	}};
}
