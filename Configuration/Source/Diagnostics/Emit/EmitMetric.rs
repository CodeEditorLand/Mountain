//! # LibraryMountain::Diagnostics::Emit::EmitMetric: OTLP metric emission

/// Emit one OTLP sum data point through the host-neutral Console pipe.
#[cfg(feature = "Telemetry")]
pub fn Fn(
	Name:&str,

	Count:u64,

	Sum:f64,

	Attributes:&[(&str, &str)],
) {
	if Name.is_empty()
		|| !crate::Diagnostics::Gate::TelemetryEnabled::Fn(Name)
		|| !super::EmissionAllowed::Fn()
	{
		return;
	}

	Console::Telemetry::Emit::Metrics::Metric_Gated::Fn(
		Name,
		"mountain",
		Count,
		Sum,
		Attributes,
		true,
	);
}
