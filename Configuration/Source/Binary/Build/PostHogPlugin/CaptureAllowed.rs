//! # Mountain::Binary::Build::PostHogPlugin::CaptureAllowed
//!
//! ## What this is
//!
//! Capture gate combining `debug_assertions` with the build-time `Capture`
//! master kill switch and the per-pipe `Enabled` toggle; cheap early-exit
//! consulted by every PostHog capture path. Distinct from
//! `.env.Land.Diagnostics`'s `Disable`, which kills polyfills/shims, not
//! telemetry.
//!
//! ## What it refuses
//!
//! - Any capture in release builds or when `Capture`/`Enabled` is
//!   `false`/`0`/`off`.

use crate::Binary::Build::PostHogPlugin::Constants;

pub fn Fn() -> bool {
	if !cfg!(debug_assertions) {
		return false;
	}

	if matches!(Constants::Capture::Const, "false" | "0" | "off") {
		return false;
	}

	!matches!(Constants::Enabled::Const, "false" | "0" | "off")
}
