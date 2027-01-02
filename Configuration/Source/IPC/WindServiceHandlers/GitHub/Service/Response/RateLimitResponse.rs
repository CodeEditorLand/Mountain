//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Response::RateLimitResponse: upstream serialized rate-limit tuple

/// Formats the upstream serialized rate-limit response tuple.
pub(in crate::IPC::WindServiceHandlers::GitHub::Service) fn Fn(RetryAfterMs: f64) -> Value {
	json!([
		{ "error": { "retryAfterMs": RetryAfterMs, "type": "rateLimit" }, "type": "error" },

		null
	])
}

use serde_json::{Value, json};
