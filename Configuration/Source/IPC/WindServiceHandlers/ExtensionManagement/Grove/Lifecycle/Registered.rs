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

/// One registered Grove service.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) struct LifecycleRegistered
{

	/// Normalised `ServiceRegistration` JSON.
	pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) Registration:
		Value,

	/// Last heartbeat/update time in epoch milliseconds.
	pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) Last_Seen:
		u64,
}

use serde_json::Value;
