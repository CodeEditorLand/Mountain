//! # LibraryMountain::Diagnostics::Macro::OTelEvent: otel_event! macro

/// Emit a point-in-time OTLP event (zero-duration span); compiled out unless
/// `feature = "Telemetry"` and `debug_assertions` are both on (the runtime
/// emitter refuses release builds).
#[macro_export]
macro_rules! otel_event {
	($Name:expr, $Attrs:expr) => {{
		#[cfg(all(feature = "Telemetry", debug_assertions))]
		{
			$crate::Diagnostics::Emit::EmitEvent::Fn($Name, $Attrs);
		}
	}};

	($Name:expr) => {{
		#[cfg(all(feature = "Telemetry", debug_assertions))]
		{
			$crate::Diagnostics::Emit::EmitEvent::Fn($Name, &[]);
		}
	}};
}
