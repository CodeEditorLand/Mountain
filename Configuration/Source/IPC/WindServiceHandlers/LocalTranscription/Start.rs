//! # LibraryMountain::IPC::WindServiceHandlers::LocalTranscription::Start: `localTranscription:start`

/// Refuses starting a transcription session with the upstream unavailable
/// message; there is no on-device speech engine to start.
pub fn Fn(_Arguments:&[Value]) -> Result<Value, String> {

	super::Backend::Refuse()
}

use serde_json::Value;
