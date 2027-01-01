//! # LibraryMountain::IPC::WindServiceHandlers::LocalTranscription::GetModelStatus: `localTranscription:getModelStatus`

/// Answers the model status; `{ state: 'error', error: 'unsupported' }` while
/// no on-device speech engine is available.
pub fn Fn(_Arguments: &[Value]) -> Result<Value, String> {
	Ok(super::Backend::Status())
}

use serde_json::Value;
