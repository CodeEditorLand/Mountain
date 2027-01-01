//! # LibraryMountain::IPC::WindServiceHandlers::LocalTranscription::PushAudio: `localTranscription:pushAudio`

/// Accepts an audio chunk as a no-op, matching the upstream unavailable
/// implementation; no session exists to consume it.
pub fn Fn(_Arguments:&[Value]) -> Result<Value, String> {

	Ok(Value::Null)
}

use serde_json::Value;
