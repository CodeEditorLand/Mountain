//! # LibraryMountain::Diagnostics::Macro::OTelEvent: otel_event! macro

/// Emit a point-in-time OTLP event (zero-duration span); compiled out unless
/// `feature = "Telemetry"` and `debug_assertions` are both on (the runtime
/// emitter refuses release builds). The name is validated against the
/// generated `Common::Generated::TelemetrySchema::Event` table before
/// emission, so an unknown event is refused.
#[macro_export]
macro_rules! otel_event {

	($Name:expr, $Attrs:expr) => {{
		#[cfg(all(feature = "Telemetry", debug_assertions))]
		{
			$crate::Diagnostics::Emit::EmitEvent::Checked($Name, $Attrs);
		}
	}};

	($Name:expr) => {{
		#[cfg(all(feature = "Telemetry", debug_assertions))]
		{
			$crate::Diagnostics::Emit::EmitEvent::Checked($Name, &[]);
		}
	}};
}
