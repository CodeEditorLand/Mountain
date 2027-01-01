//! # LibraryMountain::Diagnostics::Gate::TraceAllows: Trace tag selection

/// Whether a `Trace` tag selects `Tag`.
///
/// `DefaultWhenUnset` is returned when `Trace` is unset or empty.
#[cfg(any(
	feature = "Debug",
	feature = "ResearchPreview",
	feature = "Telemetry"
))]
pub fn Fn(Tag: &str, DefaultWhenUnset: bool) -> bool {
	match Hosted::Environment::Read::String(
		Common::Probe::Diagnostics::Trace::Variable_Trace::Const,
	) {
		None => DefaultWhenUnset,

		Some(Value) => {
			let Trimmed = Value.trim();

			if Trimmed.is_empty() {
				return DefaultWhenUnset;
			}

			let Lower = Tag.to_lowercase();

			Trimmed.split(',').map(|Each| Each.trim().to_lowercase()).any(
				|Entry| {
					Entry == "all"
						|| Entry == "otel"
						|| Entry == "telemetry"
						|| Entry == Lower
						|| Lower.starts_with(&format!("{}:", Entry))
						|| Lower.starts_with(&format!("{}.", Entry))
				},
			)
		},
	}
}
