//! # LibraryMountain::IPC::WindServiceHandlers::LocalTranscription::Stop: `localTranscription:stop`

/// Finishes a session with the empty transcript, matching the upstream
/// unavailable implementation; no session exists to finish.
pub fn Fn(_Arguments:&[Value]) -> Result<Value, String> {

	Ok(Value::String(String::new()))
}

use serde_json::Value;
