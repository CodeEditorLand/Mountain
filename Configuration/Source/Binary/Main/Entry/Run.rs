//! # LibraryMountain::Binary::Main::Entry::Run: Tauri event loop and graceful shutdown
//!
//! ## Contract
//!
//! - `Fn(App, Scheduler)`: runs the Tauri event loop, logs lifecycle events in
//!   debug builds, emits the startup elapsed time once on `RunEvent::Ready`,
//!   starts the power monitor on `RunEvent::Ready` through
//!   `MainThreadServices::StartPowerMonitor::Fn`, sends
//!   `ExtHostPower$onWillShutdown` through
//!   `MainThreadServices::NotifyWillShutdown::Fn` before stopping the runtime,
//!   and starts graceful shutdown on `RunEvent::ExitRequested`; logs the final
//!   exit line when the loop returns.
//! - `MUST` run shutdown at most once (mechanism: `ShuttingDown` `AtomicBool`
//!   swap).
//! - `MUST` emit the startup timing at most once (mechanism: `StartupLogged`
//!   `AtomicBool` swap).
//!
//! ## Limits
//!
//! - Does not build the app or state; `Window` and `State` own those steps.

/// Runs the Tauri event loop for the built application.
pub fn Fn(App:tauri::App, Scheduler:Arc<Scheduler>) {
	App.run(move |app_handle:&tauri::AppHandle, event:tauri::RunEvent| {
		// Debug-only: log selected lifecycle events
		if cfg!(debug_assertions) {
			match &event {
				RunEvent::MainEventsCleared => {},
				RunEvent::WindowEvent { .. } => {},
				_ => dev_log!("lifecycle", "[Lifecycle] [RunEvent] {:?}", event),
			}
		}

		// Emit startup elapsed time once when the Tauri event loop
		// signals that the application is ready. Uses the AtomicU64
		// set at the top of Fn() so the measurement spans the full
		// boot path. Fires exactly once per process lifetime.
		match &event {
	RunEvent::Ready => {
				static StartupLogged:AtomicBool = AtomicBool::new(false);

				if !StartupLogged.swap(true, Ordering::SeqCst) {
					let StartMs = StartupTimeMilliseconds.load(Ordering::Relaxed);

					if StartMs > 0 {
						let NowMs = Hosted::Time::Now_Millis::Fn();

						let ElapsedMs = NowMs.saturating_sub(StartMs);

						dev_log!(
							"lifecycle",

							"[Boot] [Perf] Startup ready in {}ms ({}s)",

							ElapsedMs,

							ElapsedMs / 1000
						);
					}
				}

				// Start the OS power monitor once the event loop is ready so
				// extension-host power events do not wait for the first
				// MainThreadServices probe.
				if let Some(RunTime) = app_handle.try_state::<
					Arc<crate::RunTime::ApplicationRunTime::Struct>,
				>() {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadServices::StartPowerMonitor::Fn(
						RunTime.inner().Environment.ApplicationState.clone(),
					);
				}

	},

	_ => {}}

		match event {
	RunEvent::ExitRequested { api, .. } => {
				// Shutdown runs once. The graceful path ends with
				// `Shutdown::Exit::Fn(..., 0)` (which calls
				// `App.exit(0)`), which Tauri re-delivers as a
				// second `ExitRequested { code: Some(0) }`. On re-entry
				// we must NOT `prevent_exit` or spawn the shutdown task
				// again - Cocoon has already been SIGKILLed and the
				// second pass would log spurious "tcp connect error"
				// warnings trying to notify a dead sidecar.
				static ShuttingDown:AtomicBool = AtomicBool::new(false);

				if ShuttingDown.swap(true, Ordering::SeqCst) {
					return;
				}

				dev_log!(
					"lifecycle",

					"warn: [Lifecycle] [Shutdown] Exit requested. Starting graceful shutdown..."
				);

				api.prevent_exit();

				let SchedulerHandle = Scheduler.clone();

				let app_handle_clone = app_handle.clone();

				// Unified core: every flavor compiles the server lifecycle.
				// Mirror `Window`'s `Needs_Server`: `Workbench=Server` always
				// launches the vanilla server, and `Workbench=RemoteWeb` launches
				// it when no `LandRemoteURL` is set. Stopping when no server was
				// started is a no-op (`ServerManagement::Lifecycle::Stop`).
				#[cfg(feature = "RouteServer")]
				let Stop_Server = {
					let Active_Route = crate::Route::Resolution::Active::Fn();

					crate::Route::Branch::Predicate::Server_Branch::Fn(
						&Active_Route,
					) || Active_Route.Workbench
						== crate::Route::Dimension::Workbench::Enum::Enum::RemoteWeb
				};

				tokio::spawn(async move {
					dev_log!("lifecycle", "[Lifecycle] [Shutdown] Stopping vanilla server...");

					#[cfg(feature = "RouteServer")]
					if Stop_Server {
						crate::ProcessManagement::ServerManagement::Lifecycle::Stop::Fn();
					}

					#[cfg(not(feature = "RouteServer"))]
					dev_log!(
						"lifecycle",

						"[Lifecycle] [Shutdown] No vanilla server to \
						 stop (RouteServer feature off)"
					);

					dev_log!("lifecycle", "[Lifecycle] [Shutdown] Shutting down ApplicationRunTime...");

					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadServices::NotifyWillShutdown::Fn(
					)
					.await;

					let _ = RuntimeShutdown(&app_handle_clone).await;

					dev_log!("lifecycle", "[Lifecycle] [Shutdown] Stopping Echo scheduler...");

					let _ = SchedulerShutdown(SchedulerHandle).await;

					dev_log!("lifecycle", "[Lifecycle] [Shutdown] Done. Exiting process.");

					crate::Binary::Shutdown::Exit::Fn(&app_handle_clone, "ShutdownExit", 0);
				});

	},

	_ => {}}
	});

	dev_log!(
		"lifecycle",
		"[Lifecycle] [Exit] Mountain application has shut down."
	);
}

use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering},
};

use Echo::Scheduler::Struct as Scheduler;
use tauri::{Manager, RunEvent};

use crate::{
	Binary::Shutdown::{
		RuntimeShutdown::RuntimeShutdown,
		SchedulerShutdown::SchedulerShutdown,
	},
	dev_log,
};
use super::StartupTime::Const as StartupTimeMilliseconds;
