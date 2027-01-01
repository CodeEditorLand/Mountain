//! # LibraryMountain::Binary::Host::DebugREPL::Handles::Runtime: managed ApplicationRunTime
//!
//! ## Contract
//!
//! - `Fn() -> Result<Arc<ApplicationRunTime>, Failure>`: clones the
//!   `Arc<ApplicationRunTime>` managed on the captured `AppHandle`, or returns
//!   `not_ready` with the exact reason (no handle yet, or `Services::Fn` has
//!   not managed the runtime yet).
//!
//! ## Limits
//!
//! - Readiness is a point-in-time probe: the runtime is managed synchronously
//!   right after the window is built, so a `not_ready` here resolves shortly
//!   after the window appears.

/// Returns the managed `ApplicationRunTime` shared by the live app.
pub fn Fn() -> Result<Arc<ApplicationRunTime>, Failure> {

	let Handle = super::Get::Fn().ok_or_else(|| {
		Failure::New(
			"not_ready",

			"not ready: AppHandle has not been attached yet (the REPL starts \
			 in the setup preamble; retry once the main window is built)",
		)
	})?;

	use tauri::Manager;

	Handle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|Each| Each.inner().clone())
		.ok_or_else(|| {
			Failure::New(
				"not_ready",

				"not ready: ApplicationRunTime is not managed yet \
				 (Services::Fn runs right after the window is built; retry \
				 shortly)",
			)
		})
}

use std::sync::Arc;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use super::super::super::Reply::Failure;
