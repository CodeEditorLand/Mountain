//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::IdentifierRecord: extension identifier record

use serde_json::{Value, json};

/// Serializes one extension identifier the way the ext host's
/// `ExtensionIdentifier` arrives over RPC (`{ value, _lower }`).
pub(in super::super::super) fn Fn(Id:&str) -> Value {
	json!({ "_lower": Id.to_lowercase(), "value": Id })
}
