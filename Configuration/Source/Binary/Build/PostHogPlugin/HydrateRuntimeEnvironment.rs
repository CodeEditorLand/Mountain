//! # Mountain::Binary::Build::PostHogPlugin::HydrateRuntimeEnvironment
//!
//! ## What this is
//!
//! Hydrates the process environment from the compile-baked `Constants`
//! (`Authorize`, `Beam`, `Report`, `Brand`, `Pipe`, `Emit`, `Capture`) so child
//! processes see the same telemetry config Mountain was built with; idempotent
//! because already-set vars win.
//!
//! ## What it refuses
//!
//! - Release builds (`cfg!(debug_assertions)` false): short-circuits so no
//!   telemetry env leaks into a packaged binary; empty constants skipped.

use crate::{Binary::Build::PostHogPlugin::Constants, dev_log};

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

		// SAFETY: set_var on a single-threaded boot path before any
		// other thread spawns. Mountain calls this from the early boot
		// section of Binary::Main::Entry::Fn before tokio / scheduler
		// init.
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
