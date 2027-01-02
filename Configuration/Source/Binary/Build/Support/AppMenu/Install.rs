//! # LibraryMountain::Binary::Build::Support::AppMenu::Install: debounced main-thread menu installation
//!
//! ## Contract
//!
//! - `Schedule(<AppHandle>, <Arc<MenuState>>)`: arms the shared
//!   `Hosted::Debounce::Timer::Timer` for the upstream debounce window (10 ms in
//!   `vs/platform/menubar/electron-main/menubar.ts::doUpdateMenu`); the wake
//!   runs `Fn` on the Tauri main thread and re-arms when another generation
//!   arrived while the build ran.
//! - `Fn(<AppHandle>, <Arc<MenuState>>) -> Result<bool, String>`: snapshots the
//!   stored template, builds the Tauri menu through `Build::Fn`, installs it
//!   with `AppHandle::set_menu` and commits the item-id invocation table;
//!   returns `true` when another generation must be built.
//! - A build or install failure clears the scheduling flag through
//!   `MenuState::Fail` and returns `Err(String)`; the previous menu stays
//!   installed and the next update retries.
//! - `MUST` build and install on the Tauri main thread: Tauri menu objects bind
//!   the event loop, so only the template copy and parsing happen off it.
//! - `MUST NOT` block a Tokio worker while the main thread builds: the main
//!   thread result returns through a oneshot channel awaited asynchronously.
//!
//! ## Limits
//!
//! - One debounced install per state generation and no cancellation of a
//!   running build; a failed install is not retried until the next template
//!   update.

/// Arms the debounced installer for the state's current generation.
pub fn Schedule(ApplicationHandle: AppHandle, State: Arc<MenuState>) {
	Arm(&ApplicationHandle, &State);
}

/// Arms the shared debounce timer; its wake installs on the main thread.
fn Arm(ApplicationHandle: &AppHandle, State: &Arc<MenuState>) {
	let Handle = ApplicationHandle.clone();

	let Weak_State = Arc::downgrade(State);

	let Armed = State.Arm(Debounce_Delay(), move |_Generation| {
		let Some(State) = Weak_State.upgrade() else {
			return;
		};

		let _ = Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			Apply(Handle.clone(), State),
		);
	});

	if !Armed {
		State.Fail();

		dev_log!("menubar", "warn: native menu timer could not be armed");
	}
}

/// The upstream debounce window before one menu rebuild.
fn Debounce_Delay() -> std::time::Duration {
	std::time::Duration::from_millis(10)
}

/// Runs one install on the main thread and re-arms when a newer template
/// arrived.
async fn Apply(ApplicationHandle: AppHandle, State: Arc<MenuState>) {
	let (Sender, Receiver) =
		tokio::sync::oneshot::channel::<Result<bool, String>>();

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

			return;
		},
	}

	match Receiver.await {
		Ok(Ok(true)) => Arm(&ApplicationHandle, &State),

		Ok(Ok(false)) => {},

		Ok(Err(Error)) => {
			dev_log!("menubar", "warn: native menu rebuild failed: {}", Error);
		},

		Err(_) => {
			State.Fail();
		},
	}
}

/// Builds and installs one menu from the current state; returns whether to
/// rebuild.
///
/// # Errors
///
/// Returns a message when the template has no rows, Tauri refuses a menu row or
/// `set_menu` fails; the scheduling flag is cleared so a later update retries.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	State: &Arc<MenuState>,
) -> Result<bool, String> {
	let (Generation, _Window_ID, Data, Native_Tabs) = State.Snapshot();

	let Options = super::Build::Options { Native_Tabs };

	let (Built, Invocations) =
		match super::Build::With_Options(ApplicationHandle, &Data, &Options) {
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
