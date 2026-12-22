//! # LibraryMountain::Binary::SingleInstance::Deliver: readiness-gated delivery
//!
//! ## Contract
//!
//! - `Submit(<Targets>)`: appends parsed file/URI targets to the process-wide
//!   pending queue. Safe before the Tauri app exists (startup argv, early
//!   forwarded argv).
//! - `RequestFocus()`: marks the primary's `main` window for reveal/focus on
//!   the next flusher tick (a second launch should raise the running window
//!   even when it carried no arguments).
//! - `Start(<AppHandle>, <ApplicationState>)`: starts the single background
//!   flusher once. The flusher waits until the lifecycle phase reaches `3`
//!   (Restored - Sky's workbench bridge is installed) and then emits each
//!   queued target through `DeepLink::Route::Emit`; it drains in batches so a
//!   burst of forwarded launches still lands in order. It also shows and
//!   focuses the `main` window once Restored when focus was requested.
//! - `MUST NOT` emit before Restored: `sky://editor/openDocument` and
//!   `sky://command/execute` are fire-and-forget and would be lost if the
//!   renderer had not installed its listeners yet.
//! - Refuses nothing: a failed emit is logged and the next target is tried.
//!
//! ## Limits
//!
//! - Polls the pending queue every 200 ms while idle and the phase every
//!   100 ms while work is waiting; the cost is negligible for a desktop app
//!   and avoids a missed-notification race.
//! - A route with no `main` webview drains its targets after the phase
//!   fallback fires and logs emit failures; it does not open a window.
//! - Does not deduplicate targets.

use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use parking_lot::Mutex;
use tauri::Manager;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Binary::DeepLink::Parse::Target,
	dev_log,
};

static Pending:OnceLock<Mutex<Vec<Target>>> = OnceLock::new();

static Started:AtomicBool = AtomicBool::new(false);

static FocusPending:AtomicBool = AtomicBool::new(false);

/// Returns the pending-target queue, initializing it on first use.
fn Queue() -> &'static Mutex<Vec<Target>> {
	Pending.get_or_init(|| Mutex::new(Vec::new()))
}

/// Queues targets for delivery once the workbench is restored.
pub fn Submit(Targets:Vec<Target>) {
	if Targets.is_empty() {
		return;
	}

	Queue().lock().extend(Targets);
}

/// Requests a show/focus of the primary's `main` window on the next flusher
/// tick (used by a second launch, even with no arguments).
pub fn RequestFocus() {
	FocusPending.store(true, Ordering::SeqCst);
}

/// Starts the single background flusher. Waits for lifecycle phase `3`
/// (Restored) before emitting; drains queued targets in batches.
pub fn Start(AppHandle:tauri::AppHandle, AppState:Arc<ApplicationState>) {
	if Started.swap(true, Ordering::SeqCst) {
		return;
	}

	tauri::async_runtime::spawn(async move {
		loop {
			let FocusRequested = FocusPending.swap(false, Ordering::SeqCst);

			let HasWork = !Queue().lock().is_empty();

			if !FocusRequested && !HasWork {
				tokio::time::sleep(Duration::from_millis(200)).await;

				continue;
			}

			if FocusRequested {
				if AppState.Feature.Lifecycle.GetPhase() >= 3 {
					if let Some(MainWindow) =
						AppHandle.get_webview_window("main")
					{
						let _ = MainWindow.show();

						let _ = MainWindow.set_focus();
					}
				} else {
					// Re-arm until the workbench is Restored; never steal
					// focus from the hidden-until-ready boot.
					FocusPending.store(true, Ordering::SeqCst);
				}
			}

			if !HasWork {
				tokio::time::sleep(Duration::from_millis(100)).await;

				continue;
			}

			while AppState.Feature.Lifecycle.GetPhase() < 3 {
				tokio::time::sleep(Duration::from_millis(100)).await;
			}

			let Batch = {
				let mut Guard = Queue().lock();

				std::mem::take(&mut *Guard)
			};

			for Target in Batch {
				match crate::Binary::DeepLink::Route::Emit(
					&AppHandle,
					&AppState,
					&Target,
				) {
					Ok(()) => {
						dev_log!(
							"lifecycle",
							"[SingleInstance] Delivered {:?}",
							Target
						);
					},

					Err(Error) => {
						dev_log!(
							"lifecycle",
							"warn: [SingleInstance] Delivery failed: {}",
							Error
						);
					},
				}
			}
		}
	});
}
