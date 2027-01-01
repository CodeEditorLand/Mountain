//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::ResultOf: result builder
//!
//! ## Contract
//!
//! - `Fn(Success, Service_ID, Error) -> Value`: builds a
//!   `ServiceRegistrationResult` object with the current timestamp.
//!
//! ## Limits
//!
//! - `timestamp` comes from `Hosted::Time::Now_Millis::Fn`.

/// Builds a `ServiceRegistrationResult` object.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(
	Success: bool,

	Service_ID: Option<String>,

	Error: Option<String>,
) -> Value {
	json!({
		"error": Error,
		"service_id": Service_ID,
		"success": Success,
		"timestamp": Hosted::Time::Now_Millis::Fn(),
	})
}

use serde_json::{Value, json};
