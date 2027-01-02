//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Response::RequestErrorResponse: upstream error tuple for one typed request error

/// Formats the upstream error response tuple for one typed request error.
pub(in crate::IPC::WindServiceHandlers::GitHub) fn Fn(Message: &str, Kind: &str) -> Value {
	json!([
		{ "error": { "kind": Kind, "message": Message, "type": "request" }, "type": "error" },

		null
	])
}

use serde_json::{Value, json};
