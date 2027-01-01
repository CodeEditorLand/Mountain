//! # LibraryMountain::Binary::Main::Entry::Boot: Mountain process entry point
//!
//! ## Contract
//!
//! - `Fn()`: boot sequence: single-instance claim/forward, env/dev-log setup,
//!   panic hook, Tokio runtime, CLI query/parse, state and workspace seeding,
//!   Echo scheduler, port/log level, Tauri builder, Setup::Fn, then the event
//!   loop. The keyring default store is selected on first secret use, not at
//!   boot; the feature availability summary and Tauri security drift check run
//!   once on `RunEvent::Ready` (`Entry::Run::Fn`).
//! - Under the `Telemetry` feature, emits the existing
//!   `mountain:lifecycle:phase` event once at the top of `Fn` with
//!   `lifecycle.phase=boot` / `lifecycle.transition=process->boot` so the
//!   startup phase trace (prelude, setup, post-setup) has a process boot
//!   timestamp; no new telemetry schema row is introduced.
//! - MUST install the panic hook before building the Tokio runtime.
//! - MUST run Host::SingleInstance::Startup::Claim::Fn before Parse::Run::Fn.
//! - A `--Wait` launch that forwards to an existing primary becomes
//!   `ClaimOutcome::Secondary_Wait(markers)`: the launcher waits on the markers
//!   (`SingleInstance::Wait::Wait`) before returning, so its process lives until
//!   the opened window closes (upstream `--wait`). A `--Wait` launch that lands
//!   in this primary process creates its own marker (`SingleInstance::Wait::
//!   Create_Marker`) and starts the close watcher (`Start_Primary`), so the
//!   primary exits once the marker is deleted.
//! - Under `ReactorRuntime`, `Parse::Run::Fn` registers Mountain's Tokio handle
//!   with `tauri::async_runtime::set` immediately after building the runtime
//!   and before any Tauri builder, plugin or async-runtime use. The first Tauri
//!   builder use is `Window::Build::Fn` below, so the Tauri app, its commands
//!   and its events share that one runtime. Registration only stores a handle:
//!   it spawns no task and creates no runtime, so CLI query exits that clap
//!   terminates inside `Parse::Run::Fn` (`--help`, `--version`, `help`), and
//!   any path that returns before `Window::Build::Fn`, never initialize a
//!   second runtime. Mountain's `Runtime` stays alive across the `block_on`
//!   below, which runs the Tauri event loop to completion.
//!
//! ## Limits
//!
//! - Does not return an exit code.

/// The main function that orchestrates the application lifecycle.
///
/// Boot sequence: single-instance claim/forward, shell env probe, dev-log
/// sink, `.env.Land` load, tier/profile log, panic hook, Tokio runtime, CLI
/// query/parse (with file/URI deep-link targets split out), state and
/// workspace seeding, Echo scheduler, port and log-level selection, Tauri
/// builder with plugins/URI schemes/invoke handler, `AppLifecycleSetup`, and
/// the event loop with startup timing, deferred diagnostics and graceful
/// shutdown.
pub fn Fn() {

	// Record the wall-clock start time (ms since UNIX epoch) for boot
	// duration tracking. Stored before any other work so the measurement
	// covers the full startup path including env loading.
	{
		super::StartupTime::Const
			.store(Hosted::Time::Now_Millis::Fn(), Ordering::Relaxed);
	}

	// Emit the existing lifecycle phase event at the process boot instant so
	// the startup phase trace can measure the prelude from boot to session
	// start and setup entry. Compiled out unless the Telemetry feature and
	// debug assertions are on; no new schema row is added.
	crate::otel_event!(
		Common::Generated::TelemetrySchema::Event::MountainLifecyclePhase.ID(),

		&[
			(
				Common::Generated::TelemetrySchema::OTelAttributes::LifecyclePhase,

				"boot"
			),

			(
				Common::Generated::TelemetrySchema::OTelAttributes::LifecycleTransition,

				"process->boot"
			)
		]
	);

	// Single-instance gate: claim the per-user lockfile as primary, or hand
	// the raw argv to the running primary and exit cleanly before any runtime,
	// logging or keyring setup. `Bypass` (CLI query flags, explicit opt-out or
	// an unavailable lockfile) continues normal boot.
	let _InstanceGuard = match crate::Binary::Host::SingleInstance::Startup::Claim::Fn() {
		crate::Binary::Host::SingleInstance::Startup::ClaimOutcome::StartupClaimOutcome::Primary(
			LockGuard,
		) => Some(LockGuard),

		crate::Binary::Host::SingleInstance::Startup::ClaimOutcome::StartupClaimOutcome::Secondary => {
			return;
		},

		crate::Binary::Host::SingleInstance::Startup::ClaimOutcome::StartupClaimOutcome::Secondary_Wait(
			Port,

			Markers,
		) => {
			for Marker in &Markers {
				crate::Binary::Host::SingleInstance::Wait::Wait(Marker, Some(Port));
			}

			return;
		},

		crate::Binary::Host::SingleInstance::Startup::ClaimOutcome::StartupClaimOutcome::Bypass => None,
	};

	// `Parse::Run::Fn` builds the process's only Tokio runtime. Under
	// `ReactorRuntime` it also registers that runtime's handle with Tauri
	// before returning, so everything below (`State::Prepare::Fn` and
	// `Window::Build::Fn`) runs on the same runtime Tauri uses for commands,
	// events and plugin callbacks. Registration is a handle store only: a CLI
	// query that exits inside `Parse::Run::Fn` never reaches Tauri and never
	// spawns its pool.
	let Some(Boot) = super::Parse::Run::Fn() else {
		return;
	};

	let Runtime = Boot.Runtime;

	Hosted::Execution::Runtime::Block_On_Owned(&Runtime, async move {
		let Some(Prepared) = super::State::Prepare::Fn(
			Boot.InitialFolders,

			Boot.WorkSpaceConfigurationPath,

			Boot.Route,
		)
		.await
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
