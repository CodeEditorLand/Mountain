//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::URI::URIAt: positional URI reader

/// Reads the positional argument at `Index` as a URI string.
pub(crate) fn Fn(Parameters: &Value, Index: usize) -> String {
	URIText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

use serde_json::Value;

use super::URIText::Fn as URIText;
