//! # LibraryMountain::Diagnostics::Macro::OTelEvent: otel_event! macro

/// Emit a point-in-time OTLP event (zero-duration span); compiled out unless
/// `feature = "Telemetry"`.
#[macro_export]
macro_rules! otel_event {

	($Name:expr, $Attrs:expr) => {{
		#[cfg(feature = "Telemetry")]
		{
			$crate::Diagnostics::Emit::EmitEvent::Fn($Name, $Attrs);
		}
	}};

	($Name:expr) => {{
		#[cfg(feature = "Telemetry")]
		{
			$crate::Diagnostics::Emit::EmitEvent::Fn($Name, &[]);
		}
	}};
}
