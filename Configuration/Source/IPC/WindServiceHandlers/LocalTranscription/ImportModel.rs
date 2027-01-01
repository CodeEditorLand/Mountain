//! # LibraryMountain::IPC::WindServiceHandlers::LocalTranscription::ImportModel: `localTranscription:importModel`

/// Refuses a model import with the upstream unavailable message; there is no
/// on-device speech engine to import a model for.
pub fn Fn(_Arguments: &[Value]) -> Result<Value, String> {
	super::Backend::Refuse()
}

use serde_json::Value;
