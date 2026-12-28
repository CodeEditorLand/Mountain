//! # LibraryMountain::Binary::Build::Support::Telemetry::HydrateRuntimeEnvironment: runtime env hydration
//!
//! ## Contract
//!
//! - `Fn()`: in debug builds, copies the non-empty baked constants (`Pipe`,
//!   `Emit`, `Capture`) into the process environment when the variable is not
//!   already set.
//! - Refuses release builds (mechanism: early `if !cfg!(debug_assertions)`
//!   return), empty constants and already-set variables (mechanism: `if`
//!   `continue` checks).
//!
//! ## Limits
//!
//! - Does not include `Trace` in the hydrated set.
//! - Does not synchronize environment access; caller MUST invoke it on the boot
//!   path before concurrent tasks read or write the environment.

/// Hydrates unset telemetry environment variables from baked constants in
/// debug builds.
pub fn Fn() {

	if !cfg!(debug_assertions) {
		return;
	}

	for (Key, Value) in [
		("Pipe", Constants::Endpoint::Const),

		("Emit", Constants::OTLP::Const),

		("Capture", Constants::Capture::Const),
	] {
		if Value.is_empty() {
			continue;
		}

		// Already-set values win; this hydration is a fallback for the
		// "user runs bare binary" path.
		if Hosted::Environment::Read::Os(Key).is_some() {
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

		"[Telemetry] Hydrated runtime env from baked Constants (Pipe={}, \
		 Capture={}, Emit={})",
		Constants::Endpoint::Const,

		Constants::Capture::Const,

		Constants::OTLP::Const,
	);
}

use crate::{Binary::Build::Support::Telemetry::Constants, dev_log};
