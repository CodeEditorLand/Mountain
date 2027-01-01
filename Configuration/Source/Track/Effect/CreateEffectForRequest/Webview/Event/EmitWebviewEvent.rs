//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Event::EmitWebviewEvent: webview event emitter

/// Emits one webview Sky event, logging (but not propagating) an emit failure.
pub fn Fn(run_time: &Arc<ApplicationRunTime>, EventName: &str, Payload: Value) {
	M!(LogSkyEmit(&run_time.Environment.ApplicationHandle, EventName, &Payload) |> Best_Effort(|Error| dev_log!(
		"ipc",

		"warn: [WebviewEffect] emit {} failed: {}",

		EventName,

		Error
	)));
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::SkyEmit::LogSkyEmit,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
