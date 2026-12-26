//! # LibraryMountain::Binary::Host::SingleInstance::Deliver::Start: background flusher
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ApplicationState>)`: starts the single background
//!   flusher once. While idle it polls every 200 ms; it waits until lifecycle
//!   phase `3` (Restored) before emitting queued targets through
//!   `DeepLink::Route::Fn` in batches, and shows/focuses the `main` window when
//!   focus was requested and the phase is Restored.
//!
//! ## Limits
//!
//! - Polling (200 ms idle, 100 ms while waiting); failed emits are logged and
//!   skipped; no deduplication.

/// Starts the single background flusher. Waits for lifecycle phase `3`
/// (Restored) before emitting; drains queued targets in batches.
pub fn Fn(AppHandle:tauri::AppHandle, AppState:Arc<ApplicationState>) {

	if Started.swap(true, Ordering::SeqCst) {
		return;
	}

	tauri::async_runtime::spawn(async move {
		loop {
			let FocusRequested = FocusPending.swap(false, Ordering::SeqCst);

			let HasWork = !Queue::Fn().lock().is_empty();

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
				let mut Guard = Queue::Fn().lock();

				std::mem::take(&mut *Guard)
			};

			for Target in Batch {
				#[cfg(not(feature = "ReactorWorkspaceState"))]
				let Delivered = crate::Binary::Host::DeepLink::Route::Fn(
					&AppHandle, &AppState, &Target,
				);

				#[cfg(feature = "ReactorWorkspaceState")]
				let Delivered = crate::Binary::Host::DeepLink::Route::Fn(
					&AppHandle, &AppState, &Target,
				)
				.await;

				match Delivered {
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

use std::{
	sync::{Arc, atomic::Ordering},
	time::Duration,
};

use tauri::Manager;

use super::{
	FocusPending::Static as FocusPending,
	Queue,
	Started::Static as Started,
};

use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	dev_log,
};
