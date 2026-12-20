//! # Mountain::Track::FrontendCommand: frontend command dispatcher
//!
//! ## Contract
//!
//! - `DispatchFrontendCommand<R: Runtime>(AppHandle<R>,
//!   State<Arc<ApplicationRunTime>>, String, Value) -> Result<Value, String>`:
//!   logs `Command`, creates the effect via `CreateEffectForRequest` and runs
//!   it with a cloned runtime.
//! - Refuses a creation failure by logging it and returning `Err(String)`
//!   (mechanism: `match`/`Result`).
//! - Refuses an effect failure by propagating its `Err(String)` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not validate `Command` or `Argument` beyond effect creation.

use std::sync::Arc;

use serde_json::Value;
use tauri::{AppHandle, Manager, Runtime, State, command};

use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Fn as CreateEffectForRequest,
	dev_log,
};

/// The primary Tauri command handler for requests originating from the `Sky`
/// frontend. This is the general-purpose entry point for commands that are
/// defined abstractly in the `Common` crate.
///
/// # Errors
///
/// Returns the effect creation error or the executed effect's error string.
#[command]
pub async fn DispatchFrontendCommand<R:Runtime>(
	ApplicationHandle:AppHandle<R>,

	RunTime:State<'_, Arc<ApplicationRunTime>>,

	Command:String,

	Argument:Value,
) -> Result<Value, String> {
	dev_log!(
		"ipc",
		"[Track/FrontendCommand] Dispatching frontend command: {}",
		Command
	);

	match CreateEffectForRequest(&ApplicationHandle, &Command, Argument) {
		Ok(EffectFn) => {
			let runtime_clone = RunTime.inner().clone();

			EffectFn(runtime_clone).await
		},

		Err(Error) => {
			dev_log!(
				"ipc",
				"error: [Track/FrontendCommand] Failed to create effect for \
				 command '{}': {}",
				Command,
				Error
			);

			Err(Error)
		},
	}
}
