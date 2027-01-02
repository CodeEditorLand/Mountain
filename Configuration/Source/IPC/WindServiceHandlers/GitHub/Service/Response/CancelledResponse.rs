//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Response::CancelledResponse: upstream serialized cancellation tuple

/// Formats the upstream serialized cancellation response tuple.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn() -> Value {
	json!([{ "error": { "type": "cancelled" }, "type": "error" }, null])
}

use serde_json::{Value, json};
