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

	let Body = &Report.Body;

	let Counts = &Body.Counts.Body;

	dev_log!(
		"lifecycle",

		"[LandFix:Feature] schema={} profile={} base={} flavor={} reactor={} \
		 selected_by={} features={} enabled={} reactor_features={} degraded={} \
		 unavailable={} capabilities={} warnings={}",
		Body.Schema,

		Body.Profile,

		Body.Base,

		Body.Flavor,

		Body.Reactor,

		Body.SelectedBy,

		Counts.Features.Value(),

		Counts.Enabled.Value(),

		Counts.Reactor.Value(),

		Counts.Degraded.Value(),

		Counts.Unavailable.Value(),

		Counts.Capabilities.Value(),

		Counts.Warnings.Value(),
	);

	for Warning in &Body.Warnings {
		dev_log!("lifecycle", "[LandFix:Feature] warning: {}", Warning);
	}

	#[cfg(all(feature = "Telemetry", debug_assertions))]
	{
		let Features = Counts.Features.Value().to_string();

		let Reactor = Counts.Reactor.Value().to_string();

		let Degraded = Counts.Degraded.Value().to_string();

		let Unavailable = Counts.Unavailable.Value().to_string();

		let Warnings = Counts.Warnings.Value().to_string();

		crate::Diagnostics::Emit::EmitEvent::Fn(
			"mountain:feature:availability",

			&[
				("feature.profile", Body.Profile.as_str()),

				("feature.base", Body.Base.as_str()),

				("feature.flavor", Body.Flavor.as_str()),

				(
					"feature.reactor",

					if Body.Reactor { "true" } else { "false" },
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
