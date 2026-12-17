//! # Mountain::Track::FrontendCommand::DispatchFrontendCommand
//!
//! ## What this is
//!
//! Tauri command `DispatchFrontendCommand`: the general-purpose entry point for
//! Sky-originated commands, creating an effect via `CreateEffectForRequest` and
//! executing it through `ApplicationRunTime`.
//!
//! ## What it refuses
//!
//! - Effect creation failures: logged and returned as the error string; effect
//!   errors propagate.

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
