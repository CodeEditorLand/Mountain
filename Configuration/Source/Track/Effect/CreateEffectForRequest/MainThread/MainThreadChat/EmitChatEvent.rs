//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::EmitChatEvent: renderer chat event emit
//!
//! ## Contract
//!
//! - `Fn(&Arc<ApplicationRunTime>, &str, Value)`: emits one `sky://chat/*`
//!   event on the application handle so Sky's `InstallChatAgents` bridge can
//!   mirror Mountain's `MainThread.Chat` agent state and stream chunks onto the
//!   renderer's `IChatAgentService`.
//! - MUST NOT fail the MainThread call when the emit fails: a missing renderer
//!   window or a serialization error is logged with `dev_log!` and dropped.
//!
//! ## Limits
//!
//! - Fire-and-forget: no acknowledgement or replay; Sky recovers late
//!   registrations through Mountain's `sky:chat:agents` snapshot command.

/// Emits `Payload` on `Channel`; logs and ignores an emit failure.
pub fn Fn(run_time:&Arc<ApplicationRunTime>, Channel:&str, Payload:Value) {

	use tauri::Emitter;

	if let Err(Error) =
		run_time.Environment.ApplicationHandle.emit(Channel, Payload)

	{
		dev_log!(
			"chat",

			"warn: [MainThreadChat] {} emit failed: {}",

			Channel,

			Error
		);
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
