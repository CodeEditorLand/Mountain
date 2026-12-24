//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Registered: registered service record
//!
//! ## Contract
//!
//! - `Struct { Registration, Last_Seen }`: one registered Grove service:
//!   normalised `ServiceRegistration` JSON and last heartbeat/update time in
//!   epoch milliseconds.
//!
//! ## Limits
//!
//! - Plain data guarded by `Registry::Fn`.

use serde_json::Value;

/// One registered Grove service.
pub(super) struct Struct {
	/// Normalised `ServiceRegistration` JSON.
	pub(super) Registration:Value,

	/// Last heartbeat/update time in epoch milliseconds.
	pub(super) Last_Seen:u64,
}
