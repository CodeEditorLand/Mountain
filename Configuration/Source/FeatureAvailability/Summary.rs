//! # LibraryMountain::FeatureAvailability::Summary: post-ready summary and warnings
//!
//! ## Contract
//!
//! - `Fn()` logs one `[LandFix:Feature]` summary line naming the selected
//!   profile, base, flavor, reactor flag, selection source, feature/enabled/
//!   reactor/degraded/unavailable/capability/warning counts, then one
//!   `[LandFix:Feature] warning: <text>` line per report warning.
//! - Emits one `mountain:feature:availability` OTel event carrying the profile,
//!   base, flavor, reactor flag and counts when `Telemetry` and debug
//!   assertions are both on.
//!
//! ## Limits
//!
//! - Logging and telemetry only: never fails boot and never changes feature
//!   selection. Called once from `Binary::Main::Entry::Run::Fn` on the first
//!   `RunEvent::Ready`, after startup timing is logged and telemetry is
//!   initialized, so the report no longer runs in the boot prelude.

use super::Current;

/// Logs the feature availability summary and warnings once the app is ready.
pub fn Fn() {
	let Report = Current::Fn();

	dev_log!(
		"lifecycle",
		"[LandFix:Feature] schema={} profile={} base={} flavor={} reactor={} \
		 selected_by={} features={} enabled={} reactor_features={} degraded={} \
		 unavailable={} capabilities={} warnings={}",
		Report.Schema,
		Report.Profile,
		Report.Base,
		Report.Flavor,
		Report.Reactor,
		Report.SelectedBy,
		Report.Counts.Features,
		Report.Counts.Enabled,
		Report.Counts.Reactor,
		Report.Counts.Degraded,
		Report.Counts.Unavailable,
		Report.Counts.Capabilities,
		Report.Counts.Warnings,
	);

	for Warning in &Report.Warnings {
		dev_log!("lifecycle", "[LandFix:Feature] warning: {}", Warning);
	}

	#[cfg(all(feature = "Telemetry", debug_assertions))]
	{
		let Features = Report.Counts.Features.to_string();

		let Reactor = Report.Counts.Reactor.to_string();

		let Degraded = Report.Counts.Degraded.to_string();

		let Unavailable = Report.Counts.Unavailable.to_string();

		let Warnings = Report.Counts.Warnings.to_string();

		crate::Diagnostics::Emit::EmitEvent::Fn(
			"mountain:feature:availability",
			&[
				("feature.profile", Report.Profile.as_str()),
				("feature.base", Report.Base.as_str()),
				("feature.flavor", Report.Flavor.as_str()),
				(
					"feature.reactor",
					if Report.Reactor { "true" } else { "false" },
				),
				("feature.count", Features.as_str()),
				("feature.reactor_count", Reactor.as_str()),
				("feature.degraded_count", Degraded.as_str()),
				("feature.unavailable_count", Unavailable.as_str()),
				("feature.warning_count", Warnings.as_str()),
			],
		);
	}
}

use crate::dev_log;
