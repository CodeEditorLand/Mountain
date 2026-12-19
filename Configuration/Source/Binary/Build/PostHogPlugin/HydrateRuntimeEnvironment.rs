//! # Mountain::Binary::Build::PostHogPlugin::HydrateRuntimeEnvironment: runtime env hydration
//!
//! ## Contract
//!
//! - `Fn()`: in debug builds, copies the non-empty baked constants
//!   (`Authorize`, `Beam`, `Report`, `Brand`, `Pipe`, `Emit`, `Capture`) into
//!   the process environment when the variable is not already set.
//! - Refuses release builds (mechanism: early `if !cfg!(debug_assertions)`
//!   return), empty constants and already-set variables (mechanism: `if`
//!   `continue` checks).
//!
//! ## Limits
//!
//! - Does not include `Trace` in the hydrated set.
//! - Does not synchronize environment access; caller MUST invoke it on the boot
//!   path before concurrent tasks read or write the environment.
//! - Only logs whether `Authorize` is set; it does not validate values.

use crate::{Binary::Build::PostHogPlugin::Constants, dev_log};

/// Hydrates unset telemetry environment variables from baked constants in
/// debug builds.
pub fn Fn() {
	if !cfg!(debug_assertions) {
		return;
	}

	for (Key, Value) in [
		("Authorize", Constants::APIKey::Const),
		("Beam", Constants::Host::Const),
		("Report", Constants::Enabled::Const),
		("Brand", Constants::Seed::Const),
		("Pipe", Constants::Endpoint::Const),
		("Emit", Constants::OTLP::Const),
		("Capture", Constants::Capture::Const),
	] {
		if Value.is_empty() {
			continue;
		}

		// Already-set values win; this hydration is a fallback for the
		// "user runs bare binary" path.
		if std::env::var_os(Key).is_some() {
			continue;
		}

		// SAFETY: called synchronously during boot inside `Runtime.block_on`
		// before any task is spawned or reads the environment; the runtime
		// exists, so this relies on boot ordering rather than a single-thread
		// guarantee.
		unsafe { std::env::set_var(Key, Value) };
	}

	dev_log!(
		"lifecycle",
		"[PostHog] Hydrated runtime env from baked Constants (Authorize={}, \
		 Beam={}, Capture={}, Emit={})",
		if Constants::APIKey::Const.is_empty() { "<unset>" } else { "<set>" },
		Constants::Host::Const,
		Constants::Capture::Const,
		Constants::OTLP::Const,
	);
}
