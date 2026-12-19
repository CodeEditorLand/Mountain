//! # Mountain::Binary::Build::PostHogPlugin::CaptureAllowed: capture gate
//!
//! ## Contract
//!
//! - `Fn() -> bool`: returns `true` only when `debug_assertions` is enabled
//!   and neither `Constants::Capture::Const` nor `Constants::Enabled::Const`
//!   is `"false"`, `"0"` or `"off"`.
//! - Refuses capture in release builds or when either kill switch is
//!   `false`/`0`/`off` (mechanism: early `if` return and `matches!`).
//!
//! ## Limits
//!
//! - Matches only the exact strings `"false"`, `"0"` and `"off"`; other
//!   spellings are treated as enabled.
//! - Distinct from `.env.Land.Diagnostics`'s `Disable`, which controls
//!   polyfills and shims rather than telemetry.

use crate::Binary::Build::PostHogPlugin::Constants;

/// Returns whether PostHog capture is enabled for this build and configuration.
pub fn Fn() -> bool {
	if !cfg!(debug_assertions) {
		return false;
	}

	if matches!(Constants::Capture::Const, "false" | "0" | "off") {
		return false;
	}

	!matches!(Constants::Enabled::Const, "false" | "0" | "off")
}
