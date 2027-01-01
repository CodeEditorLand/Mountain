//! # LibraryMountain::Binary::Host::DebugREPL::Handles::State: managed ApplicationState
//!
//! ## Contract
//!
//! - `Fn() -> Result<Arc<ApplicationState>, Failure>`: clones the
//!   `Arc<ApplicationState>` managed on the captured `AppHandle`, or returns
//!   `not_ready` with the exact reason (no handle yet, or state not managed).
//!
//! ## Limits
//!
//! - The state is the live shared value; callers must treat it as a
//!   point-in-time snapshot and never hold its locks longer than a read.

/// Returns the managed `ApplicationState` shared by the live app.
pub fn Fn() -> Result<Arc<ApplicationState>, Failure> {

	let Handle = super::Get::Fn().ok_or_else(|| {
		Failure::New(
			"not_ready",

			"not ready: AppHandle has not been attached yet (the REPL starts \
			 in the setup preamble; retry once the main window is built)",
		)
	})?;

	use tauri::Manager;

	Handle
		.try_state::<Arc<ApplicationState>>()
		.map(|Each| Each.inner().clone())
		.ok_or_else(|| {
			Failure::New(
				"not_ready",

				"not ready: ApplicationState is not managed on the AppHandle",
			)
		})
}

use std::sync::Arc;

use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;

use super::super::super::Reply::Failure;
