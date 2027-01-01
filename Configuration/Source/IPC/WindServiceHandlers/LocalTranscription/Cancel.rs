//! # LibraryMountain::IPC::WindServiceHandlers::LocalTranscription::Cancel: `localTranscription:cancel`

/// Cancels a session as a no-op, matching the upstream unavailable
/// implementation; no session exists to cancel.
pub fn Fn(_Arguments:&[Value]) -> Result<Value, String> {

	Ok(Value::Null)
}

use serde_json::Value;
