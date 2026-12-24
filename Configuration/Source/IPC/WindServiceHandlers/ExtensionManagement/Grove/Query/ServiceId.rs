//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::ServiceId: service id extraction
//!
//! ## Contract
//!
//! - `Fn(Payload) -> Option<String>`: extracts the required `serviceId` string
//!   from a payload object.
//!
//! ## Limits
//!
//! - Accepts `serviceId` or `service_id`; empty ids are refused.

use serde_json::Value;

/// Extracts the required `serviceId` string from a payload object.
pub(super) fn Fn(Payload:&Value) -> Option<String> {
	Payload
		.get("serviceId")
		.or_else(|| Payload.get("service_id"))
		.and_then(Value::as_str)
		.filter(|ID| !ID.is_empty())
		.map(str::to_string)
}
