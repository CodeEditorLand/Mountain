//! # LibraryMountain::Binary::Build::Support::AppMenu::Install: debounced main-thread menu installation
//!
//! ## Contract
//!
//! - `Schedule(<AppHandle>, <Arc<MenuState>>)`: spawns one background task that
//!   waits the upstream debounce window (10 ms in
//!   `vs/platform/menubar/electron-main/menubar.ts::doUpdateMenu`) and then runs
//!   `Fn` on the Tauri main thread; it loops while `Fn` reports that a newer
//!   generation arrived during the build.
//! - `Fn(<AppHandle>, <Arc<MenuState>>) -> Result<bool, String>`: snapshots the
//!   stored template, builds the Tauri menu through `Build::Fn`, installs it with
//!   `AppHandle::set_menu` and commits the item-id invocation table; returns
//!   `true` when another generation must be built.
//! - A build or install failure clears the scheduling flag through
//!   `MenuState::Fail` and returns `Err(String)`; the previous menu stays
//!   installed and the next update retries.
//! - `MUST` build and install on the Tauri main thread: Tauri menu objects bind
//!   the event loop, so only the template copy and parsing happen off it.
//!
//! ## Limits
//!
//! - One in-flight installer per state and no cancellation of a running build.
//! - A failed install is not retried until the next template update.

/// Spawns the single debounced installer task for one state.
pub fn Schedule(ApplicationHandle:AppHandle, State:Arc<MenuState>) {
	let _ = Hosted::Execution::Spawn::Tauri(
		Hosted::Execution::Lane::ExecutionLane::Background,

		async move {
			loop {
				tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

				let (Sender, Receiver) = std::sync::mpsc::sync_channel::<Result<bool, String>>(1);

				let Handle = ApplicationHandle.clone();

				let Worker_State = State.clone();

				match ApplicationHandle.run_on_main_thread(move || {
					let _ = Sender.send(Fn(&Handle, &Worker_State));
				}) {
					Ok(()) => {},

					Err(Error) => {
						State.Fail();

						dev_log!(
							"menubar",
							"warn: native menu main-thread dispatch failed: {}",
							Error
						);

						break;
					},
				}

				match Receiver.recv() {
					Ok(Ok(true)) => {},

					Ok(Ok(false)) => break,

					Ok(Err(Error)) => {
						dev_log!("menubar", "warn: native menu rebuild failed: {}", Error);

						break;
					},

					Err(_) => {
						State.Fail();

						break;
					},
				}
			}
		},
	);
}

/// Builds and installs one menu from the current state; returns whether to rebuild.
///
/// # Errors
///
/// Returns a message when the template has no rows, Tauri refuses a menu row or
/// `set_menu` fails; the scheduling flag is cleared so a later update retries.
pub fn Fn(ApplicationHandle:&AppHandle, State:&Arc<MenuState>) -> Result<bool, String> {
	let (Generation, _Window_ID, Data) = State.Snapshot();

	let (Built, Invocations) = match super::Build::Fn(ApplicationHandle, &Data) {
		Ok(Built) => Built,

		Err(Error) => {
			State.Fail();

			return Err(Error);
		},
	};

	if let Err(Error) = ApplicationHandle.set_menu(Built) {
		State.Fail();

		return Err(format!("menubar: install native menu: {Error}"));
	}

	Ok(State.Commit(Generation, Invocations))
}

use std::sync::Arc;

use tauri::AppHandle;

use super::State::MenuState;
use crate::dev_log;
