//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::ServiceID: service id extraction
//!
//! ## Contract
//!
//! - `Fn(Payload) -> Option<String>`: extracts the required `serviceID` string
//!   from a payload object.
//!
//! ## Limits
//!
//! - Accepts `serviceID` or `service_id`; empty ids are refused.

/// Extracts the required `serviceID` string from a payload object.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(
	Payload:&Value,
) -> Option<String> {

	Payload
		.get("serviceID")
		.or_else(|| Payload.get("service_id"))
		.and_then(Value::as_str)
		.filter(|ID| !ID.is_empty())
		.map(str::to_string)
}

use serde_json::Value;
