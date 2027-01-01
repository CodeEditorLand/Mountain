//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Finish: effect outcome span
//!
//! ## Contract
//!
//! - `Fn(&str, u64, Result<MappedEffect, String>) -> Result<MappedEffect,
//!   String>`: records the `mountain:track:effect` span for one outcome and
//!   passes the outcome through; the span compiles out when `Telemetry` is off.
//!
//! ## Limits
//!
//! - Does not change the outcome; it only observes method and start time.

/// Record the `mountain:track:effect` span for one outcome and pass the
/// outcome through; the span compiles out when `Telemetry` is off.
#[inline]
pub(super) fn Fn(
	MethodName: &str,

	Start: u64,

	Outcome: Result<MappedEffect, String>,
) -> Result<MappedEffect, String> {
	let _ = (MethodName, Start);

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::MountainTrackEffect.ID(),

		Start,

		&[
			(Common::Generated::TelemetrySchema::OTelAttributes::TrackMethod, MethodName),

			(Common::Generated::TelemetrySchema::OTelAttributes::TrackOutcome, if Outcome.is_ok() { "ok" } else { "err" }),
		]
	);

	Outcome
}

use crate::Track::Effect::MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect;
