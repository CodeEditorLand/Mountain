//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Response::TimeoutResponse: upstream serialized timeout tuple

/// Formats the upstream serialized timeout response tuple.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(RequestDispatched: bool) -> Value {
	json!([
		{ "error": { "requestDispatched": RequestDispatched, "type": "timeout" }, "type": "error" },

		null
	])
}

use serde_json::{Value, json};
