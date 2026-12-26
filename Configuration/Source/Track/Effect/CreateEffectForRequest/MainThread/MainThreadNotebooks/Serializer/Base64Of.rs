//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Serializer::Base64Of: canonical base64 encoder

/// Base64-encodes a buffer-shaped value (the canonical JSON wire form).
pub(in super::super) fn Fn(Raw:&Value) -> Option<String> {

	super::BytesOf::Fn(Raw).map(|Bytes| B64.encode(Bytes))
}

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};

use serde_json::Value;
