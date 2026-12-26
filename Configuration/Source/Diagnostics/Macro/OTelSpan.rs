//! # LibraryMountain::Diagnostics::Macro::OTelSpan: otel_span! macro

/// Emit an OTLP span for a completed operation; compiled out unless
/// `feature = "Telemetry"`.
///
/// The three-argument form passes attributes; the two-argument form passes an
/// empty slice. Usage:
/// `otel_span!("mountain:tile:dispatch", Start, &[("tile.surface", Surface)]);`
#[macro_export]
macro_rules! otel_span {

	($Name:expr, $Start:expr, $Attrs:expr) => {{
		#[cfg(feature = "Telemetry")]
		{
			$crate::Diagnostics::Emit::EmitSpan::Fn($Name, $Start, $Attrs);
		}
	}};

	($Name:expr, $Start:expr) => {{
		#[cfg(feature = "Telemetry")]
		{
			$crate::Diagnostics::Emit::EmitSpan::Fn($Name, $Start, &[]);
		}
	}};
}
