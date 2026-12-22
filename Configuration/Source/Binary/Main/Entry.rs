//! # LibraryMountain::Binary::Main::Entry: Mountain process entry point
//!
//! ## Contract
//!
//! - `Fn()`: boot sequence: single-instance claim/forward (before any
//!   environment, keyring, logging or runtime setup), env/keyring/dev-log
//!   setup, panic hook, Tokio runtime, CLI query/parse, state and workspace
//!   seeding, Echo scheduler, port/log level, Tauri builder with
//!   plugins/URI schemes/invoke handler, `AppLifecycleSetup`, then the event
//!   loop with startup timing and graceful shutdown.
//! - `MUST` install the panic hook before building the Tokio runtime.
//! - `MUST` run `SingleInstance::Startup::Claim` before `Parse::Fn`: a second
//!   launch forwards its argv to the primary and returns from `Fn` (exit 0)
//!   without initialising keyring, logging, the Tokio runtime or Tauri. The
//!   returned `Guard` is held for the whole boot so a normal return releases
//!   the lockfile; the shutdown exit funnel releases it before
//!   `std::process::exit`.
//! - Refuses fatal boot failures by logging and returning from `Fn` (mechanism:
//!   `match` on runtime build and `M!` on Tauri build).
//! - Schema index: declares the boot step leaves `Parse`, `Run`, `Setup`,
//!   `State` and `Window`; `Fn` delegates to them in order.
//!
//! ## Limits
//!
//! - Does not return an exit code; only CLI queries and `Shutdown::Exit::Fn`
//!   terminate the process.
//! - A `Secondary` claim is not an error: it returns from `Fn` so the process
//!   exits 0 after the primary acknowledged the forwarded argv.
//! - Does not call `StateBuild::Build`: it constructs
//!   `ApplicationState::default()` directly and seeds workspace folders from
//!   `CLIParse`.
//! - `Implementation detail:` `StartupTimeMilliseconds` and `TraceStep!` serve
//!   the boot leaves only.

use std::sync::atomic::{AtomicU64, Ordering};

/// Wall-clock milliseconds at the moment `Fn()` is entered. Set once at
/// startup; read when the first `RunEvent::Ready` fires to derive elapsed
/// boot time. `0` means "not yet set".
static StartupTimeMilliseconds:AtomicU64 = AtomicU64::new(0);

/// Logs a lifecycle checkpoint through `dev_log!`.
macro_rules! TraceStep {

	($($arg:tt)*) => {{

		dev_log!("lifecycle", $($arg)*);
	}};
}

/// Pre-runtime prelude, CLI verb parsing and route resolution.
pub mod Parse;

/// Tauri event loop, startup timing and graceful shutdown.
pub mod Run;

/// Tauri setup hook body: services, DNS, Mist WebSocket and lifecycle setup.
pub mod Setup;

/// Application state, workspace seeding, scheduler and localhost port.
pub mod State;

/// Tauri builder, URI scheme protocols, plugins and invoke handler.
pub mod Window;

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
		StartupTimeMilliseconds.store(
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
	let _InstanceGuard = match crate::Binary::SingleInstance::Startup::Claim() {
		crate::Binary::SingleInstance::Startup::ClaimOutcome::Primary(
			LockGuard,
		) => {
			Some(LockGuard)
		},

		crate::Binary::SingleInstance::Startup::ClaimOutcome::Secondary => {
			return;
		},

		crate::Binary::SingleInstance::Startup::ClaimOutcome::Bypass => None,
	};

	let Some(Boot) = Parse::Fn() else {
		return;
	};

	let Runtime = Boot.Runtime;

	Runtime.block_on(async move {
		let Some(Prepared) = State::Fn(Boot.InitialFolders, Boot.Route).await
		else {
			return;
		};

		let SchedulerForRun = Prepared.Scheduler.clone();

		let Some(App) = Window::Fn(Prepared) else {
			return;
		};

		Run::Fn(App, SchedulerForRun);
	});
}
