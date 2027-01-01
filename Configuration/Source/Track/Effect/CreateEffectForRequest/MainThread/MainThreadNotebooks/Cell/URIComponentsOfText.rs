//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Cell::URIComponentsOfText: URI components parser

/// Converts a URI string into `URIComponents` for the ext host.
pub(in super::super) fn Fn(Text: &str) -> Value {
	if let Some(Rest) = Text.strip_prefix("file://") {
		return json!({ "path": Rest, "scheme": "file" });
	}

	if let Some((Scheme, Rest)) = Text.split_once("://") {
		if let Some((Authority, Path)) = Rest.split_once('/') {
			return json!({
				"authority": Authority,
				"path": format!("/{}", Path),
				"scheme": Scheme,
			});
		}

		return json!({ "authority": Rest, "path": "", "scheme": Scheme });
	}

	if let Some((Scheme, Rest)) = Text.split_once(':') {
		return json!({ "path": Rest, "scheme": Scheme });
	}

	json!({ "path": Text, "scheme": "file" })
}

use serde_json::{Value, json};
