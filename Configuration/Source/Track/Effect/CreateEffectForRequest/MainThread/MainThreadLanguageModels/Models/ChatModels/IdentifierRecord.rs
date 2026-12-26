//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::IdentifierRecord: extension identifier record

/// Serializes one extension identifier the way the ext host's
/// `ExtensionIdentifier` arrives over RPC (`{ value, _lower }`).
pub(in super::super::super) fn Fn(ID:&str) -> Value {

	json!({ "_lower": ID.to_lowercase(), "value": ID })
}

use serde_json::{Value, json};
