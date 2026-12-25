//! # LibraryMountain::Binary::Main::Entry::Boot: Mountain process entry point
//!
//! ## Contract
//!
//! - `Fn()`: boot sequence: single-instance claim/forward, env/keyring/dev-log
//!   setup, panic hook, Tokio runtime, CLI query/parse, state and workspace
//!   seeding, Echo scheduler, port/log level, Tauri builder, Setup::Fn, then
//!   the event loop.
//! - MUST install the panic hook before building the Tokio runtime.
//! - MUST run Host::SingleInstance::Startup::Claim::Fn before Parse::Run::Fn.
//!
//! ## Limits
//!
//! - Does not return an exit code.

/// The main function that orchestrates the application lifecycle.
///
/// Boot sequence: single-instance claim/forward, shell env probe, keyring
/// init, dev-log sink, `.env.Land` load, tier/profile log, panic hook, Tokio
/// runtime, CLI query/parse (with file/URI deep-link targets split out), state
/// and workspace seeding, Echo scheduler, port and log-level selection, Tauri
/// builder with plugins/URI schemes/invoke handler, `AppLifecycleSetup`, and
/// the event loop with startup timing and graceful shutdown.
pub fn Fn() {
	// Record the wall-clock start time (ms since UNIX epoch) for boot
	// duration tracking. Stored before any other work so the measurement
	// covers the full startup path including keyring init and env loading.
	{
		super::StartupTime::Const.store(
			std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|D| D.as_millis() as u64)
				.unwrap_or(0),
			Ordering::Relaxed,
		);
	}

	// Single-instance gate: claim the per-user lockfile as primary, or hand
	// the raw argv to the running primary and exit cleanly before any runtime,
	// keyring or logging setup. `Bypass` (CLI query flags, explicit opt-out or
	// an unavailable lockfile) continues normal boot.
	let _InstanceGuard = match crate::Binary::Host::SingleInstance::Startup::Claim::Fn() {
		crate::Binary::Host::SingleInstance::Startup::ClaimOutcome::Enum::Primary(
			LockGuard,
		) => Some(LockGuard),

		crate::Binary::Host::SingleInstance::Startup::ClaimOutcome::Enum::Secondary => {
			return;
		},

		crate::Binary::Host::SingleInstance::Startup::ClaimOutcome::Enum::Bypass => None,
	};

	let Some(Boot) = super::Parse::Run::Fn() else {
		return;
	};

	let Runtime = Boot.Runtime;

	Runtime.block_on(async move {
		let Some(Prepared) =
			super::State::Prepare::Fn(Boot.InitialFolders, Boot.Route).await
		else {
			return;
		};

		let SchedulerForRun = Prepared.Scheduler.clone();

		let Some(App) = super::Window::Build::Fn(Prepared) else {
			return;
		};

		super::Run::Fn(App, SchedulerForRun);
	});
}

use std::sync::atomic::Ordering;
