//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::Heartbeat: heartbeat
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: `grove:heartbeat`: refreshes a
//!   service's last-seen time.
//!
//! ## Limits
//!
//! - Refuses a missing payload/service id and an unknown service through the
//!   result object.

/// `grove:heartbeat`: refreshes a service's last-seen time.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) fn Fn(Arguments:&[Value]) -> Result<Value, String> {
	let Some(Payload) = Payload::Fn(Arguments) else {
		return Ok(ResultOf::Fn(
			false,
			None,
			Some("missing heartbeat payload".to_string()),
		));
	};

	let Some(Service_ID) = ServiceId::Fn(&Payload) else {
		return Ok(ResultOf::Fn(
			false,
			None,
			Some("heartbeat payload requires serviceId".to_string()),
		));
	};

	let Ok(mut Services) = Registry::Fn().lock() else {
		return Ok(ResultOf::Fn(
			false,
			Some(Service_ID),
			Some("grove registry lock poisoned".to_string()),
		));
	};

	SweepExpired::Fn(&mut Services);

	match Services.get_mut(&Service_ID) {
		Some(Entry) => {
			Entry.Last_Seen = NowMs::Fn();

			Ok(ResultOf::Fn(true, Some(Service_ID), None))
		},

		None => {
			Ok(ResultOf::Fn(
				false,
				Some(Service_ID.clone()),
				Some(format!("Unknown service: {}", Service_ID)),
			))
		},
	}
}

use serde_json::Value;

use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::NowMs;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::Payload;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Registry;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::ResultOf;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Query::ServiceId;
use crate::IPC::WindServiceHandlers::ExtensionManagement::Grove::Lifecycle::SweepExpired;
