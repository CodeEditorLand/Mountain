//! Hydrate the running process's environment from the compile-baked
//! `Constants` so child processes spawned later (Cocoon Node, Sky
//! webview) see the same telemetry config Mountain itself was built
//! with - even when the user runs the bare binary without sourcing
//! `.env.Land.PostHog`.
//!
//! Idempotent: skips any var that's already set so a CI / dev-shell
//! override beats the build-time default. Mountain's
//! `ProcessManagement::CocoonManagement::LandEnvironmentAllowList` then
//! forwards each value into Cocoon via `Command.envs()`. Sky reads
//! the same values via `import.meta.env` substitution at Vite/Astro
//! build time.
//!
//! Release builds skip the hydration: `cfg!(debug_assertions)` is
//! `false`, so the body short-circuits and no telemetry env leaks
//! into a packaged production binary.

use crate::{Binary::Build::PostHogPlugin::Constants, dev_log};

pub fn Fn() {
	if !cfg!(debug_assertions) {
		return;
	}

	for (Key, Value) in [
		("Authorize", Constants::ApiKey::Const),
		("Beam", Constants::Host::Const),
		("Report", Constants::Enabled::Const),
		("Brand", Constants::Seed::Const),
		("Pipe", Constants::Endpoint::Const),
		("Emit", Constants::Otlp::Const),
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
		if Constants::ApiKey::Const.is_empty() { "<unset>" } else { "<set>" },
		Constants::Host::Const,
		Constants::Capture::Const,
		Constants::Otlp::Const,
	);
}
